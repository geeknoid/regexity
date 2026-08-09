//! Count workloads for related go expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_go_nested_repeat_unicode_anchored_004";
regexity::regex!(
    Native0,
    "(?i)\\bcompany\\s+registration\\s+number\\s+(?:is\\s+)?C\\s?\\d{4,6}\\b",
    dialect = Go
);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(
    Rust0,
    "(?i)\\bcompany\\s+registration\\s+number\\s+(?:is\\s+)?C\\s?\\d{4,6}\\b",
    dialect = Rust
);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(
    Native1,
    "(?i)\\bVAT\\s+(?:registration\\s+)?number\\s*[:#]?\\s*\\d{8}[A-Z]\\b",
    dialect = Go
);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(
    Rust1,
    "(?i)\\bVAT\\s+(?:registration\\s+)?number\\s*[:#]?\\s*\\d{8}[A-Z]\\b",
    dialect = Rust
);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(
    Native2,
    "(?i)\\bRCS\\s*(?:Luxembourg)?\\s*(?:n(?:&deg;|°|º|o)?\\.?)?\\s*:?\\s*[A-Z]\\s?\\d{4,7}\\b",
    dialect = Go
);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(
    Rust2,
    "(?i)\\bRCS\\s*(?:Luxembourg)?\\s*(?:n(?:&deg;|°|º|o)?\\.?)?\\s*:?\\s*[A-Z]\\s?\\d{4,7}\\b",
    dialect = Rust
);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(Native3, "\\b\\d+(\\.\\d+)+(-\\w+)?\\b", dialect = Go);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Rust3, "\\b\\d+(\\.\\d+)+(-\\w+)?\\b", dialect = Rust);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(Native4, "\\b\\d+-\\d+(\\.\\d+)*\\b", dialect = Go);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Rust4, "\\b\\d+-\\d+(\\.\\d+)*\\b", dialect = Rust);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(
    Native5,
    "\\b(?:Numero\\s+)?REA\\.?\\s*(?:nr\\.?)?\\s*:?\\s*\\(?[A-Z]{0,2}\\)?[\\s.-]?\\d{4,8}\\b",
    dialect = Go
);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(
    Rust5,
    "\\b(?:Numero\\s+)?REA\\.?\\s*(?:nr\\.?)?\\s*:?\\s*\\(?[A-Z]{0,2}\\)?[\\s.-]?\\d{4,8}\\b",
    dialect = Rust
);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(
    Native6,
    "\\bmissing\\s+(?:a\\s+|an\\s+|the\\s+)?(?:required\\s+)?(?:argument|parameter|param|field|filter|identifier|id)\\b",
    dialect = Go
);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(
    Rust6,
    "\\bmissing\\s+(?:a\\s+|an\\s+|the\\s+)?(?:required\\s+)?(?:argument|parameter|param|field|filter|identifier|id)\\b",
    dialect = Rust
);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(
    Native7,
    "\\brequired\\s+(?:argument|parameter|param|filter|identifier|id)\\b[^.\\n]*\\b(?:is\\s+)?(?:missing|not\\s+provided|not\\s+supplied)\\b",
    dialect = Go
);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(
    Rust7,
    "\\brequired\\s+(?:argument|parameter|param|filter|identifier|id)\\b[^.\\n]*\\b(?:is\\s+)?(?:missing|not\\s+provided|not\\s+supplied)\\b",
    dialect = Rust
);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(
    Native8,
    "\\bREGON\\s*[:#]?\\s*\\d{9}(?:\\d{5})?\\b",
    dialect = Go
);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(
    Rust8,
    "\\bREGON\\s*[:#]?\\s*\\d{9}(?:\\d{5})?\\b",
    dialect = Rust
);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(
    Native9,
    "\\bargument(?:\\s+is)?\\s+missing\\b",
    dialect = Go
);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(
    Rust9,
    "\\bargument(?:\\s+is)?\\s+missing\\b",
    dialect = Rust
);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(
    Native10,
    "\\bCHE[- ]?\\d{3}\\.?\\d{3}\\.?\\d{3}(?:\\s?(?:MWST|TVA|IVA|VAT))?\\b",
    dialect = Go
);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(
    Rust10,
    "\\bCHE[- ]?\\d{3}\\.?\\d{3}\\.?\\d{3}(?:\\s?(?:MWST|TVA|IVA|VAT))?\\b",
    dialect = Rust
);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(
    Native11,
    "\\bKvK[- ]?(?:nr\\.?)?\\s*[:#]?\\s*\\d{8}\\b",
    dialect = Go
);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(
    Rust11,
    "\\bKvK[- ]?(?:nr\\.?)?\\s*[:#]?\\s*\\d{8}\\b",
    dialect = Rust
);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(
    Native12,
    "(?i)\\b(?:Company\\s*(?:No|Number)\\.?\\s*[:#]?\\s*\\d{6,8}|(?:Company\\s*Reg(?:istration)?\\.?\\s+(?:No|Number)|Registered\\s+(?:in\\s+(?:England|Scotland|Wales|England\\s+and\\s+Wales)\\s+)?(?:No|Number)|Registration\\s+(?:No|Number))\\.?\\s*[:#]?\\s*\\d{7,8})\\b",
    dialect = Go
);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(
    Rust12,
    "(?i)\\b(?:Company\\s*(?:No|Number)\\.?\\s*[:#]?\\s*\\d{6,8}|(?:Company\\s*Reg(?:istration)?\\.?\\s+(?:No|Number)|Registered\\s+(?:in\\s+(?:England|Scotland|Wales|England\\s+and\\s+Wales)\\s+)?(?:No|Number)|Registration\\s+(?:No|Number))\\.?\\s*[:#]?\\s*\\d{7,8})\\b",
    dialect = Rust
);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(
    Native13,
    "(?i)\\b(?:localhost|127\\.0\\.0\\.1|\\[::1\\])(?::\\d+)?\\b",
    dialect = Go
);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(
    Rust13,
    "(?i)\\b(?:localhost|127\\.0\\.0\\.1|\\[::1\\])(?::\\d+)?\\b",
    dialect = Rust
);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(
    Native14,
    "(?i)\\bCREATE\\s+(OR\\s+REPLACE\\s+)?(FUNCTION|PROCEDURE|TYPE)\\b|\\bBEGIN\\b",
    dialect = Go
);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(
    Rust14,
    "(?i)\\bCREATE\\s+(OR\\s+REPLACE\\s+)?(FUNCTION|PROCEDURE|TYPE)\\b|\\bBEGIN\\b",
    dialect = Rust
);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(
    Native15,
    "(?i)\\b(?:CRO\\s*(?:No\\.?|Number|Reg(?:istration)?\\.?(?:\\s*(?:No\\.?|Number))?)|Compan(?:y|ies)\\s+Registration(?:\\s+Office)?(?:\\s+No\\.?|\\s+Number)?|registered\\s+number)\\s*[:#]?\\s*\\d{5,7}\\b",
    dialect = Go
);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(
    Rust15,
    "(?i)\\b(?:CRO\\s*(?:No\\.?|Number|Reg(?:istration)?\\.?(?:\\s*(?:No\\.?|Number))?)|Compan(?:y|ies)\\s+Registration(?:\\s+Office)?(?:\\s+No\\.?|\\s+Number)?|registered\\s+number)\\s*[:#]?\\s*\\d{5,7}\\b",
    dialect = Rust
);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(
    Native16,
    "(?i)\\b(?:Org(?:anisasjonsnr|\\.?\\s?nr)?|MVA)\\.?\\s*[:#]?\\s*(?:NO)?\\s*\\d{3}\\s?\\d{3}\\s?\\d{3}(?:\\s?MVA)?\\b",
    dialect = Go
);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(
    Rust16,
    "(?i)\\b(?:Org(?:anisasjonsnr|\\.?\\s?nr)?|MVA)\\.?\\s*[:#]?\\s*(?:NO)?\\s*\\d{3}\\s?\\d{3}\\s?\\d{3}(?:\\s?MVA)?\\b",
    dialect = Rust
);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(
    Native17,
    "\\b\\d+(?:-\\d+)?(\\\\\\.\\d+)+(-\\w+)?\\b|\\b\\d+-\\d{6,8}(\\\\\\.\\d+)?\\b|\\b(19|20)\\d{2}\\d{2}\\d{2}(\\\\\\.\\d+)?\\b|\\b\\d{6,8}(\\\\\\.\\d+)?\\b",
    dialect = Go
);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(
    Rust17,
    "\\b\\d+(?:-\\d+)?(\\\\\\.\\d+)+(-\\w+)?\\b|\\b\\d+-\\d{6,8}(\\\\\\.\\d+)?\\b|\\b(19|20)\\d{2}\\d{2}\\d{2}(\\\\\\.\\d+)?\\b|\\b\\d{6,8}(\\\\\\.\\d+)?\\b",
    dialect = Rust
);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(
    Native18,
    "\\b(?:argument|parameter|param|filter)\\s+(?:is\\s+)?required\\b",
    dialect = Go
);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(
    Rust18,
    "\\b(?:argument|parameter|param|filter)\\s+(?:is\\s+)?required\\b",
    dialect = Rust
);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(Native19, "\\s*(//\\s*)?$", dialect = Go);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(Rust19, "\\s*(//\\s*)?$", dialect = Rust);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(Native20, ".*~([^~.]+)(?:\\.[^.]+)?$", dialect = Go);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(Rust20, ".*~([^~.]+)(?:\\.[^.]+)?$", dialect = Rust);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(
    Native21,
    "(?i)(?:Αρ\\.\\s*)?Γ\\.?\\s?Ε\\.?\\s?ΜΗ\\.?\\s*[:#]?\\s*\\d{6,15}\\b",
    dialect = Go
);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(
    Rust21,
    "(?i)(?:Αρ\\.\\s*)?Γ\\.?\\s?Ε\\.?\\s?ΜΗ\\.?\\s*[:#]?\\s*\\d{6,15}\\b",
    dialect = Rust
);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(
    Native22,
    "(?:\\+\\d{1,3}[\\s.\\-]?)?(?:\\(\\d{3}\\)[\\s.\\-]?|\\b\\d{3}[\\s.\\-])\\d{3}[\\s.\\-]\\d{4}\\b",
    dialect = Go
);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(
    Rust22,
    "(?:\\+\\d{1,3}[\\s.\\-]?)?(?:\\(\\d{3}\\)[\\s.\\-]?|\\b\\d{3}[\\s.\\-])\\d{3}[\\s.\\-]\\d{4}\\b",
    dialect = Rust
);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(Native23, "at \\<(.*?)(\\.{3})?\\>:", dialect = Go);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(Rust23, "at \\<(.*?)(\\.{3})?\\>:", dialect = Rust);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(
    Native24,
    "syncthing\\s+(v[^\\s]+)\\s+\"([^\"]+)\"\\s\\(([^\\s]+)\\s+([^-]+)-([^)]+)\\)\\s+([^\\s]+)[^\\[]*(?:\\[(.+)\\])?$",
    dialect = Go
);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(
    Rust24,
    "syncthing\\s+(v[^\\s]+)\\s+\"([^\"]+)\"\\s\\(([^\\s]+)\\s+([^-]+)-([^)]+)\\)\\s+([^\\s]+)[^\\[]*(?:\\[(.+)\\])?$",
    dialect = Rust
);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(Native25, "\\+sp\\d+(?:p\\d+)?$", dialect = Go);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(Rust25, "\\+sp\\d+(?:p\\d+)?$", dialect = Rust);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(Native26, "-sp\\d+(?:p\\d+)?$", dialect = Go);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(Rust26, "-sp\\d+(?:p\\d+)?$", dialect = Rust);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(Native27, "\\.0\\.1\\.sp\\d+(?:p\\d+)?$", dialect = Go);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(Rust27, "\\.0\\.1\\.sp\\d+(?:p\\d+)?$", dialect = Rust);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(
    Native28,
    "-sp\\d+(?:p\\d+)?(?:\\+incompatible)?$",
    dialect = Go
);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(
    Rust28,
    "-sp\\d+(?:p\\d+)?(?:\\+incompatible)?$",
    dialect = Rust
);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(
    Native29,
    "https?://(?:\\S+/)[\\w_.-]+/[\\w_.-]+/pulls/((?:\\w{1,10}-)?[1-9][0-9]*)/files([\\?|#](\\S+)?)?\\b",
    dialect = Go
);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(
    Rust29,
    "https?://(?:\\S+/)[\\w_.-]+/[\\w_.-]+/pulls/((?:\\w{1,10}-)?[1-9][0-9]*)/files([\\?|#](\\S+)?)?\\b",
    dialect = Rust
);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(
    Native30,
    "https?://(?:\\S+/)[\\w_.-]+/[\\w_.-]+/(?:issues|pulls)/((?:\\w{1,10}-)?[1-9][0-9]*)([\\?|#](\\S+)?)?\\b",
    dialect = Go
);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(
    Rust30,
    "https?://(?:\\S+/)[\\w_.-]+/[\\w_.-]+/(?:issues|pulls)/((?:\\w{1,10}-)?[1-9][0-9]*)([\\?|#](\\S+)?)?\\b",
    dialect = Rust
);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(
    Native31,
    "(?:^|\\s)sing-box-easy(?:\\[\\d+\\])?:",
    dialect = Go
);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(
    Rust31,
    "(?:^|\\s)sing-box-easy(?:\\[\\d+\\])?:",
    dialect = Rust
);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 16309usize,
        id: "d84821126587e559",
        pattern: "(?i)\\bcompany\\s+registration\\s+number\\s+(?:is\\s+)?C\\s?\\d{4,6}\\b",
        engine: "Go regexp (RE2)",
        url: "https://github.com/baditaflorin/go_tos_finder/blob/2b7714f9e9ea5c3b2b71aad173a886671944b9a2/imprint_vat.go#L559",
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
        index: 16305usize,
        id: "e50eaca76b9c9b0c",
        pattern: "(?i)\\bVAT\\s+(?:registration\\s+)?number\\s*[:#]?\\s*\\d{8}[A-Z]\\b",
        engine: "Go regexp (RE2)",
        url: "https://github.com/baditaflorin/go_tos_finder/blob/2b7714f9e9ea5c3b2b71aad173a886671944b9a2/imprint_vat.go#L482",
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
        index: 16291usize,
        id: "d06958ea8c3e885e",
        pattern: "(?i)\\bRCS\\s*(?:Luxembourg)?\\s*(?:n(?:&deg;|°|º|o)?\\.?)?\\s*:?\\s*[A-Z]\\s?\\d{4,7}\\b",
        engine: "Go regexp (RE2)",
        url: "https://github.com/baditaflorin/go_tos_finder/blob/2b7714f9e9ea5c3b2b71aad173a886671944b9a2/imprint_vat.go#L273",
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
        index: 16221usize,
        id: "90c2eaea9e689eb0",
        pattern: "\\b\\d+(\\.\\d+)+(-\\w+)?\\b",
        engine: "Go regexp (RE2)",
        url: "https://github.com/Tabatskyi/foss-seeder/blob/0becad1dd109a079ca8efdd2833ee2d6d7579a4f/src/internal/web/handlers.go#L301",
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
        index: 16220usize,
        id: "2a011cdc384f57b6",
        pattern: "\\b\\d+-\\d+(\\.\\d+)*\\b",
        engine: "Go regexp (RE2)",
        url: "https://github.com/Tabatskyi/foss-seeder/blob/0becad1dd109a079ca8efdd2833ee2d6d7579a4f/src/internal/web/handlers.go#L300",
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
        index: 16284usize,
        id: "9422be409576af5f",
        pattern: "\\b(?:Numero\\s+)?REA\\.?\\s*(?:nr\\.?)?\\s*:?\\s*\\(?[A-Z]{0,2}\\)?[\\s.-]?\\d{4,8}\\b",
        engine: "Go regexp (RE2)",
        url: "https://github.com/baditaflorin/go_tos_finder/blob/2b7714f9e9ea5c3b2b71aad173a886671944b9a2/imprint_vat.go#L184",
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
        index: 15810usize,
        id: "b69e47c688fe916a",
        pattern: "\\bmissing\\s+(?:a\\s+|an\\s+|the\\s+)?(?:required\\s+)?(?:argument|parameter|param|field|filter|identifier|id)\\b",
        engine: "Go regexp (RE2)",
        url: "https://github.com/mvanhorn/printing-press-library/blob/1af8d703aa36f1da832b5146e0948acfaa7620b9/library/food-and-dining/cookunity/internal/cli/helpers.go#L427",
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
        index: 15811usize,
        id: "78f220d623abfeed",
        pattern: "\\brequired\\s+(?:argument|parameter|param|filter|identifier|id)\\b[^.\\n]*\\b(?:is\\s+)?(?:missing|not\\s+provided|not\\s+supplied)\\b",
        engine: "Go regexp (RE2)",
        url: "https://github.com/mvanhorn/printing-press-library/blob/1af8d703aa36f1da832b5146e0948acfaa7620b9/library/food-and-dining/cookunity/internal/cli/helpers.go#L428",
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
        index: 16288usize,
        id: "a6e52e95dc60bfe9",
        pattern: "\\bREGON\\s*[:#]?\\s*\\d{9}(?:\\d{5})?\\b",
        engine: "Go regexp (RE2)",
        url: "https://github.com/baditaflorin/go_tos_finder/blob/2b7714f9e9ea5c3b2b71aad173a886671944b9a2/imprint_vat.go#L221",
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
        index: 15809usize,
        id: "90a2a7b7c9b1d1ad",
        pattern: "\\bargument(?:\\s+is)?\\s+missing\\b",
        engine: "Go regexp (RE2)",
        url: "https://github.com/mvanhorn/printing-press-library/blob/1af8d703aa36f1da832b5146e0948acfaa7620b9/library/food-and-dining/cookunity/internal/cli/helpers.go#L426",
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
        index: 16281usize,
        id: "2849d2bec005154c",
        pattern: "\\bCHE[- ]?\\d{3}\\.?\\d{3}\\.?\\d{3}(?:\\s?(?:MWST|TVA|IVA|VAT))?\\b",
        engine: "Go regexp (RE2)",
        url: "https://github.com/baditaflorin/go_tos_finder/blob/2b7714f9e9ea5c3b2b71aad173a886671944b9a2/imprint_vat.go#L170",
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
        index: 16277usize,
        id: "7c0300c7a5b641b7",
        pattern: "\\bKvK[- ]?(?:nr\\.?)?\\s*[:#]?\\s*\\d{8}\\b",
        engine: "Go regexp (RE2)",
        url: "https://github.com/baditaflorin/go_tos_finder/blob/2b7714f9e9ea5c3b2b71aad173a886671944b9a2/imprint_vat.go#L148",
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
        index: 16272usize,
        id: "3f918dede4bde84c",
        pattern: "(?i)\\b(?:Company\\s*(?:No|Number)\\.?\\s*[:#]?\\s*\\d{6,8}|(?:Company\\s*Reg(?:istration)?\\.?\\s+(?:No|Number)|Registered\\s+(?:in\\s+(?:England|Scotland|Wales|England\\s+and\\s+Wales)\\s+)?(?:No|Number)|Registration\\s+(?:No|Number))\\.?\\s*[:#]?\\s*\\d{7,8})\\b",
        engine: "Go regexp (RE2)",
        url: "https://github.com/baditaflorin/go_tos_finder/blob/2b7714f9e9ea5c3b2b71aad173a886671944b9a2/imprint_vat.go#L143",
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
        index: 16491usize,
        id: "8d3a1002277e2e41",
        pattern: "(?i)\\b(?:localhost|127\\.0\\.0\\.1|\\[::1\\])(?::\\d+)?\\b",
        engine: "Go regexp (RE2)",
        url: "https://github.com/johnjallday/ori-agent/blob/4a71292df2217e6d4c28c5b2577c5a5ceeec9c5f/internal/runtimecapability/service.go#L24",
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
        index: 16608usize,
        id: "90d6cb36e9367c7a",
        pattern: "(?i)\\bCREATE\\s+(OR\\s+REPLACE\\s+)?(FUNCTION|PROCEDURE|TYPE)\\b|\\bBEGIN\\b",
        engine: "Go regexp (RE2)",
        url: "https://github.com/dosco/graphjin/blob/338293d0ea5d629776a8ba02a23cbddb08ccc1cd/tests/dbint_test.go#L596",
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
        index: 16290usize,
        id: "d79430c1e74c13bf",
        pattern: "(?i)\\b(?:CRO\\s*(?:No\\.?|Number|Reg(?:istration)?\\.?(?:\\s*(?:No\\.?|Number))?)|Compan(?:y|ies)\\s+Registration(?:\\s+Office)?(?:\\s+No\\.?|\\s+Number)?|registered\\s+number)\\s*[:#]?\\s*\\d{5,7}\\b",
        engine: "Go regexp (RE2)",
        url: "https://github.com/baditaflorin/go_tos_finder/blob/2b7714f9e9ea5c3b2b71aad173a886671944b9a2/imprint_vat.go#L258",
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
        index: 16280usize,
        id: "d0240d3d8b92b4f1",
        pattern: "(?i)\\b(?:Org(?:anisasjonsnr|\\.?\\s?nr)?|MVA)\\.?\\s*[:#]?\\s*(?:NO)?\\s*\\d{3}\\s?\\d{3}\\s?\\d{3}(?:\\s?MVA)?\\b",
        engine: "Go regexp (RE2)",
        url: "https://github.com/baditaflorin/go_tos_finder/blob/2b7714f9e9ea5c3b2b71aad173a886671944b9a2/imprint_vat.go#L168",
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
        index: 16226usize,
        id: "3f1ba9d27bd86a79",
        pattern: "\\b\\d+(?:-\\d+)?(\\\\\\.\\d+)+(-\\w+)?\\b|\\b\\d+-\\d{6,8}(\\\\\\.\\d+)?\\b|\\b(19|20)\\d{2}\\d{2}\\d{2}(\\\\\\.\\d+)?\\b|\\b\\d{6,8}(\\\\\\.\\d+)?\\b",
        engine: "Go regexp (RE2)",
        url: "https://github.com/Tabatskyi/foss-seeder/blob/0becad1dd109a079ca8efdd2833ee2d6d7579a4f/src/internal/web/handlers.go#L344",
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
        index: 15812usize,
        id: "44ebf3bddabb0210",
        pattern: "\\b(?:argument|parameter|param|filter)\\s+(?:is\\s+)?required\\b",
        engine: "Go regexp (RE2)",
        url: "https://github.com/mvanhorn/printing-press-library/blob/1af8d703aa36f1da832b5146e0948acfaa7620b9/library/food-and-dining/cookunity/internal/cli/helpers.go#L429",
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
        index: 8174usize,
        id: "48eecc13d06dd727",
        pattern: "\\s*(//\\s*)?$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/golangci/golangci-lint/blob/f34e0bb6c3f4a48513018de81894f5bca1e186c1/pkg/golinters/nolintlint/internal/nolintlint.go",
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
        index: 3523usize,
        id: "30fe3b3fef218713",
        pattern: ".*~([^~.]+)(?:\\.[^.]+)?$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/syncthing/syncthing/blob/9af3c75f377c51a7e3f285704025385104d8f428/lib/versioner/util.go",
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
        index: 16299usize,
        id: "cc4d68dbb2dd8dfb",
        pattern: "(?i)(?:Αρ\\.\\s*)?Γ\\.?\\s?Ε\\.?\\s?ΜΗ\\.?\\s*[:#]?\\s*\\d{6,15}\\b",
        engine: "Go regexp (RE2)",
        url: "https://github.com/baditaflorin/go_tos_finder/blob/2b7714f9e9ea5c3b2b71aad173a886671944b9a2/imprint_vat.go#L403",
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
        index: 15816usize,
        id: "1ef3f8cb7f22c581",
        pattern: "(?:\\+\\d{1,3}[\\s.\\-]?)?(?:\\(\\d{3}\\)[\\s.\\-]?|\\b\\d{3}[\\s.\\-])\\d{3}[\\s.\\-]\\d{4}\\b",
        engine: "Go regexp (RE2)",
        url: "https://github.com/mvanhorn/printing-press-library/blob/1af8d703aa36f1da832b5146e0948acfaa7620b9/library/food-and-dining/forkable/internal/learn/recall.go#L1107",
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
        index: 13087usize,
        id: "22b4638ec553d3f5",
        pattern: "at \\<(.*?)(\\.{3})?\\>:",
        engine: "Go regexp (RE2)",
        url: "https://github.com/gohugoio/hugo/blob/a25af7facfc9de3f17bcd82a9268ded595f0adb4/tpl/tplimpl/templatestore.go",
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
        index: 16649usize,
        id: "41cfa8504d0b653a",
        pattern: "syncthing\\s+(v[^\\s]+)\\s+\"([^\"]+)\"\\s\\(([^\\s]+)\\s+([^-]+)-([^)]+)\\)\\s+([^\\s]+)[^\\[]*(?:\\[(.+)\\])?$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/punksm4ck/syncthing/blob/6b9fa76c01f4852be3e22c1a785589da9fb93bc0/lib/build/parse.go#L19",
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
        index: 6579usize,
        id: "0ee084d80f14e9a4",
        pattern: "\\+sp\\d+(?:p\\d+)?$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/aquasecurity/trivy/blob/dc3c56eed58ab21c7e08d26757c517bc946a86c5/pkg/detector/library/seal/seal.go",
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
        index: 3406usize,
        id: "bb149def2d7a288c",
        pattern: "-sp\\d+(?:p\\d+)?$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/aquasecurity/trivy/blob/dc3c56eed58ab21c7e08d26757c517bc946a86c5/pkg/detector/library/seal/seal.go",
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
        index: 6667usize,
        id: "ff3a09f0a75aaad0",
        pattern: "\\.0\\.1\\.sp\\d+(?:p\\d+)?$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/aquasecurity/trivy/blob/dc3c56eed58ab21c7e08d26757c517bc946a86c5/pkg/detector/library/seal/seal.go",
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
        index: 3407usize,
        id: "4308340ac8ce2a5b",
        pattern: "-sp\\d+(?:p\\d+)?(?:\\+incompatible)?$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/aquasecurity/trivy/blob/dc3c56eed58ab21c7e08d26757c517bc946a86c5/pkg/detector/library/seal/seal.go",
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
        index: 13410usize,
        id: "1d45a3fa76a98a0c",
        pattern: "https?://(?:\\S+/)[\\w_.-]+/[\\w_.-]+/pulls/((?:\\w{1,10}-)?[1-9][0-9]*)/files([\\?|#](\\S+)?)?\\b",
        engine: "Go regexp (RE2)",
        url: "https://github.com/go-gitea/gitea/blob/90c43e8e782e303aff163d35b3f54522292b8258/modules/markup/html.go",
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
        index: 13409usize,
        id: "162bc8f6ec041f70",
        pattern: "https?://(?:\\S+/)[\\w_.-]+/[\\w_.-]+/(?:issues|pulls)/((?:\\w{1,10}-)?[1-9][0-9]*)([\\?|#](\\S+)?)?\\b",
        engine: "Go regexp (RE2)",
        url: "https://github.com/go-gitea/gitea/blob/90c43e8e782e303aff163d35b3f54522292b8258/modules/markup/html.go",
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
        index: 16022usize,
        id: "3eaebd350d80d2a0",
        pattern: "(?:^|\\s)sing-box-easy(?:\\[\\d+\\])?:",
        engine: "Go regexp (RE2)",
        url: "https://github.com/SealinGp/sing-box-easy/blob/b49da3c5175b88963a07b8cfc9336599746137f6/app/pkg/service/logs.go#L134",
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
    fn setup_rust_d84821126587e559(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D84821126587E559,
        GROUP_NAME,
        "count_rust_i_bcompany_s_registration_d84821126587e559"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d84821126587e559)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d84821126587e559)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d84821126587e559)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d84821126587e559)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d84821126587e559)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d84821126587e559)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d84821126587e559)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d84821126587e559)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d84821126587e559)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d84821126587e559)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d84821126587e559)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d84821126587e559)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d84821126587e559)]
    fn rust_d84821126587e559(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d84821126587e559"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d84821126587e559(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D84821126587E559,
        GROUP_NAME,
        "count_rust_i_bcompany_s_registration_d84821126587e559"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d84821126587e559)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d84821126587e559)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d84821126587e559)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d84821126587e559)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d84821126587e559)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d84821126587e559)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d84821126587e559)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d84821126587e559)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d84821126587e559)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d84821126587e559)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d84821126587e559)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d84821126587e559)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d84821126587e559)]
    fn reference_d84821126587e559(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d84821126587e559"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e50eaca76b9c9b0c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E50EACA76B9C9B0C,
        GROUP_NAME,
        "count_rust_i_bvat_s_registration_e50eaca76b9c9b0c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e50eaca76b9c9b0c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e50eaca76b9c9b0c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e50eaca76b9c9b0c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e50eaca76b9c9b0c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e50eaca76b9c9b0c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e50eaca76b9c9b0c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e50eaca76b9c9b0c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e50eaca76b9c9b0c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e50eaca76b9c9b0c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e50eaca76b9c9b0c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e50eaca76b9c9b0c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e50eaca76b9c9b0c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e50eaca76b9c9b0c)]
    fn rust_e50eaca76b9c9b0c(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e50eaca76b9c9b0c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e50eaca76b9c9b0c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E50EACA76B9C9B0C,
        GROUP_NAME,
        "count_rust_i_bvat_s_registration_e50eaca76b9c9b0c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e50eaca76b9c9b0c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e50eaca76b9c9b0c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e50eaca76b9c9b0c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e50eaca76b9c9b0c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e50eaca76b9c9b0c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e50eaca76b9c9b0c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e50eaca76b9c9b0c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e50eaca76b9c9b0c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e50eaca76b9c9b0c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e50eaca76b9c9b0c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e50eaca76b9c9b0c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e50eaca76b9c9b0c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e50eaca76b9c9b0c)]
    fn reference_e50eaca76b9c9b0c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e50eaca76b9c9b0c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d06958ea8c3e885e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D06958EA8C3E885E,
        GROUP_NAME,
        "count_rust_i_brcs_s_luxembourg_d06958ea8c3e885e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d06958ea8c3e885e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d06958ea8c3e885e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d06958ea8c3e885e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d06958ea8c3e885e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d06958ea8c3e885e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d06958ea8c3e885e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d06958ea8c3e885e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d06958ea8c3e885e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d06958ea8c3e885e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d06958ea8c3e885e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d06958ea8c3e885e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d06958ea8c3e885e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d06958ea8c3e885e)]
    fn rust_d06958ea8c3e885e(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d06958ea8c3e885e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d06958ea8c3e885e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D06958EA8C3E885E,
        GROUP_NAME,
        "count_rust_i_brcs_s_luxembourg_d06958ea8c3e885e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d06958ea8c3e885e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d06958ea8c3e885e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d06958ea8c3e885e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d06958ea8c3e885e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d06958ea8c3e885e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d06958ea8c3e885e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d06958ea8c3e885e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d06958ea8c3e885e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d06958ea8c3e885e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d06958ea8c3e885e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d06958ea8c3e885e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d06958ea8c3e885e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d06958ea8c3e885e)]
    fn reference_d06958ea8c3e885e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d06958ea8c3e885e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_90c2eaea9e689eb0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_90C2EAEA9E689EB0,
        GROUP_NAME,
        "count_rust_b_d_d_w_90c2eaea9e689eb0"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_90c2eaea9e689eb0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_90c2eaea9e689eb0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_90c2eaea9e689eb0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_90c2eaea9e689eb0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_90c2eaea9e689eb0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_90c2eaea9e689eb0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_90c2eaea9e689eb0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_90c2eaea9e689eb0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_90c2eaea9e689eb0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_90c2eaea9e689eb0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_90c2eaea9e689eb0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_90c2eaea9e689eb0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_90c2eaea9e689eb0)]
    fn rust_90c2eaea9e689eb0(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_90c2eaea9e689eb0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_90c2eaea9e689eb0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_90C2EAEA9E689EB0,
        GROUP_NAME,
        "count_rust_b_d_d_w_90c2eaea9e689eb0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_90c2eaea9e689eb0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_90c2eaea9e689eb0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_90c2eaea9e689eb0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_90c2eaea9e689eb0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_90c2eaea9e689eb0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_90c2eaea9e689eb0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_90c2eaea9e689eb0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_90c2eaea9e689eb0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_90c2eaea9e689eb0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_90c2eaea9e689eb0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_90c2eaea9e689eb0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_90c2eaea9e689eb0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_90c2eaea9e689eb0)]
    fn reference_90c2eaea9e689eb0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_90c2eaea9e689eb0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2a011cdc384f57b6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2A011CDC384F57B6,
        GROUP_NAME,
        "count_rust_b_d_d_d_2a011cdc384f57b6"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2a011cdc384f57b6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2a011cdc384f57b6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2a011cdc384f57b6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2a011cdc384f57b6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2a011cdc384f57b6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2a011cdc384f57b6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2a011cdc384f57b6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2a011cdc384f57b6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2a011cdc384f57b6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2a011cdc384f57b6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2a011cdc384f57b6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2a011cdc384f57b6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2a011cdc384f57b6)]
    fn rust_2a011cdc384f57b6(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2a011cdc384f57b6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2a011cdc384f57b6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2A011CDC384F57B6,
        GROUP_NAME,
        "count_rust_b_d_d_d_2a011cdc384f57b6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2a011cdc384f57b6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2a011cdc384f57b6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2a011cdc384f57b6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2a011cdc384f57b6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2a011cdc384f57b6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2a011cdc384f57b6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2a011cdc384f57b6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2a011cdc384f57b6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2a011cdc384f57b6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2a011cdc384f57b6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2a011cdc384f57b6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2a011cdc384f57b6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2a011cdc384f57b6)]
    fn reference_2a011cdc384f57b6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2a011cdc384f57b6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9422be409576af5f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9422BE409576AF5F,
        GROUP_NAME,
        "count_rust_b_numero_s_rea_9422be409576af5f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9422be409576af5f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9422be409576af5f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9422be409576af5f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9422be409576af5f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9422be409576af5f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9422be409576af5f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9422be409576af5f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9422be409576af5f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9422be409576af5f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9422be409576af5f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9422be409576af5f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9422be409576af5f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9422be409576af5f)]
    fn rust_9422be409576af5f(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9422be409576af5f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9422be409576af5f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9422BE409576AF5F,
        GROUP_NAME,
        "count_rust_b_numero_s_rea_9422be409576af5f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9422be409576af5f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9422be409576af5f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9422be409576af5f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9422be409576af5f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9422be409576af5f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9422be409576af5f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9422be409576af5f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9422be409576af5f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9422be409576af5f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9422be409576af5f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9422be409576af5f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9422be409576af5f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9422be409576af5f)]
    fn reference_9422be409576af5f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9422be409576af5f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b69e47c688fe916a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B69E47C688FE916A,
        GROUP_NAME,
        "count_rust_bmissing_s_a_s_b69e47c688fe916a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b69e47c688fe916a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b69e47c688fe916a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b69e47c688fe916a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b69e47c688fe916a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b69e47c688fe916a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b69e47c688fe916a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b69e47c688fe916a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b69e47c688fe916a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b69e47c688fe916a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b69e47c688fe916a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b69e47c688fe916a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b69e47c688fe916a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b69e47c688fe916a)]
    fn rust_b69e47c688fe916a(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b69e47c688fe916a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b69e47c688fe916a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B69E47C688FE916A,
        GROUP_NAME,
        "count_rust_bmissing_s_a_s_b69e47c688fe916a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b69e47c688fe916a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b69e47c688fe916a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b69e47c688fe916a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b69e47c688fe916a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b69e47c688fe916a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b69e47c688fe916a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b69e47c688fe916a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b69e47c688fe916a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b69e47c688fe916a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b69e47c688fe916a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b69e47c688fe916a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b69e47c688fe916a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b69e47c688fe916a)]
    fn reference_b69e47c688fe916a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b69e47c688fe916a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_78f220d623abfeed(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_78F220D623ABFEED,
        GROUP_NAME,
        "count_rust_brequired_s_argument_paramet_78f220d623abfeed"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_78f220d623abfeed)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_78f220d623abfeed)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_78f220d623abfeed)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_78f220d623abfeed)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_78f220d623abfeed)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_78f220d623abfeed)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_78f220d623abfeed)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_78f220d623abfeed)]
    #[bench::space_run(args = (8usize), setup = setup_rust_78f220d623abfeed)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_78f220d623abfeed)]
    #[bench::alternating(args = (10usize), setup = setup_rust_78f220d623abfeed)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_78f220d623abfeed)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_78f220d623abfeed)]
    fn rust_78f220d623abfeed(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_78f220d623abfeed"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_78f220d623abfeed(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_78F220D623ABFEED,
        GROUP_NAME,
        "count_rust_brequired_s_argument_paramet_78f220d623abfeed"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_78f220d623abfeed)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_78f220d623abfeed)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_78f220d623abfeed)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_78f220d623abfeed)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_78f220d623abfeed)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_78f220d623abfeed)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_78f220d623abfeed)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_78f220d623abfeed)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_78f220d623abfeed)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_78f220d623abfeed)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_78f220d623abfeed)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_78f220d623abfeed)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_78f220d623abfeed)]
    fn reference_78f220d623abfeed(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_78f220d623abfeed"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a6e52e95dc60bfe9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A6E52E95DC60BFE9,
        GROUP_NAME,
        "count_rust_bregon_s_s_d_a6e52e95dc60bfe9"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a6e52e95dc60bfe9)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a6e52e95dc60bfe9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a6e52e95dc60bfe9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a6e52e95dc60bfe9)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a6e52e95dc60bfe9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a6e52e95dc60bfe9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a6e52e95dc60bfe9)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a6e52e95dc60bfe9)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a6e52e95dc60bfe9)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a6e52e95dc60bfe9)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a6e52e95dc60bfe9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a6e52e95dc60bfe9)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a6e52e95dc60bfe9)]
    fn rust_a6e52e95dc60bfe9(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a6e52e95dc60bfe9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a6e52e95dc60bfe9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A6E52E95DC60BFE9,
        GROUP_NAME,
        "count_rust_bregon_s_s_d_a6e52e95dc60bfe9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a6e52e95dc60bfe9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a6e52e95dc60bfe9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a6e52e95dc60bfe9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a6e52e95dc60bfe9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a6e52e95dc60bfe9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a6e52e95dc60bfe9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a6e52e95dc60bfe9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a6e52e95dc60bfe9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a6e52e95dc60bfe9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a6e52e95dc60bfe9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a6e52e95dc60bfe9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a6e52e95dc60bfe9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a6e52e95dc60bfe9)]
    fn reference_a6e52e95dc60bfe9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a6e52e95dc60bfe9"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_90a2a7b7c9b1d1ad(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_90A2A7B7C9B1D1AD,
        GROUP_NAME,
        "count_rust_bargument_s_is_s_90a2a7b7c9b1d1ad"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_90a2a7b7c9b1d1ad)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_90a2a7b7c9b1d1ad)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_90a2a7b7c9b1d1ad)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_90a2a7b7c9b1d1ad)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_90a2a7b7c9b1d1ad)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_90a2a7b7c9b1d1ad)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_90a2a7b7c9b1d1ad)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_90a2a7b7c9b1d1ad)]
    #[bench::space_run(args = (8usize), setup = setup_rust_90a2a7b7c9b1d1ad)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_90a2a7b7c9b1d1ad)]
    #[bench::alternating(args = (10usize), setup = setup_rust_90a2a7b7c9b1d1ad)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_90a2a7b7c9b1d1ad)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_90a2a7b7c9b1d1ad)]
    fn rust_90a2a7b7c9b1d1ad(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_90a2a7b7c9b1d1ad"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_90a2a7b7c9b1d1ad(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_90A2A7B7C9B1D1AD,
        GROUP_NAME,
        "count_rust_bargument_s_is_s_90a2a7b7c9b1d1ad"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_90a2a7b7c9b1d1ad)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_90a2a7b7c9b1d1ad)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_90a2a7b7c9b1d1ad)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_90a2a7b7c9b1d1ad)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_90a2a7b7c9b1d1ad)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_90a2a7b7c9b1d1ad)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_90a2a7b7c9b1d1ad)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_90a2a7b7c9b1d1ad)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_90a2a7b7c9b1d1ad)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_90a2a7b7c9b1d1ad)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_90a2a7b7c9b1d1ad)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_90a2a7b7c9b1d1ad)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_90a2a7b7c9b1d1ad)]
    fn reference_90a2a7b7c9b1d1ad(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_90a2a7b7c9b1d1ad"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2849d2bec005154c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2849D2BEC005154C,
        GROUP_NAME,
        "count_rust_bche_d_3_d_2849d2bec005154c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2849d2bec005154c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2849d2bec005154c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2849d2bec005154c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2849d2bec005154c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2849d2bec005154c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2849d2bec005154c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2849d2bec005154c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2849d2bec005154c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2849d2bec005154c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2849d2bec005154c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2849d2bec005154c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2849d2bec005154c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2849d2bec005154c)]
    fn rust_2849d2bec005154c(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2849d2bec005154c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2849d2bec005154c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2849D2BEC005154C,
        GROUP_NAME,
        "count_rust_bche_d_3_d_2849d2bec005154c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2849d2bec005154c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2849d2bec005154c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2849d2bec005154c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2849d2bec005154c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2849d2bec005154c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2849d2bec005154c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2849d2bec005154c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2849d2bec005154c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2849d2bec005154c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2849d2bec005154c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2849d2bec005154c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2849d2bec005154c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2849d2bec005154c)]
    fn reference_2849d2bec005154c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2849d2bec005154c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7c0300c7a5b641b7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7C0300C7A5B641B7,
        GROUP_NAME,
        "count_rust_bkvk_nr_s_s_7c0300c7a5b641b7"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7c0300c7a5b641b7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7c0300c7a5b641b7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7c0300c7a5b641b7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7c0300c7a5b641b7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7c0300c7a5b641b7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7c0300c7a5b641b7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7c0300c7a5b641b7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7c0300c7a5b641b7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7c0300c7a5b641b7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7c0300c7a5b641b7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7c0300c7a5b641b7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7c0300c7a5b641b7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7c0300c7a5b641b7)]
    fn rust_7c0300c7a5b641b7(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7c0300c7a5b641b7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7c0300c7a5b641b7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7C0300C7A5B641B7,
        GROUP_NAME,
        "count_rust_bkvk_nr_s_s_7c0300c7a5b641b7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7c0300c7a5b641b7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7c0300c7a5b641b7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7c0300c7a5b641b7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7c0300c7a5b641b7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7c0300c7a5b641b7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7c0300c7a5b641b7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7c0300c7a5b641b7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7c0300c7a5b641b7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7c0300c7a5b641b7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7c0300c7a5b641b7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7c0300c7a5b641b7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7c0300c7a5b641b7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7c0300c7a5b641b7)]
    fn reference_7c0300c7a5b641b7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7c0300c7a5b641b7"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3f918dede4bde84c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3F918DEDE4BDE84C,
        GROUP_NAME,
        "count_rust_i_b_company_s_3f918dede4bde84c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3f918dede4bde84c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3f918dede4bde84c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3f918dede4bde84c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3f918dede4bde84c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3f918dede4bde84c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3f918dede4bde84c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3f918dede4bde84c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3f918dede4bde84c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3f918dede4bde84c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3f918dede4bde84c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3f918dede4bde84c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3f918dede4bde84c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3f918dede4bde84c)]
    fn rust_3f918dede4bde84c(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3f918dede4bde84c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3f918dede4bde84c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3F918DEDE4BDE84C,
        GROUP_NAME,
        "count_rust_i_b_company_s_3f918dede4bde84c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3f918dede4bde84c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3f918dede4bde84c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3f918dede4bde84c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3f918dede4bde84c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3f918dede4bde84c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3f918dede4bde84c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3f918dede4bde84c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3f918dede4bde84c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3f918dede4bde84c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3f918dede4bde84c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3f918dede4bde84c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3f918dede4bde84c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3f918dede4bde84c)]
    fn reference_3f918dede4bde84c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3f918dede4bde84c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8d3a1002277e2e41(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8D3A1002277E2E41,
        GROUP_NAME,
        "count_rust_i_b_localhost_127_8d3a1002277e2e41"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8d3a1002277e2e41)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8d3a1002277e2e41)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8d3a1002277e2e41)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8d3a1002277e2e41)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8d3a1002277e2e41)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8d3a1002277e2e41)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8d3a1002277e2e41)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8d3a1002277e2e41)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8d3a1002277e2e41)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8d3a1002277e2e41)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8d3a1002277e2e41)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8d3a1002277e2e41)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8d3a1002277e2e41)]
    fn rust_8d3a1002277e2e41(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8d3a1002277e2e41"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8d3a1002277e2e41(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8D3A1002277E2E41,
        GROUP_NAME,
        "count_rust_i_b_localhost_127_8d3a1002277e2e41"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8d3a1002277e2e41)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8d3a1002277e2e41)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8d3a1002277e2e41)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8d3a1002277e2e41)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8d3a1002277e2e41)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8d3a1002277e2e41)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8d3a1002277e2e41)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8d3a1002277e2e41)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8d3a1002277e2e41)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8d3a1002277e2e41)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8d3a1002277e2e41)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8d3a1002277e2e41)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8d3a1002277e2e41)]
    fn reference_8d3a1002277e2e41(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8d3a1002277e2e41"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_90d6cb36e9367c7a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_90D6CB36E9367C7A,
        GROUP_NAME,
        "count_rust_i_bcreate_s_or_90d6cb36e9367c7a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_90d6cb36e9367c7a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_90d6cb36e9367c7a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_90d6cb36e9367c7a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_90d6cb36e9367c7a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_90d6cb36e9367c7a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_90d6cb36e9367c7a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_90d6cb36e9367c7a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_90d6cb36e9367c7a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_90d6cb36e9367c7a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_90d6cb36e9367c7a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_90d6cb36e9367c7a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_90d6cb36e9367c7a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_90d6cb36e9367c7a)]
    fn rust_90d6cb36e9367c7a(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_90d6cb36e9367c7a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_90d6cb36e9367c7a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_90D6CB36E9367C7A,
        GROUP_NAME,
        "count_rust_i_bcreate_s_or_90d6cb36e9367c7a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_90d6cb36e9367c7a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_90d6cb36e9367c7a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_90d6cb36e9367c7a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_90d6cb36e9367c7a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_90d6cb36e9367c7a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_90d6cb36e9367c7a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_90d6cb36e9367c7a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_90d6cb36e9367c7a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_90d6cb36e9367c7a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_90d6cb36e9367c7a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_90d6cb36e9367c7a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_90d6cb36e9367c7a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_90d6cb36e9367c7a)]
    fn reference_90d6cb36e9367c7a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_90d6cb36e9367c7a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d79430c1e74c13bf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D79430C1E74C13BF,
        GROUP_NAME,
        "count_rust_i_b_cro_s_d79430c1e74c13bf"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d79430c1e74c13bf)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d79430c1e74c13bf)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d79430c1e74c13bf)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d79430c1e74c13bf)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d79430c1e74c13bf)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d79430c1e74c13bf)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d79430c1e74c13bf)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d79430c1e74c13bf)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d79430c1e74c13bf)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d79430c1e74c13bf)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d79430c1e74c13bf)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d79430c1e74c13bf)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d79430c1e74c13bf)]
    fn rust_d79430c1e74c13bf(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d79430c1e74c13bf"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d79430c1e74c13bf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D79430C1E74C13BF,
        GROUP_NAME,
        "count_rust_i_b_cro_s_d79430c1e74c13bf"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d79430c1e74c13bf)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d79430c1e74c13bf)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d79430c1e74c13bf)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d79430c1e74c13bf)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d79430c1e74c13bf)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d79430c1e74c13bf)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d79430c1e74c13bf)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d79430c1e74c13bf)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d79430c1e74c13bf)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d79430c1e74c13bf)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d79430c1e74c13bf)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d79430c1e74c13bf)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d79430c1e74c13bf)]
    fn reference_d79430c1e74c13bf(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d79430c1e74c13bf"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d0240d3d8b92b4f1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D0240D3D8B92B4F1,
        GROUP_NAME,
        "count_rust_i_b_org_anisasjonsnr_d0240d3d8b92b4f1"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d0240d3d8b92b4f1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d0240d3d8b92b4f1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d0240d3d8b92b4f1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d0240d3d8b92b4f1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d0240d3d8b92b4f1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d0240d3d8b92b4f1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d0240d3d8b92b4f1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d0240d3d8b92b4f1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d0240d3d8b92b4f1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d0240d3d8b92b4f1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d0240d3d8b92b4f1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d0240d3d8b92b4f1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d0240d3d8b92b4f1)]
    fn rust_d0240d3d8b92b4f1(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d0240d3d8b92b4f1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d0240d3d8b92b4f1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D0240D3D8B92B4F1,
        GROUP_NAME,
        "count_rust_i_b_org_anisasjonsnr_d0240d3d8b92b4f1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d0240d3d8b92b4f1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d0240d3d8b92b4f1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d0240d3d8b92b4f1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d0240d3d8b92b4f1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d0240d3d8b92b4f1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d0240d3d8b92b4f1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d0240d3d8b92b4f1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d0240d3d8b92b4f1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d0240d3d8b92b4f1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d0240d3d8b92b4f1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d0240d3d8b92b4f1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d0240d3d8b92b4f1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d0240d3d8b92b4f1)]
    fn reference_d0240d3d8b92b4f1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d0240d3d8b92b4f1"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3f1ba9d27bd86a79(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3F1BA9D27BD86A79,
        GROUP_NAME,
        "count_rust_b_d_d_d_3f1ba9d27bd86a79"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3f1ba9d27bd86a79)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3f1ba9d27bd86a79)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3f1ba9d27bd86a79)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3f1ba9d27bd86a79)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3f1ba9d27bd86a79)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3f1ba9d27bd86a79)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3f1ba9d27bd86a79)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3f1ba9d27bd86a79)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3f1ba9d27bd86a79)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3f1ba9d27bd86a79)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3f1ba9d27bd86a79)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3f1ba9d27bd86a79)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3f1ba9d27bd86a79)]
    fn rust_3f1ba9d27bd86a79(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3f1ba9d27bd86a79"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3f1ba9d27bd86a79(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3F1BA9D27BD86A79,
        GROUP_NAME,
        "count_rust_b_d_d_d_3f1ba9d27bd86a79"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3f1ba9d27bd86a79)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3f1ba9d27bd86a79)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3f1ba9d27bd86a79)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3f1ba9d27bd86a79)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3f1ba9d27bd86a79)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3f1ba9d27bd86a79)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3f1ba9d27bd86a79)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3f1ba9d27bd86a79)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3f1ba9d27bd86a79)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3f1ba9d27bd86a79)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3f1ba9d27bd86a79)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3f1ba9d27bd86a79)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3f1ba9d27bd86a79)]
    fn reference_3f1ba9d27bd86a79(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3f1ba9d27bd86a79"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_44ebf3bddabb0210(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_44EBF3BDDABB0210,
        GROUP_NAME,
        "count_rust_b_argument_parameter_param_44ebf3bddabb0210"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_44ebf3bddabb0210)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_44ebf3bddabb0210)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_44ebf3bddabb0210)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_44ebf3bddabb0210)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_44ebf3bddabb0210)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_44ebf3bddabb0210)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_44ebf3bddabb0210)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_44ebf3bddabb0210)]
    #[bench::space_run(args = (8usize), setup = setup_rust_44ebf3bddabb0210)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_44ebf3bddabb0210)]
    #[bench::alternating(args = (10usize), setup = setup_rust_44ebf3bddabb0210)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_44ebf3bddabb0210)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_44ebf3bddabb0210)]
    fn rust_44ebf3bddabb0210(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_44ebf3bddabb0210"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_44ebf3bddabb0210(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_44EBF3BDDABB0210,
        GROUP_NAME,
        "count_rust_b_argument_parameter_param_44ebf3bddabb0210"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_44ebf3bddabb0210)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_44ebf3bddabb0210)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_44ebf3bddabb0210)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_44ebf3bddabb0210)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_44ebf3bddabb0210)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_44ebf3bddabb0210)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_44ebf3bddabb0210)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_44ebf3bddabb0210)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_44ebf3bddabb0210)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_44ebf3bddabb0210)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_44ebf3bddabb0210)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_44ebf3bddabb0210)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_44ebf3bddabb0210)]
    fn reference_44ebf3bddabb0210(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_44ebf3bddabb0210"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_48eecc13d06dd727(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_48EECC13D06DD727, GROUP_NAME, "count_rust_s_s_48eecc13d06dd727")]
    #[bench::empty(args = (0usize), setup = setup_rust_48eecc13d06dd727)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_48eecc13d06dd727)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_48eecc13d06dd727)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_48eecc13d06dd727)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_48eecc13d06dd727)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_48eecc13d06dd727)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_48eecc13d06dd727)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_48eecc13d06dd727)]
    #[bench::space_run(args = (8usize), setup = setup_rust_48eecc13d06dd727)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_48eecc13d06dd727)]
    #[bench::alternating(args = (10usize), setup = setup_rust_48eecc13d06dd727)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_48eecc13d06dd727)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_48eecc13d06dd727)]
    fn rust_48eecc13d06dd727(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_48eecc13d06dd727"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_48eecc13d06dd727(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_48EECC13D06DD727,
        GROUP_NAME,
        "count_rust_s_s_48eecc13d06dd727"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_48eecc13d06dd727)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_48eecc13d06dd727)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_48eecc13d06dd727)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_48eecc13d06dd727)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_48eecc13d06dd727)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_48eecc13d06dd727)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_48eecc13d06dd727)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_48eecc13d06dd727)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_48eecc13d06dd727)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_48eecc13d06dd727)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_48eecc13d06dd727)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_48eecc13d06dd727)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_48eecc13d06dd727)]
    fn reference_48eecc13d06dd727(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_48eecc13d06dd727"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_30fe3b3fef218713(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_30FE3B3FEF218713,
        GROUP_NAME,
        "count_rust_pattern_30fe3b3fef218713"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_30fe3b3fef218713)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_30fe3b3fef218713)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_30fe3b3fef218713)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_30fe3b3fef218713)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_30fe3b3fef218713)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_30fe3b3fef218713)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_30fe3b3fef218713)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_30fe3b3fef218713)]
    #[bench::space_run(args = (8usize), setup = setup_rust_30fe3b3fef218713)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_30fe3b3fef218713)]
    #[bench::alternating(args = (10usize), setup = setup_rust_30fe3b3fef218713)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_30fe3b3fef218713)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_30fe3b3fef218713)]
    fn rust_30fe3b3fef218713(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_30fe3b3fef218713"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_30fe3b3fef218713(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_30FE3B3FEF218713,
        GROUP_NAME,
        "count_rust_pattern_30fe3b3fef218713"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_30fe3b3fef218713)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_30fe3b3fef218713)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_30fe3b3fef218713)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_30fe3b3fef218713)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_30fe3b3fef218713)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_30fe3b3fef218713)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_30fe3b3fef218713)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_30fe3b3fef218713)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_30fe3b3fef218713)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_30fe3b3fef218713)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_30fe3b3fef218713)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_30fe3b3fef218713)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_30fe3b3fef218713)]
    fn reference_30fe3b3fef218713(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_30fe3b3fef218713"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_cc4d68dbb2dd8dfb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_CC4D68DBB2DD8DFB,
        GROUP_NAME,
        "count_rust_i_s_s_s_cc4d68dbb2dd8dfb"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_cc4d68dbb2dd8dfb)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_cc4d68dbb2dd8dfb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_cc4d68dbb2dd8dfb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_cc4d68dbb2dd8dfb)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_cc4d68dbb2dd8dfb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_cc4d68dbb2dd8dfb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_cc4d68dbb2dd8dfb)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_cc4d68dbb2dd8dfb)]
    #[bench::space_run(args = (8usize), setup = setup_rust_cc4d68dbb2dd8dfb)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_cc4d68dbb2dd8dfb)]
    #[bench::alternating(args = (10usize), setup = setup_rust_cc4d68dbb2dd8dfb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_cc4d68dbb2dd8dfb)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_cc4d68dbb2dd8dfb)]
    fn rust_cc4d68dbb2dd8dfb(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_cc4d68dbb2dd8dfb"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_cc4d68dbb2dd8dfb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CC4D68DBB2DD8DFB,
        GROUP_NAME,
        "count_rust_i_s_s_s_cc4d68dbb2dd8dfb"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_cc4d68dbb2dd8dfb)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_cc4d68dbb2dd8dfb)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_cc4d68dbb2dd8dfb)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_cc4d68dbb2dd8dfb)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_cc4d68dbb2dd8dfb)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_cc4d68dbb2dd8dfb)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_cc4d68dbb2dd8dfb)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_cc4d68dbb2dd8dfb)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_cc4d68dbb2dd8dfb)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_cc4d68dbb2dd8dfb)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_cc4d68dbb2dd8dfb)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_cc4d68dbb2dd8dfb)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_cc4d68dbb2dd8dfb)]
    fn reference_cc4d68dbb2dd8dfb(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_cc4d68dbb2dd8dfb"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1ef3f8cb7f22c581(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1EF3F8CB7F22C581,
        GROUP_NAME,
        "count_rust_d_1_3_s_1ef3f8cb7f22c581"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1ef3f8cb7f22c581)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1ef3f8cb7f22c581)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1ef3f8cb7f22c581)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1ef3f8cb7f22c581)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1ef3f8cb7f22c581)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1ef3f8cb7f22c581)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1ef3f8cb7f22c581)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1ef3f8cb7f22c581)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1ef3f8cb7f22c581)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1ef3f8cb7f22c581)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1ef3f8cb7f22c581)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1ef3f8cb7f22c581)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1ef3f8cb7f22c581)]
    fn rust_1ef3f8cb7f22c581(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1ef3f8cb7f22c581"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1ef3f8cb7f22c581(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1EF3F8CB7F22C581,
        GROUP_NAME,
        "count_rust_d_1_3_s_1ef3f8cb7f22c581"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1ef3f8cb7f22c581)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1ef3f8cb7f22c581)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1ef3f8cb7f22c581)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1ef3f8cb7f22c581)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1ef3f8cb7f22c581)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1ef3f8cb7f22c581)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1ef3f8cb7f22c581)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1ef3f8cb7f22c581)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1ef3f8cb7f22c581)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1ef3f8cb7f22c581)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1ef3f8cb7f22c581)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1ef3f8cb7f22c581)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1ef3f8cb7f22c581)]
    fn reference_1ef3f8cb7f22c581(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1ef3f8cb7f22c581"
        );
        std::hint::black_box(result)
    }
    fn setup_native_22b4638ec553d3f5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_22B4638EC553D3F5, GROUP_NAME, "count_go_at_3_22b4638ec553d3f5")]
    #[bench::empty(args = (0usize), setup = setup_native_22b4638ec553d3f5)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_22b4638ec553d3f5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_22b4638ec553d3f5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_22b4638ec553d3f5)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_22b4638ec553d3f5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_22b4638ec553d3f5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_22b4638ec553d3f5)]
    #[bench::zero_run(args = (7usize), setup = setup_native_22b4638ec553d3f5)]
    #[bench::space_run(args = (8usize), setup = setup_native_22b4638ec553d3f5)]
    #[bench::newline_run(args = (9usize), setup = setup_native_22b4638ec553d3f5)]
    #[bench::alternating(args = (10usize), setup = setup_native_22b4638ec553d3f5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_22b4638ec553d3f5)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_22b4638ec553d3f5)]
    fn native_22b4638ec553d3f5(input: support::Input) -> usize {
        let result = native_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_22b4638ec553d3f5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_22b4638ec553d3f5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_22B4638EC553D3F5, GROUP_NAME, "count_rust_at_3_22b4638ec553d3f5")]
    #[bench::empty(args = (0usize), setup = setup_rust_22b4638ec553d3f5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_22b4638ec553d3f5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_22b4638ec553d3f5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_22b4638ec553d3f5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_22b4638ec553d3f5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_22b4638ec553d3f5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_22b4638ec553d3f5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_22b4638ec553d3f5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_22b4638ec553d3f5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_22b4638ec553d3f5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_22b4638ec553d3f5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_22b4638ec553d3f5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_22b4638ec553d3f5)]
    fn rust_22b4638ec553d3f5(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_22b4638ec553d3f5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_22b4638ec553d3f5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_22B4638EC553D3F5,
        GROUP_NAME,
        "count_rust_at_3_22b4638ec553d3f5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_22b4638ec553d3f5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_22b4638ec553d3f5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_22b4638ec553d3f5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_22b4638ec553d3f5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_22b4638ec553d3f5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_22b4638ec553d3f5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_22b4638ec553d3f5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_22b4638ec553d3f5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_22b4638ec553d3f5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_22b4638ec553d3f5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_22b4638ec553d3f5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_22b4638ec553d3f5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_22b4638ec553d3f5)]
    fn reference_22b4638ec553d3f5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_22b4638ec553d3f5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_41cfa8504d0b653a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_41CFA8504D0B653A,
        GROUP_NAME,
        "count_rust_syncthing_s_v_s_41cfa8504d0b653a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_41cfa8504d0b653a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_41cfa8504d0b653a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_41cfa8504d0b653a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_41cfa8504d0b653a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_41cfa8504d0b653a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_41cfa8504d0b653a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_41cfa8504d0b653a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_41cfa8504d0b653a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_41cfa8504d0b653a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_41cfa8504d0b653a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_41cfa8504d0b653a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_41cfa8504d0b653a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_41cfa8504d0b653a)]
    fn rust_41cfa8504d0b653a(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_41cfa8504d0b653a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_41cfa8504d0b653a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_41CFA8504D0B653A,
        GROUP_NAME,
        "count_rust_syncthing_s_v_s_41cfa8504d0b653a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_41cfa8504d0b653a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_41cfa8504d0b653a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_41cfa8504d0b653a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_41cfa8504d0b653a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_41cfa8504d0b653a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_41cfa8504d0b653a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_41cfa8504d0b653a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_41cfa8504d0b653a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_41cfa8504d0b653a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_41cfa8504d0b653a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_41cfa8504d0b653a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_41cfa8504d0b653a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_41cfa8504d0b653a)]
    fn reference_41cfa8504d0b653a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_41cfa8504d0b653a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0ee084d80f14e9a4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0EE084D80F14E9A4,
        GROUP_NAME,
        "count_rust_sp_d_p_d_0ee084d80f14e9a4"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0ee084d80f14e9a4)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0ee084d80f14e9a4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0ee084d80f14e9a4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0ee084d80f14e9a4)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0ee084d80f14e9a4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0ee084d80f14e9a4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0ee084d80f14e9a4)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0ee084d80f14e9a4)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0ee084d80f14e9a4)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0ee084d80f14e9a4)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0ee084d80f14e9a4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0ee084d80f14e9a4)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0ee084d80f14e9a4)]
    fn rust_0ee084d80f14e9a4(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0ee084d80f14e9a4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0ee084d80f14e9a4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0EE084D80F14E9A4,
        GROUP_NAME,
        "count_rust_sp_d_p_d_0ee084d80f14e9a4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0ee084d80f14e9a4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0ee084d80f14e9a4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0ee084d80f14e9a4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0ee084d80f14e9a4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0ee084d80f14e9a4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0ee084d80f14e9a4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0ee084d80f14e9a4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0ee084d80f14e9a4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0ee084d80f14e9a4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0ee084d80f14e9a4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0ee084d80f14e9a4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0ee084d80f14e9a4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0ee084d80f14e9a4)]
    fn reference_0ee084d80f14e9a4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0ee084d80f14e9a4"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_bb149def2d7a288c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_BB149DEF2D7A288C,
        GROUP_NAME,
        "count_rust_sp_d_p_d_bb149def2d7a288c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_bb149def2d7a288c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_bb149def2d7a288c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_bb149def2d7a288c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_bb149def2d7a288c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_bb149def2d7a288c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_bb149def2d7a288c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_bb149def2d7a288c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_bb149def2d7a288c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_bb149def2d7a288c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_bb149def2d7a288c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_bb149def2d7a288c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_bb149def2d7a288c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_bb149def2d7a288c)]
    fn rust_bb149def2d7a288c(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_bb149def2d7a288c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_bb149def2d7a288c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BB149DEF2D7A288C,
        GROUP_NAME,
        "count_rust_sp_d_p_d_bb149def2d7a288c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_bb149def2d7a288c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_bb149def2d7a288c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_bb149def2d7a288c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_bb149def2d7a288c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_bb149def2d7a288c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_bb149def2d7a288c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_bb149def2d7a288c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_bb149def2d7a288c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_bb149def2d7a288c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_bb149def2d7a288c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_bb149def2d7a288c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_bb149def2d7a288c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_bb149def2d7a288c)]
    fn reference_bb149def2d7a288c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_bb149def2d7a288c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ff3a09f0a75aaad0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_FF3A09F0A75AAAD0,
        GROUP_NAME,
        "count_rust_0_1_sp_d_ff3a09f0a75aaad0"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ff3a09f0a75aaad0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ff3a09f0a75aaad0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ff3a09f0a75aaad0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ff3a09f0a75aaad0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ff3a09f0a75aaad0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ff3a09f0a75aaad0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ff3a09f0a75aaad0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ff3a09f0a75aaad0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ff3a09f0a75aaad0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ff3a09f0a75aaad0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ff3a09f0a75aaad0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ff3a09f0a75aaad0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ff3a09f0a75aaad0)]
    fn rust_ff3a09f0a75aaad0(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ff3a09f0a75aaad0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ff3a09f0a75aaad0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FF3A09F0A75AAAD0,
        GROUP_NAME,
        "count_rust_0_1_sp_d_ff3a09f0a75aaad0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ff3a09f0a75aaad0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ff3a09f0a75aaad0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ff3a09f0a75aaad0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ff3a09f0a75aaad0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ff3a09f0a75aaad0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ff3a09f0a75aaad0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ff3a09f0a75aaad0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ff3a09f0a75aaad0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ff3a09f0a75aaad0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ff3a09f0a75aaad0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ff3a09f0a75aaad0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ff3a09f0a75aaad0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ff3a09f0a75aaad0)]
    fn reference_ff3a09f0a75aaad0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ff3a09f0a75aaad0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4308340ac8ce2a5b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4308340AC8CE2A5B,
        GROUP_NAME,
        "count_rust_sp_d_p_d_4308340ac8ce2a5b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4308340ac8ce2a5b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4308340ac8ce2a5b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4308340ac8ce2a5b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4308340ac8ce2a5b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4308340ac8ce2a5b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4308340ac8ce2a5b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4308340ac8ce2a5b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4308340ac8ce2a5b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4308340ac8ce2a5b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4308340ac8ce2a5b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4308340ac8ce2a5b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4308340ac8ce2a5b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4308340ac8ce2a5b)]
    fn rust_4308340ac8ce2a5b(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4308340ac8ce2a5b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4308340ac8ce2a5b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4308340AC8CE2A5B,
        GROUP_NAME,
        "count_rust_sp_d_p_d_4308340ac8ce2a5b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4308340ac8ce2a5b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4308340ac8ce2a5b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4308340ac8ce2a5b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4308340ac8ce2a5b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4308340ac8ce2a5b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4308340ac8ce2a5b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4308340ac8ce2a5b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4308340ac8ce2a5b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4308340ac8ce2a5b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4308340ac8ce2a5b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4308340ac8ce2a5b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4308340ac8ce2a5b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4308340ac8ce2a5b)]
    fn reference_4308340ac8ce2a5b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4308340ac8ce2a5b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1d45a3fa76a98a0c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1D45A3FA76A98A0C,
        GROUP_NAME,
        "count_rust_https_s_w_w_1d45a3fa76a98a0c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1d45a3fa76a98a0c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1d45a3fa76a98a0c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1d45a3fa76a98a0c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1d45a3fa76a98a0c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1d45a3fa76a98a0c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1d45a3fa76a98a0c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1d45a3fa76a98a0c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1d45a3fa76a98a0c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1d45a3fa76a98a0c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1d45a3fa76a98a0c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1d45a3fa76a98a0c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1d45a3fa76a98a0c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1d45a3fa76a98a0c)]
    fn rust_1d45a3fa76a98a0c(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1d45a3fa76a98a0c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1d45a3fa76a98a0c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1D45A3FA76A98A0C,
        GROUP_NAME,
        "count_rust_https_s_w_w_1d45a3fa76a98a0c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1d45a3fa76a98a0c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1d45a3fa76a98a0c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1d45a3fa76a98a0c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1d45a3fa76a98a0c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1d45a3fa76a98a0c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1d45a3fa76a98a0c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1d45a3fa76a98a0c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1d45a3fa76a98a0c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1d45a3fa76a98a0c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1d45a3fa76a98a0c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1d45a3fa76a98a0c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1d45a3fa76a98a0c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1d45a3fa76a98a0c)]
    fn reference_1d45a3fa76a98a0c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1d45a3fa76a98a0c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_162bc8f6ec041f70(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_162BC8F6EC041F70,
        GROUP_NAME,
        "count_rust_https_s_w_w_162bc8f6ec041f70"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_162bc8f6ec041f70)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_162bc8f6ec041f70)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_162bc8f6ec041f70)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_162bc8f6ec041f70)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_162bc8f6ec041f70)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_162bc8f6ec041f70)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_162bc8f6ec041f70)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_162bc8f6ec041f70)]
    #[bench::space_run(args = (8usize), setup = setup_rust_162bc8f6ec041f70)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_162bc8f6ec041f70)]
    #[bench::alternating(args = (10usize), setup = setup_rust_162bc8f6ec041f70)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_162bc8f6ec041f70)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_162bc8f6ec041f70)]
    fn rust_162bc8f6ec041f70(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_162bc8f6ec041f70"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_162bc8f6ec041f70(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_162BC8F6EC041F70,
        GROUP_NAME,
        "count_rust_https_s_w_w_162bc8f6ec041f70"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_162bc8f6ec041f70)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_162bc8f6ec041f70)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_162bc8f6ec041f70)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_162bc8f6ec041f70)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_162bc8f6ec041f70)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_162bc8f6ec041f70)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_162bc8f6ec041f70)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_162bc8f6ec041f70)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_162bc8f6ec041f70)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_162bc8f6ec041f70)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_162bc8f6ec041f70)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_162bc8f6ec041f70)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_162bc8f6ec041f70)]
    fn reference_162bc8f6ec041f70(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_162bc8f6ec041f70"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3eaebd350d80d2a0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3EAEBD350D80D2A0,
        GROUP_NAME,
        "count_rust_s_sing_box_easy_3eaebd350d80d2a0"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3eaebd350d80d2a0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3eaebd350d80d2a0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3eaebd350d80d2a0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3eaebd350d80d2a0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3eaebd350d80d2a0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3eaebd350d80d2a0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3eaebd350d80d2a0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3eaebd350d80d2a0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3eaebd350d80d2a0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3eaebd350d80d2a0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3eaebd350d80d2a0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3eaebd350d80d2a0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3eaebd350d80d2a0)]
    fn rust_3eaebd350d80d2a0(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3eaebd350d80d2a0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3eaebd350d80d2a0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3EAEBD350D80D2A0,
        GROUP_NAME,
        "count_rust_s_sing_box_easy_3eaebd350d80d2a0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3eaebd350d80d2a0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3eaebd350d80d2a0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3eaebd350d80d2a0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3eaebd350d80d2a0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3eaebd350d80d2a0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3eaebd350d80d2a0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3eaebd350d80d2a0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3eaebd350d80d2a0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3eaebd350d80d2a0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3eaebd350d80d2a0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3eaebd350d80d2a0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3eaebd350d80d2a0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3eaebd350d80d2a0)]
    fn reference_3eaebd350d80d2a0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3eaebd350d80d2a0"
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
                criterion::BenchmarkId::new(RUST_D84821126587E559.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d84821126587e559(regime);
                    bencher.iter(|| rust_d84821126587e559(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D84821126587E559.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d84821126587e559(regime);
                    bencher.iter(|| reference_d84821126587e559(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E50EACA76B9C9B0C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e50eaca76b9c9b0c(regime);
                    bencher.iter(|| rust_e50eaca76b9c9b0c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E50EACA76B9C9B0C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e50eaca76b9c9b0c(regime);
                    bencher.iter(|| reference_e50eaca76b9c9b0c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D06958EA8C3E885E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d06958ea8c3e885e(regime);
                    bencher.iter(|| rust_d06958ea8c3e885e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D06958EA8C3E885E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d06958ea8c3e885e(regime);
                    bencher.iter(|| reference_d06958ea8c3e885e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_90C2EAEA9E689EB0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_90c2eaea9e689eb0(regime);
                    bencher.iter(|| rust_90c2eaea9e689eb0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_90C2EAEA9E689EB0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_90c2eaea9e689eb0(regime);
                    bencher.iter(|| reference_90c2eaea9e689eb0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2A011CDC384F57B6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2a011cdc384f57b6(regime);
                    bencher.iter(|| rust_2a011cdc384f57b6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2A011CDC384F57B6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2a011cdc384f57b6(regime);
                    bencher.iter(|| reference_2a011cdc384f57b6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9422BE409576AF5F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9422be409576af5f(regime);
                    bencher.iter(|| rust_9422be409576af5f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9422BE409576AF5F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9422be409576af5f(regime);
                    bencher.iter(|| reference_9422be409576af5f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B69E47C688FE916A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b69e47c688fe916a(regime);
                    bencher.iter(|| rust_b69e47c688fe916a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B69E47C688FE916A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b69e47c688fe916a(regime);
                    bencher.iter(|| reference_b69e47c688fe916a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_78F220D623ABFEED.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_78f220d623abfeed(regime);
                    bencher.iter(|| rust_78f220d623abfeed(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_78F220D623ABFEED.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_78f220d623abfeed(regime);
                    bencher.iter(|| reference_78f220d623abfeed(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A6E52E95DC60BFE9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a6e52e95dc60bfe9(regime);
                    bencher.iter(|| rust_a6e52e95dc60bfe9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A6E52E95DC60BFE9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a6e52e95dc60bfe9(regime);
                    bencher.iter(|| reference_a6e52e95dc60bfe9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_90A2A7B7C9B1D1AD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_90a2a7b7c9b1d1ad(regime);
                    bencher.iter(|| rust_90a2a7b7c9b1d1ad(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_90A2A7B7C9B1D1AD.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_90a2a7b7c9b1d1ad(regime);
                    bencher.iter(|| reference_90a2a7b7c9b1d1ad(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2849D2BEC005154C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2849d2bec005154c(regime);
                    bencher.iter(|| rust_2849d2bec005154c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2849D2BEC005154C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2849d2bec005154c(regime);
                    bencher.iter(|| reference_2849d2bec005154c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7C0300C7A5B641B7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7c0300c7a5b641b7(regime);
                    bencher.iter(|| rust_7c0300c7a5b641b7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7C0300C7A5B641B7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7c0300c7a5b641b7(regime);
                    bencher.iter(|| reference_7c0300c7a5b641b7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3F918DEDE4BDE84C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3f918dede4bde84c(regime);
                    bencher.iter(|| rust_3f918dede4bde84c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3F918DEDE4BDE84C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3f918dede4bde84c(regime);
                    bencher.iter(|| reference_3f918dede4bde84c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8D3A1002277E2E41.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8d3a1002277e2e41(regime);
                    bencher.iter(|| rust_8d3a1002277e2e41(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8D3A1002277E2E41.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8d3a1002277e2e41(regime);
                    bencher.iter(|| reference_8d3a1002277e2e41(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_90D6CB36E9367C7A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_90d6cb36e9367c7a(regime);
                    bencher.iter(|| rust_90d6cb36e9367c7a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_90D6CB36E9367C7A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_90d6cb36e9367c7a(regime);
                    bencher.iter(|| reference_90d6cb36e9367c7a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D79430C1E74C13BF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d79430c1e74c13bf(regime);
                    bencher.iter(|| rust_d79430c1e74c13bf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D79430C1E74C13BF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d79430c1e74c13bf(regime);
                    bencher.iter(|| reference_d79430c1e74c13bf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D0240D3D8B92B4F1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d0240d3d8b92b4f1(regime);
                    bencher.iter(|| rust_d0240d3d8b92b4f1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D0240D3D8B92B4F1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d0240d3d8b92b4f1(regime);
                    bencher.iter(|| reference_d0240d3d8b92b4f1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3F1BA9D27BD86A79.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3f1ba9d27bd86a79(regime);
                    bencher.iter(|| rust_3f1ba9d27bd86a79(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3F1BA9D27BD86A79.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3f1ba9d27bd86a79(regime);
                    bencher.iter(|| reference_3f1ba9d27bd86a79(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_44EBF3BDDABB0210.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_44ebf3bddabb0210(regime);
                    bencher.iter(|| rust_44ebf3bddabb0210(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_44EBF3BDDABB0210.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_44ebf3bddabb0210(regime);
                    bencher.iter(|| reference_44ebf3bddabb0210(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_48EECC13D06DD727.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_48eecc13d06dd727(regime);
                    bencher.iter(|| rust_48eecc13d06dd727(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_48EECC13D06DD727.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_48eecc13d06dd727(regime);
                    bencher.iter(|| reference_48eecc13d06dd727(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_30FE3B3FEF218713.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_30fe3b3fef218713(regime);
                    bencher.iter(|| rust_30fe3b3fef218713(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_30FE3B3FEF218713.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_30fe3b3fef218713(regime);
                    bencher.iter(|| reference_30fe3b3fef218713(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CC4D68DBB2DD8DFB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_cc4d68dbb2dd8dfb(regime);
                    bencher.iter(|| rust_cc4d68dbb2dd8dfb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CC4D68DBB2DD8DFB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_cc4d68dbb2dd8dfb(regime);
                    bencher.iter(|| reference_cc4d68dbb2dd8dfb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1EF3F8CB7F22C581.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1ef3f8cb7f22c581(regime);
                    bencher.iter(|| rust_1ef3f8cb7f22c581(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1EF3F8CB7F22C581.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1ef3f8cb7f22c581(regime);
                    bencher.iter(|| reference_1ef3f8cb7f22c581(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_22B4638EC553D3F5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_22b4638ec553d3f5(regime);
                    bencher.iter(|| native_22b4638ec553d3f5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_22B4638EC553D3F5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_22b4638ec553d3f5(regime);
                    bencher.iter(|| rust_22b4638ec553d3f5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_22B4638EC553D3F5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_22b4638ec553d3f5(regime);
                    bencher.iter(|| reference_22b4638ec553d3f5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_41CFA8504D0B653A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_41cfa8504d0b653a(regime);
                    bencher.iter(|| rust_41cfa8504d0b653a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_41CFA8504D0B653A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_41cfa8504d0b653a(regime);
                    bencher.iter(|| reference_41cfa8504d0b653a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0EE084D80F14E9A4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0ee084d80f14e9a4(regime);
                    bencher.iter(|| rust_0ee084d80f14e9a4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0EE084D80F14E9A4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0ee084d80f14e9a4(regime);
                    bencher.iter(|| reference_0ee084d80f14e9a4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BB149DEF2D7A288C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_bb149def2d7a288c(regime);
                    bencher.iter(|| rust_bb149def2d7a288c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BB149DEF2D7A288C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_bb149def2d7a288c(regime);
                    bencher.iter(|| reference_bb149def2d7a288c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FF3A09F0A75AAAD0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ff3a09f0a75aaad0(regime);
                    bencher.iter(|| rust_ff3a09f0a75aaad0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FF3A09F0A75AAAD0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ff3a09f0a75aaad0(regime);
                    bencher.iter(|| reference_ff3a09f0a75aaad0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4308340AC8CE2A5B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4308340ac8ce2a5b(regime);
                    bencher.iter(|| rust_4308340ac8ce2a5b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4308340AC8CE2A5B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4308340ac8ce2a5b(regime);
                    bencher.iter(|| reference_4308340ac8ce2a5b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1D45A3FA76A98A0C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1d45a3fa76a98a0c(regime);
                    bencher.iter(|| rust_1d45a3fa76a98a0c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1D45A3FA76A98A0C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1d45a3fa76a98a0c(regime);
                    bencher.iter(|| reference_1d45a3fa76a98a0c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_162BC8F6EC041F70.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_162bc8f6ec041f70(regime);
                    bencher.iter(|| rust_162bc8f6ec041f70(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_162BC8F6EC041F70.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_162bc8f6ec041f70(regime);
                    bencher.iter(|| reference_162bc8f6ec041f70(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3EAEBD350D80D2A0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3eaebd350d80d2a0(regime);
                    bencher.iter(|| rust_3eaebd350d80d2a0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3EAEBD350D80D2A0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3eaebd350d80d2a0(regime);
                    bencher.iter(|| reference_3eaebd350d80d2a0(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [RUST_D84821126587E559 , REFERENCE_D84821126587E559 , RUST_E50EACA76B9C9B0C , REFERENCE_E50EACA76B9C9B0C , RUST_D06958EA8C3E885E , REFERENCE_D06958EA8C3E885E , RUST_90C2EAEA9E689EB0 , REFERENCE_90C2EAEA9E689EB0 , RUST_2A011CDC384F57B6 , REFERENCE_2A011CDC384F57B6 , RUST_9422BE409576AF5F , REFERENCE_9422BE409576AF5F , RUST_B69E47C688FE916A , REFERENCE_B69E47C688FE916A , RUST_78F220D623ABFEED , REFERENCE_78F220D623ABFEED , RUST_A6E52E95DC60BFE9 , REFERENCE_A6E52E95DC60BFE9 , RUST_90A2A7B7C9B1D1AD , REFERENCE_90A2A7B7C9B1D1AD , RUST_2849D2BEC005154C , REFERENCE_2849D2BEC005154C , RUST_7C0300C7A5B641B7 , REFERENCE_7C0300C7A5B641B7 , RUST_3F918DEDE4BDE84C , REFERENCE_3F918DEDE4BDE84C , RUST_8D3A1002277E2E41 , REFERENCE_8D3A1002277E2E41 , RUST_90D6CB36E9367C7A , REFERENCE_90D6CB36E9367C7A , RUST_D79430C1E74C13BF , REFERENCE_D79430C1E74C13BF , RUST_D0240D3D8B92B4F1 , REFERENCE_D0240D3D8B92B4F1 , RUST_3F1BA9D27BD86A79 , REFERENCE_3F1BA9D27BD86A79 , RUST_44EBF3BDDABB0210 , REFERENCE_44EBF3BDDABB0210 , RUST_48EECC13D06DD727 , REFERENCE_48EECC13D06DD727 , RUST_30FE3B3FEF218713 , REFERENCE_30FE3B3FEF218713 , RUST_CC4D68DBB2DD8DFB , REFERENCE_CC4D68DBB2DD8DFB , RUST_1EF3F8CB7F22C581 , REFERENCE_1EF3F8CB7F22C581 , NATIVE_22B4638EC553D3F5 , RUST_22B4638EC553D3F5 , REFERENCE_22B4638EC553D3F5 , RUST_41CFA8504D0B653A , REFERENCE_41CFA8504D0B653A , RUST_0EE084D80F14E9A4 , REFERENCE_0EE084D80F14E9A4 , RUST_BB149DEF2D7A288C , REFERENCE_BB149DEF2D7A288C , RUST_FF3A09F0A75AAAD0 , REFERENCE_FF3A09F0A75AAAD0 , RUST_4308340AC8CE2A5B , REFERENCE_4308340AC8CE2A5B , RUST_1D45A3FA76A98A0C , REFERENCE_1D45A3FA76A98A0C , RUST_162BC8F6EC041F70 , REFERENCE_162BC8F6EC041F70 , RUST_3EAEBD350D80D2A0 , REFERENCE_3EAEBD350D80D2A0] , } , } ,);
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
