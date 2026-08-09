//! Count workloads for related pcre expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_pcre_alternation_unicode_019";
regexity::regex!(
    Native0,
    "; {0,2}Garmin-Asus ([^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
    dialect = Pcre
);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(
    Rust0,
    "; {0,2}Garmin-Asus ([^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
    dialect = Rust
);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(
    Native1,
    "; {0,2}CUBOT ([^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
    dialect = Pcre
);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(
    Rust1,
    "; {0,2}CUBOT ([^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
    dialect = Rust
);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(
    Native2,
    "; {0,2}WellcoM-([^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
    dialect = Pcre
);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(
    Rust2,
    "; {0,2}WellcoM-([^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
    dialect = Rust
);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(
    Native3,
    "; {0,2}HP ([^/]{1,50})(?: Build|\\) AppleWebKit)",
    dialect = Pcre
);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(
    Rust3,
    "; {0,2}HP ([^/]{1,50})(?: Build|\\) AppleWebKit)",
    dialect = Rust
);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(
    Native4,
    "; {0,2}itel ([^;/]*)(?: Build|\\) AppleWebKit)",
    dialect = Pcre
);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(
    Rust4,
    "; {0,2}itel ([^;/]*)(?: Build|\\) AppleWebKit)",
    dialect = Rust
);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(
    Native5,
    "; {0,2}Android for (Telechips|Techvision) ([^ ]+) ",
    dialect = Pcre
);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(
    Rust5,
    "; {0,2}Android for (Telechips|Techvision) ([^ ]+) ",
    dialect = Rust
);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(
    Native6,
    "; {0,2}XOLO[ _]([^;/]{0,30}tab.{0,30})(?: Build|\\) AppleWebKit)",
    dialect = Pcre
);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(
    Rust6,
    "; {0,2}XOLO[ _]([^;/]{0,30}tab.{0,30})(?: Build|\\) AppleWebKit)",
    dialect = Rust
);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(
    Native7,
    "; {0,2}OMEGA[ _\\-](MID[^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
    dialect = Pcre
);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(
    Rust7,
    "; {0,2}OMEGA[ _\\-](MID[^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
    dialect = Rust
);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(
    Native8,
    "; {0,2}Explay[_ ](.{1,200}?)(?:[\\)]| Build)",
    dialect = Pcre
);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(
    Rust8,
    "; {0,2}Explay[_ ](.{1,200}?)(?:[\\)]| Build)",
    dialect = Rust
);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(
    Native9,
    "; {0,2}Airpad[ \\-]([^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
    dialect = Pcre
);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(
    Rust9,
    "; {0,2}Airpad[ \\-]([^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
    dialect = Rust
);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(
    Native10,
    "; {0,2}POV[ _\\-]([^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
    dialect = Pcre
);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(
    Rust10,
    "; {0,2}POV[ _\\-]([^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
    dialect = Rust
);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(
    Native11,
    "; {0,2}Dell[ _]([^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
    dialect = Pcre
);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(
    Rust11,
    "; {0,2}Dell[ _]([^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
    dialect = Rust
);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(
    Native12,
    "; {0,2}IVIO[_\\-]([^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
    dialect = Pcre
);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(
    Rust12,
    "; {0,2}IVIO[_\\-]([^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
    dialect = Rust
);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(
    Native13,
    "; {0,2}Multilaser[ _]([^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
    dialect = Pcre
);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(
    Rust13,
    "; {0,2}Multilaser[ _]([^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
    dialect = Rust
);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(
    Native14,
    "; {0,2}XOLO[ _]([^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
    dialect = Pcre
);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(
    Rust14,
    "; {0,2}XOLO[ _]([^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
    dialect = Rust
);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(
    Native15,
    "; {0,2}Haier[ _\\-]([^/]{1,50})(?: Build|\\) AppleWebKit)",
    dialect = Pcre
);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(
    Rust15,
    "; {0,2}Haier[ _\\-]([^/]{1,50})(?: Build|\\) AppleWebKit)",
    dialect = Rust
);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(
    Native16,
    "https?://[^/]+\\.bandcamp\\.com/(?<type>album|track)/(?<slug>[^/?#]+)",
    dialect = Pcre
);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(
    Rust16,
    "https?://[^/]+\\.bandcamp\\.com/(?<type>album|track)/(?<slug>[^/?#]+)",
    dialect = Rust
);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(
    Native17,
    "https?://github\\.com/.+/.+/(?:commit|pull)/[a-fA-F0-9]*.(?:patch|diff)",
    dialect = Pcre
);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(
    Rust17,
    "https?://github\\.com/.+/.+/(?:commit|pull)/[a-fA-F0-9]*.(?:patch|diff)",
    dialect = Rust
);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(
    Native18,
    "; {0,2}AIRIS[ _\\-]?([^/;\\)]+) {0,2}(?:;|\\)|Build)",
    dialect = Pcre
);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(
    Rust18,
    "; {0,2}AIRIS[ _\\-]?([^/;\\)]+) {0,2}(?:;|\\)|Build)",
    dialect = Rust
);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(
    Native19,
    "; {0,2}ASUS[ _]{0,10}([^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
    dialect = Pcre
);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(
    Rust19,
    "; {0,2}ASUS[ _]{0,10}([^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
    dialect = Rust
);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(
    Native20,
    "; {0,2}Karbonn[ _]?([^;/]{1,100}) {0,2}(?:Build|;)",
    dialect = Pcre
);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(
    Rust20,
    "; {0,2}Karbonn[ _]?([^;/]{1,100}) {0,2}(?:Build|;)",
    dialect = Rust
);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(
    Native21,
    "; {0,2}OPPO ?([^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
    dialect = Pcre
);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(
    Rust21,
    "; {0,2}OPPO ?([^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
    dialect = Rust
);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(
    Native22,
    "; {0,2}i-?mobile[ _]([^/]{1,50})(?: Build|\\) AppleWebKit)",
    dialect = Pcre
);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(
    Rust22,
    "; {0,2}i-?mobile[ _]([^/]{1,50})(?: Build|\\) AppleWebKit)",
    dialect = Rust
);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(
    Native23,
    "V\\x00S\\x00_\\x00V\\x00E\\x00R\\x00S\\x00I\\x00O\\x00N\\x00_\\x00I\\x00N\\x00F\\x00O\\x00\\x00\\x00{0,4}\\xbd\\x04\\xef\\xfe[\\x00-\\xff]{4}([\\x00-\\xff]{2}[\\x00-\\x11]\\x00[\\x00-\\xff]{4}|\\x00\\x00\\x12\\x00\\x00\\x00\\x00\\x00)",
    dialect = Pcre
);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(
    Rust23,
    "V\\x00S\\x00_\\x00V\\x00E\\x00R\\x00S\\x00I\\x00O\\x00N\\x00_\\x00I\\x00N\\x00F\\x00O\\x00\\x00\\x00{0,4}\\xbd\\x04\\xef\\xfe[\\x00-\\xff]{4}([\\x00-\\xff]{2}[\\x00-\\x11]\\x00[\\x00-\\xff]{4}|\\x00\\x00\\x12\\x00\\x00\\x00\\x00\\x00)",
    dialect = Rust
);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(
    Native24,
    "; {0,2}(?:(Aspire A1)|(?:LEMON|Lemon)[ _]([^;/]{1,100}))_?(?: Build|\\) AppleWebKit)",
    dialect = Pcre
);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(
    Rust24,
    "; {0,2}(?:(Aspire A1)|(?:LEMON|Lemon)[ _]([^;/]{1,100}))_?(?: Build|\\) AppleWebKit)",
    dialect = Rust
);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(
    Native25,
    "; {0,2}(?:[Cc]elkon[ _\\*]|CELKON[ _\\*])([^;/\\)]+) ?(?:Build|;|\\))",
    dialect = Pcre
);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(
    Rust25,
    "; {0,2}(?:[Cc]elkon[ _\\*]|CELKON[ _\\*])([^;/\\)]+) ?(?:Build|;|\\))",
    dialect = Rust
);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(
    Native26,
    "; {0,2}(?:AMAZE[ _](S\\d+)|(S\\d+)[ _]AMAZE)(?: Build|\\) AppleWebKit)",
    dialect = Pcre
);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(
    Rust26,
    "; {0,2}(?:AMAZE[ _](S\\d+)|(S\\d+)[ _]AMAZE)(?: Build|\\) AppleWebKit)",
    dialect = Rust
);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(
    Native27,
    "; {0,2}(?:Axioo[ _\\-]([^;/]{1,100}?)|(picopad)[ _\\-]([^;/]{1,100}?))(?: Build|\\) AppleWebKit)",
    dialect = Pcre
);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(
    Rust27,
    "; {0,2}(?:Axioo[ _\\-]([^;/]{1,100}?)|(picopad)[ _\\-]([^;/]{1,100}?))(?: Build|\\) AppleWebKit)",
    dialect = Rust
);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(
    Native28,
    "; {0,2}(?:Walton[ _\\-]|)(Primo[ _\\-][^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
    dialect = Pcre
);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(
    Rust28,
    "; {0,2}(?:Walton[ _\\-]|)(Primo[ _\\-][^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
    dialect = Rust
);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(
    Native29,
    "; {0,2}(?:Polaroid[ _]|)((?:MIDC\\d{3,}|PMID\\d{2,}|PTAB\\d{3,})[^;/]{0,30}?)(\\/[^;/]{0,30}|)(?: Build|\\) AppleWebKit)",
    dialect = Pcre
);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(
    Rust29,
    "; {0,2}(?:Polaroid[ _]|)((?:MIDC\\d{3,}|PMID\\d{2,}|PTAB\\d{3,})[^;/]{0,30}?)(\\/[^;/]{0,30}|)(?: Build|\\) AppleWebKit)",
    dialect = Rust
);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(
    Native30,
    "; {0,2}(?:iBall[ _\\-]|)(Andi)[ _]?(\\d[^;/]*)(?: Build|\\) AppleWebKit)",
    dialect = Pcre
);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(
    Rust30,
    "; {0,2}(?:iBall[ _\\-]|)(Andi)[ _]?(\\d[^;/]*)(?: Build|\\) AppleWebKit)",
    dialect = Rust
);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(
    Native31,
    "; {0,2}(?:MSI[ _]|)(Primo\\d+|Enjoy[ _\\-][^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
    dialect = Pcre
);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(
    Rust31,
    "; {0,2}(?:MSI[ _]|)(Primo\\d+|Enjoy[ _\\-][^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
    dialect = Rust
);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 4163usize,
        id: "ddf0eb8d89b9dc2c",
        pattern: "; {0,2}Garmin-Asus ([^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
        engine: "UAParser regex (PCRE-compatible)",
        url: "https://github.com/ua-parser/uap-core/blob/73e7340c3ed8055051607b296bf46ead7aa5f19e/regexes.yaml",
        dialect: "pcre",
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
        index: 4159usize,
        id: "e10c062cb5132088",
        pattern: "; {0,2}CUBOT ([^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
        engine: "UAParser regex (PCRE-compatible)",
        url: "https://github.com/ua-parser/uap-core/blob/73e7340c3ed8055051607b296bf46ead7aa5f19e/regexes.yaml",
        dialect: "pcre",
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
        index: 4180usize,
        id: "fae879c6662d481b",
        pattern: "; {0,2}WellcoM-([^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
        engine: "UAParser regex (PCRE-compatible)",
        url: "https://github.com/ua-parser/uap-core/blob/73e7340c3ed8055051607b296bf46ead7aa5f19e/regexes.yaml",
        dialect: "pcre",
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
        index: 4164usize,
        id: "e529aff29ec2cc37",
        pattern: "; {0,2}HP ([^/]{1,50})(?: Build|\\) AppleWebKit)",
        engine: "UAParser regex (PCRE-compatible)",
        url: "https://github.com/ua-parser/uap-core/blob/73e7340c3ed8055051607b296bf46ead7aa5f19e/regexes.yaml",
        dialect: "pcre",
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
        index: 4186usize,
        id: "66203bd9973b4502",
        pattern: "; {0,2}itel ([^;/]*)(?: Build|\\) AppleWebKit)",
        engine: "UAParser regex (PCRE-compatible)",
        url: "https://github.com/ua-parser/uap-core/blob/73e7340c3ed8055051607b296bf46ead7aa5f19e/regexes.yaml",
        dialect: "pcre",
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
        index: 4153usize,
        id: "7613bef8557f3518",
        pattern: "; {0,2}Android for (Telechips|Techvision) ([^ ]+) ",
        engine: "UAParser regex (PCRE-compatible)",
        url: "https://github.com/ua-parser/uap-core/blob/73e7340c3ed8055051607b296bf46ead7aa5f19e/regexes.yaml",
        dialect: "pcre",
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
        index: 4181usize,
        id: "383734ec11920800",
        pattern: "; {0,2}XOLO[ _]([^;/]{0,30}tab.{0,30})(?: Build|\\) AppleWebKit)",
        engine: "UAParser regex (PCRE-compatible)",
        url: "https://github.com/ua-parser/uap-core/blob/73e7340c3ed8055051607b296bf46ead7aa5f19e/regexes.yaml",
        dialect: "pcre",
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
        index: 4176usize,
        id: "18f836013aad8f92",
        pattern: "; {0,2}OMEGA[ _\\-](MID[^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
        engine: "UAParser regex (PCRE-compatible)",
        url: "https://github.com/ua-parser/uap-core/blob/73e7340c3ed8055051607b296bf46ead7aa5f19e/regexes.yaml",
        dialect: "pcre",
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
        index: 4161usize,
        id: "5d4aeebd8cad466e",
        pattern: "; {0,2}Explay[_ ](.{1,200}?)(?:[\\)]| Build)",
        engine: "UAParser regex (PCRE-compatible)",
        url: "https://github.com/ua-parser/uap-core/blob/73e7340c3ed8055051607b296bf46ead7aa5f19e/regexes.yaml",
        dialect: "pcre",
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
        index: 4152usize,
        id: "5e917dbf513d2323",
        pattern: "; {0,2}Airpad[ \\-]([^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
        engine: "UAParser regex (PCRE-compatible)",
        url: "https://github.com/ua-parser/uap-core/blob/73e7340c3ed8055051607b296bf46ead7aa5f19e/regexes.yaml",
        dialect: "pcre",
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
        index: 4178usize,
        id: "b670c31ff5ea44c8",
        pattern: "; {0,2}POV[ _\\-]([^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
        engine: "UAParser regex (PCRE-compatible)",
        url: "https://github.com/ua-parser/uap-core/blob/73e7340c3ed8055051607b296bf46ead7aa5f19e/regexes.yaml",
        dialect: "pcre",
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
        index: 4160usize,
        id: "d2f99917b14fc557",
        pattern: "; {0,2}Dell[ _]([^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
        engine: "UAParser regex (PCRE-compatible)",
        url: "https://github.com/ua-parser/uap-core/blob/73e7340c3ed8055051607b296bf46ead7aa5f19e/regexes.yaml",
        dialect: "pcre",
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
        index: 4169usize,
        id: "d4d4aa2059f3cede",
        pattern: "; {0,2}IVIO[_\\-]([^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
        engine: "UAParser regex (PCRE-compatible)",
        url: "https://github.com/ua-parser/uap-core/blob/73e7340c3ed8055051607b296bf46ead7aa5f19e/regexes.yaml",
        dialect: "pcre",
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
        index: 4175usize,
        id: "dde61c021fecbdb0",
        pattern: "; {0,2}Multilaser[ _]([^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
        engine: "UAParser regex (PCRE-compatible)",
        url: "https://github.com/ua-parser/uap-core/blob/73e7340c3ed8055051607b296bf46ead7aa5f19e/regexes.yaml",
        dialect: "pcre",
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
        index: 4182usize,
        id: "e75e5a37611d7b40",
        pattern: "; {0,2}XOLO[ _]([^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
        engine: "UAParser regex (PCRE-compatible)",
        url: "https://github.com/ua-parser/uap-core/blob/73e7340c3ed8055051607b296bf46ead7aa5f19e/regexes.yaml",
        dialect: "pcre",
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
        index: 4168usize,
        id: "696d64329d32934e",
        pattern: "; {0,2}Haier[ _\\-]([^/]{1,50})(?: Build|\\) AppleWebKit)",
        engine: "UAParser regex (PCRE-compatible)",
        url: "https://github.com/ua-parser/uap-core/blob/73e7340c3ed8055051607b296bf46ead7aa5f19e/regexes.yaml",
        dialect: "pcre",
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
        index: 13421usize,
        id: "0b79ef5726071283",
        pattern: "https?://[^/]+\\.bandcamp\\.com/(?<type>album|track)/(?<slug>[^/?#]+)",
        engine: "Ruby Onigmo",
        url: "https://github.com/forem/forem/blob/e42bbe20603b18de948f38532650e7a11694af92/app/liquid_tags/bandcamp_tag.rb",
        dialect: "pcre",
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
        index: 13434usize,
        id: "dddb5da6f02a0a04",
        pattern: "https?://github\\.com/.+/.+/(?:commit|pull)/[a-fA-F0-9]*.(?:patch|diff)",
        engine: "Ruby Onigmo",
        url: "https://github.com/Homebrew/brew/blob/129222b69eba9db6099742c4d1fd3ff49866b452/Library/Homebrew/rubocops/patches.rb",
        dialect: "pcre",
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
        index: 4149usize,
        id: "265aafed9f8b4156",
        pattern: "; {0,2}AIRIS[ _\\-]?([^/;\\)]+) {0,2}(?:;|\\)|Build)",
        engine: "UAParser regex (PCRE-compatible)",
        url: "https://github.com/ua-parser/uap-core/blob/73e7340c3ed8055051607b296bf46ead7aa5f19e/regexes.yaml",
        dialect: "pcre",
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
        index: 4150usize,
        id: "09e5fab89ea77ca7",
        pattern: "; {0,2}ASUS[ _]{0,10}([^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
        engine: "UAParser regex (PCRE-compatible)",
        url: "https://github.com/ua-parser/uap-core/blob/73e7340c3ed8055051607b296bf46ead7aa5f19e/regexes.yaml",
        dialect: "pcre",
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
        index: 4170usize,
        id: "06f4892019463ab3",
        pattern: "; {0,2}Karbonn[ _]?([^;/]{1,100}) {0,2}(?:Build|;)",
        engine: "UAParser regex (PCRE-compatible)",
        url: "https://github.com/ua-parser/uap-core/blob/73e7340c3ed8055051607b296bf46ead7aa5f19e/regexes.yaml",
        dialect: "pcre",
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
        index: 4177usize,
        id: "2537f89414a14c1c",
        pattern: "; {0,2}OPPO ?([^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
        engine: "UAParser regex (PCRE-compatible)",
        url: "https://github.com/ua-parser/uap-core/blob/73e7340c3ed8055051607b296bf46ead7aa5f19e/regexes.yaml",
        dialect: "pcre",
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
        index: 4185usize,
        id: "dbaa2116dd60a8b5",
        pattern: "; {0,2}i-?mobile[ _]([^/]{1,50})(?: Build|\\) AppleWebKit)",
        engine: "UAParser regex (PCRE-compatible)",
        url: "https://github.com/ua-parser/uap-core/blob/73e7340c3ed8055051607b296bf46ead7aa5f19e/regexes.yaml",
        dialect: "pcre",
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
        index: 5227usize,
        id: "edadbb527096ad40",
        pattern: "V\\x00S\\x00_\\x00V\\x00E\\x00R\\x00S\\x00I\\x00O\\x00N\\x00_\\x00I\\x00N\\x00F\\x00O\\x00\\x00\\x00{0,4}\\xbd\\x04\\xef\\xfe[\\x00-\\xff]{4}([\\x00-\\xff]{2}[\\x00-\\x11]\\x00[\\x00-\\xff]{4}|\\x00\\x00\\x12\\x00\\x00\\x00\\x00\\x00)",
        engine: "YARA regex",
        url: "https://github.com/Neo23x0/signature-base/blob/e737ebd96c27a52ee99485d4d3e02e9c256d1d3a/yara/susp_vulndriver_hp_hardware_diagnostics_etdsupp_may23.yar",
        dialect: "pcre",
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
        index: 3816usize,
        id: "71c1febc931fa286",
        pattern: "; {0,2}(?:(Aspire A1)|(?:LEMON|Lemon)[ _]([^;/]{1,100}))_?(?: Build|\\) AppleWebKit)",
        engine: "UAParser regex (PCRE-compatible)",
        url: "https://github.com/ua-parser/uap-core/blob/73e7340c3ed8055051607b296bf46ead7aa5f19e/regexes.yaml",
        dialect: "pcre",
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
        index: 3861usize,
        id: "08042544c2e0a29f",
        pattern: "; {0,2}(?:[Cc]elkon[ _\\*]|CELKON[ _\\*])([^;/\\)]+) ?(?:Build|;|\\))",
        engine: "UAParser regex (PCRE-compatible)",
        url: "https://github.com/ua-parser/uap-core/blob/73e7340c3ed8055051607b296bf46ead7aa5f19e/regexes.yaml",
        dialect: "pcre",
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
        index: 3818usize,
        id: "5773b5dd06b4a701",
        pattern: "; {0,2}(?:AMAZE[ _](S\\d+)|(S\\d+)[ _]AMAZE)(?: Build|\\) AppleWebKit)",
        engine: "UAParser regex (PCRE-compatible)",
        url: "https://github.com/ua-parser/uap-core/blob/73e7340c3ed8055051607b296bf46ead7aa5f19e/regexes.yaml",
        dialect: "pcre",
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
        index: 3823usize,
        id: "594b4cca96b81648",
        pattern: "; {0,2}(?:Axioo[ _\\-]([^;/]{1,100}?)|(picopad)[ _\\-]([^;/]{1,100}?))(?: Build|\\) AppleWebKit)",
        engine: "UAParser regex (PCRE-compatible)",
        url: "https://github.com/ua-parser/uap-core/blob/73e7340c3ed8055051607b296bf46ead7aa5f19e/regexes.yaml",
        dialect: "pcre",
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
        index: 3857usize,
        id: "66ae8e4c316da479",
        pattern: "; {0,2}(?:Walton[ _\\-]|)(Primo[ _\\-][^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
        engine: "UAParser regex (PCRE-compatible)",
        url: "https://github.com/ua-parser/uap-core/blob/73e7340c3ed8055051607b296bf46ead7aa5f19e/regexes.yaml",
        dialect: "pcre",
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
        index: 3850usize,
        id: "d8dff7d25cb73300",
        pattern: "; {0,2}(?:Polaroid[ _]|)((?:MIDC\\d{3,}|PMID\\d{2,}|PTAB\\d{3,})[^;/]{0,30}?)(\\/[^;/]{0,30}|)(?: Build|\\) AppleWebKit)",
        engine: "UAParser regex (PCRE-compatible)",
        url: "https://github.com/ua-parser/uap-core/blob/73e7340c3ed8055051607b296bf46ead7aa5f19e/regexes.yaml",
        dialect: "pcre",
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
        index: 3863usize,
        id: "2f3b7aa64f948fe9",
        pattern: "; {0,2}(?:iBall[ _\\-]|)(Andi)[ _]?(\\d[^;/]*)(?: Build|\\) AppleWebKit)",
        engine: "UAParser regex (PCRE-compatible)",
        url: "https://github.com/ua-parser/uap-core/blob/73e7340c3ed8055051607b296bf46ead7aa5f19e/regexes.yaml",
        dialect: "pcre",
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
        index: 3844usize,
        id: "8915a2cf967f556a",
        pattern: "; {0,2}(?:MSI[ _]|)(Primo\\d+|Enjoy[ _\\-][^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
        engine: "UAParser regex (PCRE-compatible)",
        url: "https://github.com/ua-parser/uap-core/blob/73e7340c3ed8055051607b296bf46ead7aa5f19e/regexes.yaml",
        dialect: "pcre",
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
    fn setup_native_ddf0eb8d89b9dc2c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_DDF0EB8D89B9DC2C,
        GROUP_NAME,
        "count_pcre_0_2_garmin_asus_ddf0eb8d89b9dc2c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ddf0eb8d89b9dc2c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ddf0eb8d89b9dc2c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ddf0eb8d89b9dc2c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ddf0eb8d89b9dc2c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ddf0eb8d89b9dc2c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ddf0eb8d89b9dc2c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ddf0eb8d89b9dc2c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ddf0eb8d89b9dc2c)]
    #[bench::space_run(args = (8usize), setup = setup_native_ddf0eb8d89b9dc2c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ddf0eb8d89b9dc2c)]
    #[bench::alternating(args = (10usize), setup = setup_native_ddf0eb8d89b9dc2c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ddf0eb8d89b9dc2c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ddf0eb8d89b9dc2c)]
    fn native_ddf0eb8d89b9dc2c(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ddf0eb8d89b9dc2c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ddf0eb8d89b9dc2c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_DDF0EB8D89B9DC2C,
        GROUP_NAME,
        "count_rust_0_2_garmin_asus_ddf0eb8d89b9dc2c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ddf0eb8d89b9dc2c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ddf0eb8d89b9dc2c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ddf0eb8d89b9dc2c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ddf0eb8d89b9dc2c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ddf0eb8d89b9dc2c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ddf0eb8d89b9dc2c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ddf0eb8d89b9dc2c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ddf0eb8d89b9dc2c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ddf0eb8d89b9dc2c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ddf0eb8d89b9dc2c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ddf0eb8d89b9dc2c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ddf0eb8d89b9dc2c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ddf0eb8d89b9dc2c)]
    fn rust_ddf0eb8d89b9dc2c(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ddf0eb8d89b9dc2c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ddf0eb8d89b9dc2c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DDF0EB8D89B9DC2C,
        GROUP_NAME,
        "count_rust_0_2_garmin_asus_ddf0eb8d89b9dc2c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ddf0eb8d89b9dc2c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ddf0eb8d89b9dc2c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ddf0eb8d89b9dc2c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ddf0eb8d89b9dc2c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ddf0eb8d89b9dc2c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ddf0eb8d89b9dc2c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ddf0eb8d89b9dc2c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ddf0eb8d89b9dc2c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ddf0eb8d89b9dc2c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ddf0eb8d89b9dc2c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ddf0eb8d89b9dc2c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ddf0eb8d89b9dc2c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ddf0eb8d89b9dc2c)]
    fn reference_ddf0eb8d89b9dc2c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ddf0eb8d89b9dc2c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e10c062cb5132088(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E10C062CB5132088,
        GROUP_NAME,
        "count_pcre_0_2_cubot_1_e10c062cb5132088"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e10c062cb5132088)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e10c062cb5132088)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e10c062cb5132088)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e10c062cb5132088)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e10c062cb5132088)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e10c062cb5132088)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e10c062cb5132088)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e10c062cb5132088)]
    #[bench::space_run(args = (8usize), setup = setup_native_e10c062cb5132088)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e10c062cb5132088)]
    #[bench::alternating(args = (10usize), setup = setup_native_e10c062cb5132088)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e10c062cb5132088)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e10c062cb5132088)]
    fn native_e10c062cb5132088(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e10c062cb5132088"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e10c062cb5132088(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E10C062CB5132088,
        GROUP_NAME,
        "count_rust_0_2_cubot_1_e10c062cb5132088"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e10c062cb5132088)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e10c062cb5132088)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e10c062cb5132088)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e10c062cb5132088)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e10c062cb5132088)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e10c062cb5132088)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e10c062cb5132088)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e10c062cb5132088)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e10c062cb5132088)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e10c062cb5132088)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e10c062cb5132088)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e10c062cb5132088)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e10c062cb5132088)]
    fn rust_e10c062cb5132088(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e10c062cb5132088"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e10c062cb5132088(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E10C062CB5132088,
        GROUP_NAME,
        "count_rust_0_2_cubot_1_e10c062cb5132088"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e10c062cb5132088)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e10c062cb5132088)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e10c062cb5132088)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e10c062cb5132088)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e10c062cb5132088)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e10c062cb5132088)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e10c062cb5132088)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e10c062cb5132088)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e10c062cb5132088)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e10c062cb5132088)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e10c062cb5132088)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e10c062cb5132088)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e10c062cb5132088)]
    fn reference_e10c062cb5132088(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e10c062cb5132088"
        );
        std::hint::black_box(result)
    }
    fn setup_native_fae879c6662d481b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_FAE879C6662D481B,
        GROUP_NAME,
        "count_pcre_0_2_wellcom_1_fae879c6662d481b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_fae879c6662d481b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_fae879c6662d481b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_fae879c6662d481b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_fae879c6662d481b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_fae879c6662d481b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_fae879c6662d481b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_fae879c6662d481b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_fae879c6662d481b)]
    #[bench::space_run(args = (8usize), setup = setup_native_fae879c6662d481b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_fae879c6662d481b)]
    #[bench::alternating(args = (10usize), setup = setup_native_fae879c6662d481b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_fae879c6662d481b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_fae879c6662d481b)]
    fn native_fae879c6662d481b(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_fae879c6662d481b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_fae879c6662d481b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_FAE879C6662D481B,
        GROUP_NAME,
        "count_rust_0_2_wellcom_1_fae879c6662d481b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_fae879c6662d481b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_fae879c6662d481b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_fae879c6662d481b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_fae879c6662d481b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_fae879c6662d481b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_fae879c6662d481b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_fae879c6662d481b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_fae879c6662d481b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_fae879c6662d481b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_fae879c6662d481b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_fae879c6662d481b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_fae879c6662d481b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_fae879c6662d481b)]
    fn rust_fae879c6662d481b(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_fae879c6662d481b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_fae879c6662d481b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FAE879C6662D481B,
        GROUP_NAME,
        "count_rust_0_2_wellcom_1_fae879c6662d481b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_fae879c6662d481b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_fae879c6662d481b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_fae879c6662d481b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_fae879c6662d481b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_fae879c6662d481b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_fae879c6662d481b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_fae879c6662d481b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_fae879c6662d481b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_fae879c6662d481b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_fae879c6662d481b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_fae879c6662d481b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_fae879c6662d481b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_fae879c6662d481b)]
    fn reference_fae879c6662d481b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_fae879c6662d481b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e529aff29ec2cc37(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E529AFF29EC2CC37,
        GROUP_NAME,
        "count_pcre_0_2_hp_1_e529aff29ec2cc37"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e529aff29ec2cc37)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e529aff29ec2cc37)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e529aff29ec2cc37)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e529aff29ec2cc37)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e529aff29ec2cc37)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e529aff29ec2cc37)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e529aff29ec2cc37)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e529aff29ec2cc37)]
    #[bench::space_run(args = (8usize), setup = setup_native_e529aff29ec2cc37)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e529aff29ec2cc37)]
    #[bench::alternating(args = (10usize), setup = setup_native_e529aff29ec2cc37)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e529aff29ec2cc37)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e529aff29ec2cc37)]
    fn native_e529aff29ec2cc37(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e529aff29ec2cc37"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e529aff29ec2cc37(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E529AFF29EC2CC37,
        GROUP_NAME,
        "count_rust_0_2_hp_1_e529aff29ec2cc37"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e529aff29ec2cc37)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e529aff29ec2cc37)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e529aff29ec2cc37)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e529aff29ec2cc37)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e529aff29ec2cc37)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e529aff29ec2cc37)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e529aff29ec2cc37)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e529aff29ec2cc37)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e529aff29ec2cc37)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e529aff29ec2cc37)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e529aff29ec2cc37)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e529aff29ec2cc37)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e529aff29ec2cc37)]
    fn rust_e529aff29ec2cc37(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e529aff29ec2cc37"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e529aff29ec2cc37(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E529AFF29EC2CC37,
        GROUP_NAME,
        "count_rust_0_2_hp_1_e529aff29ec2cc37"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e529aff29ec2cc37)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e529aff29ec2cc37)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e529aff29ec2cc37)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e529aff29ec2cc37)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e529aff29ec2cc37)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e529aff29ec2cc37)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e529aff29ec2cc37)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e529aff29ec2cc37)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e529aff29ec2cc37)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e529aff29ec2cc37)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e529aff29ec2cc37)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e529aff29ec2cc37)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e529aff29ec2cc37)]
    fn reference_e529aff29ec2cc37(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e529aff29ec2cc37"
        );
        std::hint::black_box(result)
    }
    fn setup_native_66203bd9973b4502(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_66203BD9973B4502,
        GROUP_NAME,
        "count_pcre_0_2_itel_build_66203bd9973b4502"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_66203bd9973b4502)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_66203bd9973b4502)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_66203bd9973b4502)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_66203bd9973b4502)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_66203bd9973b4502)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_66203bd9973b4502)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_66203bd9973b4502)]
    #[bench::zero_run(args = (7usize), setup = setup_native_66203bd9973b4502)]
    #[bench::space_run(args = (8usize), setup = setup_native_66203bd9973b4502)]
    #[bench::newline_run(args = (9usize), setup = setup_native_66203bd9973b4502)]
    #[bench::alternating(args = (10usize), setup = setup_native_66203bd9973b4502)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_66203bd9973b4502)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_66203bd9973b4502)]
    fn native_66203bd9973b4502(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_66203bd9973b4502"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_66203bd9973b4502(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_66203BD9973B4502,
        GROUP_NAME,
        "count_rust_0_2_itel_build_66203bd9973b4502"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_66203bd9973b4502)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_66203bd9973b4502)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_66203bd9973b4502)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_66203bd9973b4502)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_66203bd9973b4502)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_66203bd9973b4502)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_66203bd9973b4502)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_66203bd9973b4502)]
    #[bench::space_run(args = (8usize), setup = setup_rust_66203bd9973b4502)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_66203bd9973b4502)]
    #[bench::alternating(args = (10usize), setup = setup_rust_66203bd9973b4502)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_66203bd9973b4502)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_66203bd9973b4502)]
    fn rust_66203bd9973b4502(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_66203bd9973b4502"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_66203bd9973b4502(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_66203BD9973B4502,
        GROUP_NAME,
        "count_rust_0_2_itel_build_66203bd9973b4502"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_66203bd9973b4502)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_66203bd9973b4502)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_66203bd9973b4502)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_66203bd9973b4502)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_66203bd9973b4502)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_66203bd9973b4502)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_66203bd9973b4502)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_66203bd9973b4502)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_66203bd9973b4502)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_66203bd9973b4502)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_66203bd9973b4502)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_66203bd9973b4502)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_66203bd9973b4502)]
    fn reference_66203bd9973b4502(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_66203bd9973b4502"
        );
        std::hint::black_box(result)
    }
    fn setup_native_7613bef8557f3518(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_7613BEF8557F3518,
        GROUP_NAME,
        "count_pcre_0_2_android_for_7613bef8557f3518"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_7613bef8557f3518)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_7613bef8557f3518)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_7613bef8557f3518)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_7613bef8557f3518)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_7613bef8557f3518)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_7613bef8557f3518)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_7613bef8557f3518)]
    #[bench::zero_run(args = (7usize), setup = setup_native_7613bef8557f3518)]
    #[bench::space_run(args = (8usize), setup = setup_native_7613bef8557f3518)]
    #[bench::newline_run(args = (9usize), setup = setup_native_7613bef8557f3518)]
    #[bench::alternating(args = (10usize), setup = setup_native_7613bef8557f3518)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_7613bef8557f3518)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_7613bef8557f3518)]
    fn native_7613bef8557f3518(input: support::Input) -> usize {
        let result = native_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_7613bef8557f3518"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7613bef8557f3518(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7613BEF8557F3518,
        GROUP_NAME,
        "count_rust_0_2_android_for_7613bef8557f3518"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7613bef8557f3518)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7613bef8557f3518)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7613bef8557f3518)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7613bef8557f3518)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7613bef8557f3518)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7613bef8557f3518)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7613bef8557f3518)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7613bef8557f3518)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7613bef8557f3518)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7613bef8557f3518)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7613bef8557f3518)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7613bef8557f3518)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7613bef8557f3518)]
    fn rust_7613bef8557f3518(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7613bef8557f3518"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7613bef8557f3518(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7613BEF8557F3518,
        GROUP_NAME,
        "count_rust_0_2_android_for_7613bef8557f3518"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7613bef8557f3518)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7613bef8557f3518)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7613bef8557f3518)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7613bef8557f3518)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7613bef8557f3518)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7613bef8557f3518)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7613bef8557f3518)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7613bef8557f3518)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7613bef8557f3518)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7613bef8557f3518)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7613bef8557f3518)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7613bef8557f3518)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7613bef8557f3518)]
    fn reference_7613bef8557f3518(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7613bef8557f3518"
        );
        std::hint::black_box(result)
    }
    fn setup_native_383734ec11920800(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_383734EC11920800,
        GROUP_NAME,
        "count_pcre_0_2_xolo_0_383734ec11920800"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_383734ec11920800)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_383734ec11920800)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_383734ec11920800)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_383734ec11920800)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_383734ec11920800)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_383734ec11920800)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_383734ec11920800)]
    #[bench::zero_run(args = (7usize), setup = setup_native_383734ec11920800)]
    #[bench::space_run(args = (8usize), setup = setup_native_383734ec11920800)]
    #[bench::newline_run(args = (9usize), setup = setup_native_383734ec11920800)]
    #[bench::alternating(args = (10usize), setup = setup_native_383734ec11920800)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_383734ec11920800)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_383734ec11920800)]
    fn native_383734ec11920800(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_383734ec11920800"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_383734ec11920800(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_383734EC11920800,
        GROUP_NAME,
        "count_rust_0_2_xolo_0_383734ec11920800"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_383734ec11920800)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_383734ec11920800)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_383734ec11920800)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_383734ec11920800)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_383734ec11920800)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_383734ec11920800)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_383734ec11920800)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_383734ec11920800)]
    #[bench::space_run(args = (8usize), setup = setup_rust_383734ec11920800)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_383734ec11920800)]
    #[bench::alternating(args = (10usize), setup = setup_rust_383734ec11920800)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_383734ec11920800)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_383734ec11920800)]
    fn rust_383734ec11920800(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_383734ec11920800"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_383734ec11920800(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_383734EC11920800,
        GROUP_NAME,
        "count_rust_0_2_xolo_0_383734ec11920800"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_383734ec11920800)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_383734ec11920800)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_383734ec11920800)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_383734ec11920800)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_383734ec11920800)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_383734ec11920800)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_383734ec11920800)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_383734ec11920800)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_383734ec11920800)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_383734ec11920800)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_383734ec11920800)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_383734ec11920800)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_383734ec11920800)]
    fn reference_383734ec11920800(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_383734ec11920800"
        );
        std::hint::black_box(result)
    }
    fn setup_native_18f836013aad8f92(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_18F836013AAD8F92,
        GROUP_NAME,
        "count_pcre_0_2_omega_mid_18f836013aad8f92"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_18f836013aad8f92)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_18f836013aad8f92)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_18f836013aad8f92)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_18f836013aad8f92)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_18f836013aad8f92)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_18f836013aad8f92)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_18f836013aad8f92)]
    #[bench::zero_run(args = (7usize), setup = setup_native_18f836013aad8f92)]
    #[bench::space_run(args = (8usize), setup = setup_native_18f836013aad8f92)]
    #[bench::newline_run(args = (9usize), setup = setup_native_18f836013aad8f92)]
    #[bench::alternating(args = (10usize), setup = setup_native_18f836013aad8f92)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_18f836013aad8f92)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_18f836013aad8f92)]
    fn native_18f836013aad8f92(input: support::Input) -> usize {
        let result = native_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_18f836013aad8f92"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_18f836013aad8f92(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_18F836013AAD8F92,
        GROUP_NAME,
        "count_rust_0_2_omega_mid_18f836013aad8f92"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_18f836013aad8f92)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_18f836013aad8f92)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_18f836013aad8f92)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_18f836013aad8f92)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_18f836013aad8f92)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_18f836013aad8f92)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_18f836013aad8f92)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_18f836013aad8f92)]
    #[bench::space_run(args = (8usize), setup = setup_rust_18f836013aad8f92)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_18f836013aad8f92)]
    #[bench::alternating(args = (10usize), setup = setup_rust_18f836013aad8f92)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_18f836013aad8f92)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_18f836013aad8f92)]
    fn rust_18f836013aad8f92(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_18f836013aad8f92"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_18f836013aad8f92(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_18F836013AAD8F92,
        GROUP_NAME,
        "count_rust_0_2_omega_mid_18f836013aad8f92"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_18f836013aad8f92)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_18f836013aad8f92)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_18f836013aad8f92)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_18f836013aad8f92)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_18f836013aad8f92)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_18f836013aad8f92)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_18f836013aad8f92)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_18f836013aad8f92)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_18f836013aad8f92)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_18f836013aad8f92)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_18f836013aad8f92)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_18f836013aad8f92)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_18f836013aad8f92)]
    fn reference_18f836013aad8f92(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_18f836013aad8f92"
        );
        std::hint::black_box(result)
    }
    fn setup_native_5d4aeebd8cad466e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_5D4AEEBD8CAD466E,
        GROUP_NAME,
        "count_pcre_0_2_explay_1_5d4aeebd8cad466e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_5d4aeebd8cad466e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_5d4aeebd8cad466e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_5d4aeebd8cad466e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_5d4aeebd8cad466e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_5d4aeebd8cad466e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_5d4aeebd8cad466e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_5d4aeebd8cad466e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_5d4aeebd8cad466e)]
    #[bench::space_run(args = (8usize), setup = setup_native_5d4aeebd8cad466e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_5d4aeebd8cad466e)]
    #[bench::alternating(args = (10usize), setup = setup_native_5d4aeebd8cad466e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_5d4aeebd8cad466e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_5d4aeebd8cad466e)]
    fn native_5d4aeebd8cad466e(input: support::Input) -> usize {
        let result = native_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_5d4aeebd8cad466e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5d4aeebd8cad466e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5D4AEEBD8CAD466E,
        GROUP_NAME,
        "count_rust_0_2_explay_1_5d4aeebd8cad466e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5d4aeebd8cad466e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5d4aeebd8cad466e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5d4aeebd8cad466e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5d4aeebd8cad466e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5d4aeebd8cad466e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5d4aeebd8cad466e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5d4aeebd8cad466e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5d4aeebd8cad466e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5d4aeebd8cad466e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5d4aeebd8cad466e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5d4aeebd8cad466e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5d4aeebd8cad466e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5d4aeebd8cad466e)]
    fn rust_5d4aeebd8cad466e(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5d4aeebd8cad466e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5d4aeebd8cad466e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5D4AEEBD8CAD466E,
        GROUP_NAME,
        "count_rust_0_2_explay_1_5d4aeebd8cad466e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5d4aeebd8cad466e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5d4aeebd8cad466e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5d4aeebd8cad466e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5d4aeebd8cad466e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5d4aeebd8cad466e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5d4aeebd8cad466e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5d4aeebd8cad466e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5d4aeebd8cad466e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5d4aeebd8cad466e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5d4aeebd8cad466e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5d4aeebd8cad466e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5d4aeebd8cad466e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5d4aeebd8cad466e)]
    fn reference_5d4aeebd8cad466e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5d4aeebd8cad466e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_5e917dbf513d2323(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_5E917DBF513D2323,
        GROUP_NAME,
        "count_pcre_0_2_airpad_1_5e917dbf513d2323"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_5e917dbf513d2323)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_5e917dbf513d2323)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_5e917dbf513d2323)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_5e917dbf513d2323)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_5e917dbf513d2323)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_5e917dbf513d2323)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_5e917dbf513d2323)]
    #[bench::zero_run(args = (7usize), setup = setup_native_5e917dbf513d2323)]
    #[bench::space_run(args = (8usize), setup = setup_native_5e917dbf513d2323)]
    #[bench::newline_run(args = (9usize), setup = setup_native_5e917dbf513d2323)]
    #[bench::alternating(args = (10usize), setup = setup_native_5e917dbf513d2323)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_5e917dbf513d2323)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_5e917dbf513d2323)]
    fn native_5e917dbf513d2323(input: support::Input) -> usize {
        let result = native_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_5e917dbf513d2323"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5e917dbf513d2323(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5E917DBF513D2323,
        GROUP_NAME,
        "count_rust_0_2_airpad_1_5e917dbf513d2323"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5e917dbf513d2323)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5e917dbf513d2323)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5e917dbf513d2323)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5e917dbf513d2323)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5e917dbf513d2323)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5e917dbf513d2323)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5e917dbf513d2323)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5e917dbf513d2323)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5e917dbf513d2323)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5e917dbf513d2323)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5e917dbf513d2323)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5e917dbf513d2323)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5e917dbf513d2323)]
    fn rust_5e917dbf513d2323(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5e917dbf513d2323"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5e917dbf513d2323(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5E917DBF513D2323,
        GROUP_NAME,
        "count_rust_0_2_airpad_1_5e917dbf513d2323"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5e917dbf513d2323)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5e917dbf513d2323)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5e917dbf513d2323)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5e917dbf513d2323)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5e917dbf513d2323)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5e917dbf513d2323)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5e917dbf513d2323)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5e917dbf513d2323)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5e917dbf513d2323)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5e917dbf513d2323)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5e917dbf513d2323)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5e917dbf513d2323)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5e917dbf513d2323)]
    fn reference_5e917dbf513d2323(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5e917dbf513d2323"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b670c31ff5ea44c8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B670C31FF5EA44C8,
        GROUP_NAME,
        "count_pcre_0_2_pov_1_b670c31ff5ea44c8"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b670c31ff5ea44c8)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b670c31ff5ea44c8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b670c31ff5ea44c8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b670c31ff5ea44c8)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b670c31ff5ea44c8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b670c31ff5ea44c8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b670c31ff5ea44c8)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b670c31ff5ea44c8)]
    #[bench::space_run(args = (8usize), setup = setup_native_b670c31ff5ea44c8)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b670c31ff5ea44c8)]
    #[bench::alternating(args = (10usize), setup = setup_native_b670c31ff5ea44c8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b670c31ff5ea44c8)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b670c31ff5ea44c8)]
    fn native_b670c31ff5ea44c8(input: support::Input) -> usize {
        let result = native_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b670c31ff5ea44c8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b670c31ff5ea44c8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B670C31FF5EA44C8,
        GROUP_NAME,
        "count_rust_0_2_pov_1_b670c31ff5ea44c8"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b670c31ff5ea44c8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b670c31ff5ea44c8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b670c31ff5ea44c8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b670c31ff5ea44c8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b670c31ff5ea44c8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b670c31ff5ea44c8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b670c31ff5ea44c8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b670c31ff5ea44c8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b670c31ff5ea44c8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b670c31ff5ea44c8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b670c31ff5ea44c8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b670c31ff5ea44c8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b670c31ff5ea44c8)]
    fn rust_b670c31ff5ea44c8(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b670c31ff5ea44c8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b670c31ff5ea44c8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B670C31FF5EA44C8,
        GROUP_NAME,
        "count_rust_0_2_pov_1_b670c31ff5ea44c8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b670c31ff5ea44c8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b670c31ff5ea44c8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b670c31ff5ea44c8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b670c31ff5ea44c8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b670c31ff5ea44c8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b670c31ff5ea44c8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b670c31ff5ea44c8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b670c31ff5ea44c8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b670c31ff5ea44c8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b670c31ff5ea44c8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b670c31ff5ea44c8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b670c31ff5ea44c8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b670c31ff5ea44c8)]
    fn reference_b670c31ff5ea44c8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b670c31ff5ea44c8"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d2f99917b14fc557(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D2F99917B14FC557,
        GROUP_NAME,
        "count_pcre_0_2_dell_1_d2f99917b14fc557"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d2f99917b14fc557)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d2f99917b14fc557)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d2f99917b14fc557)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d2f99917b14fc557)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d2f99917b14fc557)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d2f99917b14fc557)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d2f99917b14fc557)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d2f99917b14fc557)]
    #[bench::space_run(args = (8usize), setup = setup_native_d2f99917b14fc557)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d2f99917b14fc557)]
    #[bench::alternating(args = (10usize), setup = setup_native_d2f99917b14fc557)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d2f99917b14fc557)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d2f99917b14fc557)]
    fn native_d2f99917b14fc557(input: support::Input) -> usize {
        let result = native_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d2f99917b14fc557"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d2f99917b14fc557(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D2F99917B14FC557,
        GROUP_NAME,
        "count_rust_0_2_dell_1_d2f99917b14fc557"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d2f99917b14fc557)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d2f99917b14fc557)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d2f99917b14fc557)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d2f99917b14fc557)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d2f99917b14fc557)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d2f99917b14fc557)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d2f99917b14fc557)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d2f99917b14fc557)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d2f99917b14fc557)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d2f99917b14fc557)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d2f99917b14fc557)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d2f99917b14fc557)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d2f99917b14fc557)]
    fn rust_d2f99917b14fc557(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d2f99917b14fc557"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d2f99917b14fc557(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D2F99917B14FC557,
        GROUP_NAME,
        "count_rust_0_2_dell_1_d2f99917b14fc557"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d2f99917b14fc557)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d2f99917b14fc557)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d2f99917b14fc557)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d2f99917b14fc557)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d2f99917b14fc557)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d2f99917b14fc557)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d2f99917b14fc557)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d2f99917b14fc557)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d2f99917b14fc557)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d2f99917b14fc557)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d2f99917b14fc557)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d2f99917b14fc557)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d2f99917b14fc557)]
    fn reference_d2f99917b14fc557(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d2f99917b14fc557"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d4d4aa2059f3cede(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D4D4AA2059F3CEDE,
        GROUP_NAME,
        "count_pcre_0_2_ivio_1_d4d4aa2059f3cede"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d4d4aa2059f3cede)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d4d4aa2059f3cede)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d4d4aa2059f3cede)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d4d4aa2059f3cede)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d4d4aa2059f3cede)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d4d4aa2059f3cede)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d4d4aa2059f3cede)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d4d4aa2059f3cede)]
    #[bench::space_run(args = (8usize), setup = setup_native_d4d4aa2059f3cede)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d4d4aa2059f3cede)]
    #[bench::alternating(args = (10usize), setup = setup_native_d4d4aa2059f3cede)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d4d4aa2059f3cede)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d4d4aa2059f3cede)]
    fn native_d4d4aa2059f3cede(input: support::Input) -> usize {
        let result = native_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d4d4aa2059f3cede"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d4d4aa2059f3cede(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D4D4AA2059F3CEDE,
        GROUP_NAME,
        "count_rust_0_2_ivio_1_d4d4aa2059f3cede"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d4d4aa2059f3cede)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d4d4aa2059f3cede)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d4d4aa2059f3cede)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d4d4aa2059f3cede)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d4d4aa2059f3cede)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d4d4aa2059f3cede)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d4d4aa2059f3cede)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d4d4aa2059f3cede)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d4d4aa2059f3cede)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d4d4aa2059f3cede)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d4d4aa2059f3cede)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d4d4aa2059f3cede)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d4d4aa2059f3cede)]
    fn rust_d4d4aa2059f3cede(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d4d4aa2059f3cede"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d4d4aa2059f3cede(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D4D4AA2059F3CEDE,
        GROUP_NAME,
        "count_rust_0_2_ivio_1_d4d4aa2059f3cede"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d4d4aa2059f3cede)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d4d4aa2059f3cede)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d4d4aa2059f3cede)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d4d4aa2059f3cede)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d4d4aa2059f3cede)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d4d4aa2059f3cede)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d4d4aa2059f3cede)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d4d4aa2059f3cede)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d4d4aa2059f3cede)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d4d4aa2059f3cede)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d4d4aa2059f3cede)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d4d4aa2059f3cede)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d4d4aa2059f3cede)]
    fn reference_d4d4aa2059f3cede(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d4d4aa2059f3cede"
        );
        std::hint::black_box(result)
    }
    fn setup_native_dde61c021fecbdb0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_DDE61C021FECBDB0,
        GROUP_NAME,
        "count_pcre_0_2_multilaser_1_dde61c021fecbdb0"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_dde61c021fecbdb0)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_dde61c021fecbdb0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_dde61c021fecbdb0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_dde61c021fecbdb0)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_dde61c021fecbdb0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_dde61c021fecbdb0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_dde61c021fecbdb0)]
    #[bench::zero_run(args = (7usize), setup = setup_native_dde61c021fecbdb0)]
    #[bench::space_run(args = (8usize), setup = setup_native_dde61c021fecbdb0)]
    #[bench::newline_run(args = (9usize), setup = setup_native_dde61c021fecbdb0)]
    #[bench::alternating(args = (10usize), setup = setup_native_dde61c021fecbdb0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_dde61c021fecbdb0)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_dde61c021fecbdb0)]
    fn native_dde61c021fecbdb0(input: support::Input) -> usize {
        let result = native_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_dde61c021fecbdb0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_dde61c021fecbdb0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_DDE61C021FECBDB0,
        GROUP_NAME,
        "count_rust_0_2_multilaser_1_dde61c021fecbdb0"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_dde61c021fecbdb0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_dde61c021fecbdb0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_dde61c021fecbdb0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_dde61c021fecbdb0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_dde61c021fecbdb0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_dde61c021fecbdb0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_dde61c021fecbdb0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_dde61c021fecbdb0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_dde61c021fecbdb0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_dde61c021fecbdb0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_dde61c021fecbdb0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_dde61c021fecbdb0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_dde61c021fecbdb0)]
    fn rust_dde61c021fecbdb0(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_dde61c021fecbdb0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_dde61c021fecbdb0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DDE61C021FECBDB0,
        GROUP_NAME,
        "count_rust_0_2_multilaser_1_dde61c021fecbdb0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_dde61c021fecbdb0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_dde61c021fecbdb0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_dde61c021fecbdb0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_dde61c021fecbdb0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_dde61c021fecbdb0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_dde61c021fecbdb0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_dde61c021fecbdb0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_dde61c021fecbdb0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_dde61c021fecbdb0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_dde61c021fecbdb0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_dde61c021fecbdb0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_dde61c021fecbdb0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_dde61c021fecbdb0)]
    fn reference_dde61c021fecbdb0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_dde61c021fecbdb0"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e75e5a37611d7b40(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E75E5A37611D7B40,
        GROUP_NAME,
        "count_pcre_0_2_xolo_1_e75e5a37611d7b40"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e75e5a37611d7b40)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e75e5a37611d7b40)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e75e5a37611d7b40)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e75e5a37611d7b40)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e75e5a37611d7b40)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e75e5a37611d7b40)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e75e5a37611d7b40)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e75e5a37611d7b40)]
    #[bench::space_run(args = (8usize), setup = setup_native_e75e5a37611d7b40)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e75e5a37611d7b40)]
    #[bench::alternating(args = (10usize), setup = setup_native_e75e5a37611d7b40)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e75e5a37611d7b40)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e75e5a37611d7b40)]
    fn native_e75e5a37611d7b40(input: support::Input) -> usize {
        let result = native_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e75e5a37611d7b40"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e75e5a37611d7b40(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E75E5A37611D7B40,
        GROUP_NAME,
        "count_rust_0_2_xolo_1_e75e5a37611d7b40"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e75e5a37611d7b40)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e75e5a37611d7b40)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e75e5a37611d7b40)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e75e5a37611d7b40)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e75e5a37611d7b40)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e75e5a37611d7b40)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e75e5a37611d7b40)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e75e5a37611d7b40)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e75e5a37611d7b40)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e75e5a37611d7b40)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e75e5a37611d7b40)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e75e5a37611d7b40)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e75e5a37611d7b40)]
    fn rust_e75e5a37611d7b40(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e75e5a37611d7b40"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e75e5a37611d7b40(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E75E5A37611D7B40,
        GROUP_NAME,
        "count_rust_0_2_xolo_1_e75e5a37611d7b40"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e75e5a37611d7b40)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e75e5a37611d7b40)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e75e5a37611d7b40)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e75e5a37611d7b40)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e75e5a37611d7b40)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e75e5a37611d7b40)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e75e5a37611d7b40)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e75e5a37611d7b40)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e75e5a37611d7b40)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e75e5a37611d7b40)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e75e5a37611d7b40)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e75e5a37611d7b40)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e75e5a37611d7b40)]
    fn reference_e75e5a37611d7b40(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e75e5a37611d7b40"
        );
        std::hint::black_box(result)
    }
    fn setup_native_696d64329d32934e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_696D64329D32934E,
        GROUP_NAME,
        "count_pcre_0_2_haier_1_696d64329d32934e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_696d64329d32934e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_696d64329d32934e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_696d64329d32934e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_696d64329d32934e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_696d64329d32934e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_696d64329d32934e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_696d64329d32934e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_696d64329d32934e)]
    #[bench::space_run(args = (8usize), setup = setup_native_696d64329d32934e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_696d64329d32934e)]
    #[bench::alternating(args = (10usize), setup = setup_native_696d64329d32934e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_696d64329d32934e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_696d64329d32934e)]
    fn native_696d64329d32934e(input: support::Input) -> usize {
        let result = native_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_696d64329d32934e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_696d64329d32934e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_696D64329D32934E,
        GROUP_NAME,
        "count_rust_0_2_haier_1_696d64329d32934e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_696d64329d32934e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_696d64329d32934e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_696d64329d32934e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_696d64329d32934e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_696d64329d32934e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_696d64329d32934e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_696d64329d32934e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_696d64329d32934e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_696d64329d32934e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_696d64329d32934e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_696d64329d32934e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_696d64329d32934e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_696d64329d32934e)]
    fn rust_696d64329d32934e(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_696d64329d32934e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_696d64329d32934e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_696D64329D32934E,
        GROUP_NAME,
        "count_rust_0_2_haier_1_696d64329d32934e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_696d64329d32934e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_696d64329d32934e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_696d64329d32934e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_696d64329d32934e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_696d64329d32934e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_696d64329d32934e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_696d64329d32934e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_696d64329d32934e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_696d64329d32934e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_696d64329d32934e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_696d64329d32934e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_696d64329d32934e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_696d64329d32934e)]
    fn reference_696d64329d32934e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_696d64329d32934e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0b79ef5726071283(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0B79EF5726071283,
        GROUP_NAME,
        "count_rust_https_bandcamp_com_type_0b79ef5726071283"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0b79ef5726071283)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0b79ef5726071283)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0b79ef5726071283)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0b79ef5726071283)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0b79ef5726071283)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0b79ef5726071283)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0b79ef5726071283)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0b79ef5726071283)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0b79ef5726071283)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0b79ef5726071283)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0b79ef5726071283)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0b79ef5726071283)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0b79ef5726071283)]
    fn rust_0b79ef5726071283(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0b79ef5726071283"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0b79ef5726071283(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0B79EF5726071283,
        GROUP_NAME,
        "count_rust_https_bandcamp_com_type_0b79ef5726071283"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0b79ef5726071283)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0b79ef5726071283)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0b79ef5726071283)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0b79ef5726071283)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0b79ef5726071283)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0b79ef5726071283)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0b79ef5726071283)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0b79ef5726071283)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0b79ef5726071283)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0b79ef5726071283)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0b79ef5726071283)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0b79ef5726071283)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0b79ef5726071283)]
    fn reference_0b79ef5726071283(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0b79ef5726071283"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_dddb5da6f02a0a04(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_DDDB5DA6F02A0A04,
        GROUP_NAME,
        "count_rust_https_github_com_commit_dddb5da6f02a0a04"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_dddb5da6f02a0a04)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_dddb5da6f02a0a04)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_dddb5da6f02a0a04)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_dddb5da6f02a0a04)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_dddb5da6f02a0a04)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_dddb5da6f02a0a04)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_dddb5da6f02a0a04)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_dddb5da6f02a0a04)]
    #[bench::space_run(args = (8usize), setup = setup_rust_dddb5da6f02a0a04)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_dddb5da6f02a0a04)]
    #[bench::alternating(args = (10usize), setup = setup_rust_dddb5da6f02a0a04)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_dddb5da6f02a0a04)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_dddb5da6f02a0a04)]
    fn rust_dddb5da6f02a0a04(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_dddb5da6f02a0a04"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_dddb5da6f02a0a04(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DDDB5DA6F02A0A04,
        GROUP_NAME,
        "count_rust_https_github_com_commit_dddb5da6f02a0a04"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_dddb5da6f02a0a04)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_dddb5da6f02a0a04)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_dddb5da6f02a0a04)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_dddb5da6f02a0a04)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_dddb5da6f02a0a04)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_dddb5da6f02a0a04)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_dddb5da6f02a0a04)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_dddb5da6f02a0a04)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_dddb5da6f02a0a04)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_dddb5da6f02a0a04)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_dddb5da6f02a0a04)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_dddb5da6f02a0a04)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_dddb5da6f02a0a04)]
    fn reference_dddb5da6f02a0a04(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_dddb5da6f02a0a04"
        );
        std::hint::black_box(result)
    }
    fn setup_native_265aafed9f8b4156(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_265AAFED9F8B4156,
        GROUP_NAME,
        "count_pcre_0_2_airis_0_265aafed9f8b4156"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_265aafed9f8b4156)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_265aafed9f8b4156)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_265aafed9f8b4156)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_265aafed9f8b4156)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_265aafed9f8b4156)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_265aafed9f8b4156)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_265aafed9f8b4156)]
    #[bench::zero_run(args = (7usize), setup = setup_native_265aafed9f8b4156)]
    #[bench::space_run(args = (8usize), setup = setup_native_265aafed9f8b4156)]
    #[bench::newline_run(args = (9usize), setup = setup_native_265aafed9f8b4156)]
    #[bench::alternating(args = (10usize), setup = setup_native_265aafed9f8b4156)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_265aafed9f8b4156)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_265aafed9f8b4156)]
    fn native_265aafed9f8b4156(input: support::Input) -> usize {
        let result = native_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_265aafed9f8b4156"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_265aafed9f8b4156(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_265AAFED9F8B4156,
        GROUP_NAME,
        "count_rust_0_2_airis_0_265aafed9f8b4156"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_265aafed9f8b4156)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_265aafed9f8b4156)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_265aafed9f8b4156)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_265aafed9f8b4156)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_265aafed9f8b4156)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_265aafed9f8b4156)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_265aafed9f8b4156)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_265aafed9f8b4156)]
    #[bench::space_run(args = (8usize), setup = setup_rust_265aafed9f8b4156)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_265aafed9f8b4156)]
    #[bench::alternating(args = (10usize), setup = setup_rust_265aafed9f8b4156)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_265aafed9f8b4156)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_265aafed9f8b4156)]
    fn rust_265aafed9f8b4156(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_265aafed9f8b4156"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_265aafed9f8b4156(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_265AAFED9F8B4156,
        GROUP_NAME,
        "count_rust_0_2_airis_0_265aafed9f8b4156"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_265aafed9f8b4156)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_265aafed9f8b4156)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_265aafed9f8b4156)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_265aafed9f8b4156)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_265aafed9f8b4156)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_265aafed9f8b4156)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_265aafed9f8b4156)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_265aafed9f8b4156)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_265aafed9f8b4156)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_265aafed9f8b4156)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_265aafed9f8b4156)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_265aafed9f8b4156)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_265aafed9f8b4156)]
    fn reference_265aafed9f8b4156(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_265aafed9f8b4156"
        );
        std::hint::black_box(result)
    }
    fn setup_native_09e5fab89ea77ca7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_09E5FAB89EA77CA7,
        GROUP_NAME,
        "count_pcre_0_2_asus_0_09e5fab89ea77ca7"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_09e5fab89ea77ca7)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_09e5fab89ea77ca7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_09e5fab89ea77ca7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_09e5fab89ea77ca7)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_09e5fab89ea77ca7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_09e5fab89ea77ca7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_09e5fab89ea77ca7)]
    #[bench::zero_run(args = (7usize), setup = setup_native_09e5fab89ea77ca7)]
    #[bench::space_run(args = (8usize), setup = setup_native_09e5fab89ea77ca7)]
    #[bench::newline_run(args = (9usize), setup = setup_native_09e5fab89ea77ca7)]
    #[bench::alternating(args = (10usize), setup = setup_native_09e5fab89ea77ca7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_09e5fab89ea77ca7)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_09e5fab89ea77ca7)]
    fn native_09e5fab89ea77ca7(input: support::Input) -> usize {
        let result = native_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_09e5fab89ea77ca7"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_09e5fab89ea77ca7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_09E5FAB89EA77CA7,
        GROUP_NAME,
        "count_rust_0_2_asus_0_09e5fab89ea77ca7"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_09e5fab89ea77ca7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_09e5fab89ea77ca7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_09e5fab89ea77ca7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_09e5fab89ea77ca7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_09e5fab89ea77ca7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_09e5fab89ea77ca7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_09e5fab89ea77ca7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_09e5fab89ea77ca7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_09e5fab89ea77ca7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_09e5fab89ea77ca7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_09e5fab89ea77ca7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_09e5fab89ea77ca7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_09e5fab89ea77ca7)]
    fn rust_09e5fab89ea77ca7(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_09e5fab89ea77ca7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_09e5fab89ea77ca7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_09E5FAB89EA77CA7,
        GROUP_NAME,
        "count_rust_0_2_asus_0_09e5fab89ea77ca7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_09e5fab89ea77ca7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_09e5fab89ea77ca7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_09e5fab89ea77ca7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_09e5fab89ea77ca7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_09e5fab89ea77ca7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_09e5fab89ea77ca7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_09e5fab89ea77ca7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_09e5fab89ea77ca7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_09e5fab89ea77ca7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_09e5fab89ea77ca7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_09e5fab89ea77ca7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_09e5fab89ea77ca7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_09e5fab89ea77ca7)]
    fn reference_09e5fab89ea77ca7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_09e5fab89ea77ca7"
        );
        std::hint::black_box(result)
    }
    fn setup_native_06f4892019463ab3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_06F4892019463AB3,
        GROUP_NAME,
        "count_pcre_0_2_karbonn_1_06f4892019463ab3"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_06f4892019463ab3)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_06f4892019463ab3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_06f4892019463ab3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_06f4892019463ab3)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_06f4892019463ab3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_06f4892019463ab3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_06f4892019463ab3)]
    #[bench::zero_run(args = (7usize), setup = setup_native_06f4892019463ab3)]
    #[bench::space_run(args = (8usize), setup = setup_native_06f4892019463ab3)]
    #[bench::newline_run(args = (9usize), setup = setup_native_06f4892019463ab3)]
    #[bench::alternating(args = (10usize), setup = setup_native_06f4892019463ab3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_06f4892019463ab3)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_06f4892019463ab3)]
    fn native_06f4892019463ab3(input: support::Input) -> usize {
        let result = native_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_06f4892019463ab3"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_06f4892019463ab3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_06F4892019463AB3,
        GROUP_NAME,
        "count_rust_0_2_karbonn_1_06f4892019463ab3"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_06f4892019463ab3)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_06f4892019463ab3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_06f4892019463ab3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_06f4892019463ab3)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_06f4892019463ab3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_06f4892019463ab3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_06f4892019463ab3)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_06f4892019463ab3)]
    #[bench::space_run(args = (8usize), setup = setup_rust_06f4892019463ab3)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_06f4892019463ab3)]
    #[bench::alternating(args = (10usize), setup = setup_rust_06f4892019463ab3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_06f4892019463ab3)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_06f4892019463ab3)]
    fn rust_06f4892019463ab3(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_06f4892019463ab3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_06f4892019463ab3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_06F4892019463AB3,
        GROUP_NAME,
        "count_rust_0_2_karbonn_1_06f4892019463ab3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_06f4892019463ab3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_06f4892019463ab3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_06f4892019463ab3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_06f4892019463ab3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_06f4892019463ab3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_06f4892019463ab3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_06f4892019463ab3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_06f4892019463ab3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_06f4892019463ab3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_06f4892019463ab3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_06f4892019463ab3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_06f4892019463ab3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_06f4892019463ab3)]
    fn reference_06f4892019463ab3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_06f4892019463ab3"
        );
        std::hint::black_box(result)
    }
    fn setup_native_2537f89414a14c1c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_2537F89414A14C1C,
        GROUP_NAME,
        "count_pcre_0_2_oppo_1_2537f89414a14c1c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_2537f89414a14c1c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_2537f89414a14c1c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_2537f89414a14c1c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_2537f89414a14c1c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_2537f89414a14c1c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_2537f89414a14c1c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_2537f89414a14c1c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_2537f89414a14c1c)]
    #[bench::space_run(args = (8usize), setup = setup_native_2537f89414a14c1c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_2537f89414a14c1c)]
    #[bench::alternating(args = (10usize), setup = setup_native_2537f89414a14c1c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_2537f89414a14c1c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_2537f89414a14c1c)]
    fn native_2537f89414a14c1c(input: support::Input) -> usize {
        let result = native_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_2537f89414a14c1c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2537f89414a14c1c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2537F89414A14C1C,
        GROUP_NAME,
        "count_rust_0_2_oppo_1_2537f89414a14c1c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2537f89414a14c1c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2537f89414a14c1c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2537f89414a14c1c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2537f89414a14c1c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2537f89414a14c1c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2537f89414a14c1c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2537f89414a14c1c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2537f89414a14c1c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2537f89414a14c1c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2537f89414a14c1c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2537f89414a14c1c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2537f89414a14c1c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2537f89414a14c1c)]
    fn rust_2537f89414a14c1c(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2537f89414a14c1c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2537f89414a14c1c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2537F89414A14C1C,
        GROUP_NAME,
        "count_rust_0_2_oppo_1_2537f89414a14c1c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2537f89414a14c1c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2537f89414a14c1c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2537f89414a14c1c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2537f89414a14c1c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2537f89414a14c1c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2537f89414a14c1c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2537f89414a14c1c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2537f89414a14c1c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2537f89414a14c1c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2537f89414a14c1c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2537f89414a14c1c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2537f89414a14c1c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2537f89414a14c1c)]
    fn reference_2537f89414a14c1c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2537f89414a14c1c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_dbaa2116dd60a8b5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_DBAA2116DD60A8B5,
        GROUP_NAME,
        "count_pcre_0_2_i_mobile_dbaa2116dd60a8b5"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_dbaa2116dd60a8b5)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_dbaa2116dd60a8b5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_dbaa2116dd60a8b5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_dbaa2116dd60a8b5)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_dbaa2116dd60a8b5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_dbaa2116dd60a8b5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_dbaa2116dd60a8b5)]
    #[bench::zero_run(args = (7usize), setup = setup_native_dbaa2116dd60a8b5)]
    #[bench::space_run(args = (8usize), setup = setup_native_dbaa2116dd60a8b5)]
    #[bench::newline_run(args = (9usize), setup = setup_native_dbaa2116dd60a8b5)]
    #[bench::alternating(args = (10usize), setup = setup_native_dbaa2116dd60a8b5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_dbaa2116dd60a8b5)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_dbaa2116dd60a8b5)]
    fn native_dbaa2116dd60a8b5(input: support::Input) -> usize {
        let result = native_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_dbaa2116dd60a8b5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_dbaa2116dd60a8b5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_DBAA2116DD60A8B5,
        GROUP_NAME,
        "count_rust_0_2_i_mobile_dbaa2116dd60a8b5"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_dbaa2116dd60a8b5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_dbaa2116dd60a8b5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_dbaa2116dd60a8b5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_dbaa2116dd60a8b5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_dbaa2116dd60a8b5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_dbaa2116dd60a8b5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_dbaa2116dd60a8b5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_dbaa2116dd60a8b5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_dbaa2116dd60a8b5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_dbaa2116dd60a8b5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_dbaa2116dd60a8b5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_dbaa2116dd60a8b5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_dbaa2116dd60a8b5)]
    fn rust_dbaa2116dd60a8b5(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_dbaa2116dd60a8b5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_dbaa2116dd60a8b5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DBAA2116DD60A8B5,
        GROUP_NAME,
        "count_rust_0_2_i_mobile_dbaa2116dd60a8b5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_dbaa2116dd60a8b5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_dbaa2116dd60a8b5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_dbaa2116dd60a8b5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_dbaa2116dd60a8b5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_dbaa2116dd60a8b5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_dbaa2116dd60a8b5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_dbaa2116dd60a8b5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_dbaa2116dd60a8b5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_dbaa2116dd60a8b5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_dbaa2116dd60a8b5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_dbaa2116dd60a8b5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_dbaa2116dd60a8b5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_dbaa2116dd60a8b5)]
    fn reference_dbaa2116dd60a8b5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_dbaa2116dd60a8b5"
        );
        std::hint::black_box(result)
    }
    fn setup_native_edadbb527096ad40(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_EDADBB527096AD40,
        GROUP_NAME,
        "count_pcre_v_x00s_x00_x00v_edadbb527096ad40"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_edadbb527096ad40)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_edadbb527096ad40)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_edadbb527096ad40)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_edadbb527096ad40)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_edadbb527096ad40)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_edadbb527096ad40)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_edadbb527096ad40)]
    #[bench::zero_run(args = (7usize), setup = setup_native_edadbb527096ad40)]
    #[bench::space_run(args = (8usize), setup = setup_native_edadbb527096ad40)]
    #[bench::newline_run(args = (9usize), setup = setup_native_edadbb527096ad40)]
    #[bench::alternating(args = (10usize), setup = setup_native_edadbb527096ad40)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_edadbb527096ad40)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_edadbb527096ad40)]
    fn native_edadbb527096ad40(input: support::Input) -> usize {
        let result = native_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_edadbb527096ad40"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_edadbb527096ad40(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_EDADBB527096AD40,
        GROUP_NAME,
        "count_rust_v_x00s_x00_x00v_edadbb527096ad40"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_edadbb527096ad40)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_edadbb527096ad40)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_edadbb527096ad40)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_edadbb527096ad40)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_edadbb527096ad40)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_edadbb527096ad40)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_edadbb527096ad40)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_edadbb527096ad40)]
    #[bench::space_run(args = (8usize), setup = setup_rust_edadbb527096ad40)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_edadbb527096ad40)]
    #[bench::alternating(args = (10usize), setup = setup_rust_edadbb527096ad40)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_edadbb527096ad40)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_edadbb527096ad40)]
    fn rust_edadbb527096ad40(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_edadbb527096ad40"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_edadbb527096ad40(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_EDADBB527096AD40,
        GROUP_NAME,
        "count_rust_v_x00s_x00_x00v_edadbb527096ad40"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_edadbb527096ad40)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_edadbb527096ad40)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_edadbb527096ad40)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_edadbb527096ad40)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_edadbb527096ad40)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_edadbb527096ad40)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_edadbb527096ad40)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_edadbb527096ad40)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_edadbb527096ad40)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_edadbb527096ad40)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_edadbb527096ad40)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_edadbb527096ad40)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_edadbb527096ad40)]
    fn reference_edadbb527096ad40(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_edadbb527096ad40"
        );
        std::hint::black_box(result)
    }
    fn setup_native_71c1febc931fa286(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_71C1FEBC931FA286,
        GROUP_NAME,
        "count_pcre_0_2_aspire_a1_71c1febc931fa286"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_71c1febc931fa286)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_71c1febc931fa286)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_71c1febc931fa286)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_71c1febc931fa286)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_71c1febc931fa286)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_71c1febc931fa286)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_71c1febc931fa286)]
    #[bench::zero_run(args = (7usize), setup = setup_native_71c1febc931fa286)]
    #[bench::space_run(args = (8usize), setup = setup_native_71c1febc931fa286)]
    #[bench::newline_run(args = (9usize), setup = setup_native_71c1febc931fa286)]
    #[bench::alternating(args = (10usize), setup = setup_native_71c1febc931fa286)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_71c1febc931fa286)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_71c1febc931fa286)]
    fn native_71c1febc931fa286(input: support::Input) -> usize {
        let result = native_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_71c1febc931fa286"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_71c1febc931fa286(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_71C1FEBC931FA286,
        GROUP_NAME,
        "count_rust_0_2_aspire_a1_71c1febc931fa286"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_71c1febc931fa286)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_71c1febc931fa286)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_71c1febc931fa286)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_71c1febc931fa286)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_71c1febc931fa286)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_71c1febc931fa286)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_71c1febc931fa286)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_71c1febc931fa286)]
    #[bench::space_run(args = (8usize), setup = setup_rust_71c1febc931fa286)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_71c1febc931fa286)]
    #[bench::alternating(args = (10usize), setup = setup_rust_71c1febc931fa286)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_71c1febc931fa286)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_71c1febc931fa286)]
    fn rust_71c1febc931fa286(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_71c1febc931fa286"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_71c1febc931fa286(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_71C1FEBC931FA286,
        GROUP_NAME,
        "count_rust_0_2_aspire_a1_71c1febc931fa286"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_71c1febc931fa286)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_71c1febc931fa286)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_71c1febc931fa286)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_71c1febc931fa286)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_71c1febc931fa286)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_71c1febc931fa286)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_71c1febc931fa286)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_71c1febc931fa286)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_71c1febc931fa286)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_71c1febc931fa286)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_71c1febc931fa286)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_71c1febc931fa286)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_71c1febc931fa286)]
    fn reference_71c1febc931fa286(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_71c1febc931fa286"
        );
        std::hint::black_box(result)
    }
    fn setup_native_08042544c2e0a29f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_08042544C2E0A29F,
        GROUP_NAME,
        "count_pcre_0_2_cc_elkon_08042544c2e0a29f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_08042544c2e0a29f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_08042544c2e0a29f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_08042544c2e0a29f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_08042544c2e0a29f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_08042544c2e0a29f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_08042544c2e0a29f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_08042544c2e0a29f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_08042544c2e0a29f)]
    #[bench::space_run(args = (8usize), setup = setup_native_08042544c2e0a29f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_08042544c2e0a29f)]
    #[bench::alternating(args = (10usize), setup = setup_native_08042544c2e0a29f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_08042544c2e0a29f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_08042544c2e0a29f)]
    fn native_08042544c2e0a29f(input: support::Input) -> usize {
        let result = native_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_08042544c2e0a29f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_08042544c2e0a29f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_08042544C2E0A29F,
        GROUP_NAME,
        "count_rust_0_2_cc_elkon_08042544c2e0a29f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_08042544c2e0a29f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_08042544c2e0a29f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_08042544c2e0a29f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_08042544c2e0a29f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_08042544c2e0a29f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_08042544c2e0a29f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_08042544c2e0a29f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_08042544c2e0a29f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_08042544c2e0a29f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_08042544c2e0a29f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_08042544c2e0a29f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_08042544c2e0a29f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_08042544c2e0a29f)]
    fn rust_08042544c2e0a29f(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_08042544c2e0a29f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_08042544c2e0a29f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_08042544C2E0A29F,
        GROUP_NAME,
        "count_rust_0_2_cc_elkon_08042544c2e0a29f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_08042544c2e0a29f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_08042544c2e0a29f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_08042544c2e0a29f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_08042544c2e0a29f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_08042544c2e0a29f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_08042544c2e0a29f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_08042544c2e0a29f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_08042544c2e0a29f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_08042544c2e0a29f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_08042544c2e0a29f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_08042544c2e0a29f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_08042544c2e0a29f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_08042544c2e0a29f)]
    fn reference_08042544c2e0a29f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_08042544c2e0a29f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_5773b5dd06b4a701(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_5773B5DD06B4A701,
        GROUP_NAME,
        "count_pcre_0_2_amaze_s_5773b5dd06b4a701"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_5773b5dd06b4a701)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_5773b5dd06b4a701)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_5773b5dd06b4a701)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_5773b5dd06b4a701)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_5773b5dd06b4a701)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_5773b5dd06b4a701)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_5773b5dd06b4a701)]
    #[bench::zero_run(args = (7usize), setup = setup_native_5773b5dd06b4a701)]
    #[bench::space_run(args = (8usize), setup = setup_native_5773b5dd06b4a701)]
    #[bench::newline_run(args = (9usize), setup = setup_native_5773b5dd06b4a701)]
    #[bench::alternating(args = (10usize), setup = setup_native_5773b5dd06b4a701)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_5773b5dd06b4a701)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_5773b5dd06b4a701)]
    fn native_5773b5dd06b4a701(input: support::Input) -> usize {
        let result = native_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_5773b5dd06b4a701"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5773b5dd06b4a701(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5773B5DD06B4A701,
        GROUP_NAME,
        "count_rust_0_2_amaze_s_5773b5dd06b4a701"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5773b5dd06b4a701)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5773b5dd06b4a701)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5773b5dd06b4a701)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5773b5dd06b4a701)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5773b5dd06b4a701)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5773b5dd06b4a701)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5773b5dd06b4a701)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5773b5dd06b4a701)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5773b5dd06b4a701)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5773b5dd06b4a701)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5773b5dd06b4a701)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5773b5dd06b4a701)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5773b5dd06b4a701)]
    fn rust_5773b5dd06b4a701(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5773b5dd06b4a701"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5773b5dd06b4a701(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5773B5DD06B4A701,
        GROUP_NAME,
        "count_rust_0_2_amaze_s_5773b5dd06b4a701"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5773b5dd06b4a701)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5773b5dd06b4a701)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5773b5dd06b4a701)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5773b5dd06b4a701)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5773b5dd06b4a701)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5773b5dd06b4a701)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5773b5dd06b4a701)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5773b5dd06b4a701)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5773b5dd06b4a701)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5773b5dd06b4a701)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5773b5dd06b4a701)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5773b5dd06b4a701)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5773b5dd06b4a701)]
    fn reference_5773b5dd06b4a701(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5773b5dd06b4a701"
        );
        std::hint::black_box(result)
    }
    fn setup_native_594b4cca96b81648(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_594B4CCA96B81648,
        GROUP_NAME,
        "count_pcre_0_2_axioo_1_594b4cca96b81648"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_594b4cca96b81648)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_594b4cca96b81648)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_594b4cca96b81648)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_594b4cca96b81648)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_594b4cca96b81648)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_594b4cca96b81648)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_594b4cca96b81648)]
    #[bench::zero_run(args = (7usize), setup = setup_native_594b4cca96b81648)]
    #[bench::space_run(args = (8usize), setup = setup_native_594b4cca96b81648)]
    #[bench::newline_run(args = (9usize), setup = setup_native_594b4cca96b81648)]
    #[bench::alternating(args = (10usize), setup = setup_native_594b4cca96b81648)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_594b4cca96b81648)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_594b4cca96b81648)]
    fn native_594b4cca96b81648(input: support::Input) -> usize {
        let result = native_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_594b4cca96b81648"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_594b4cca96b81648(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_594B4CCA96B81648,
        GROUP_NAME,
        "count_rust_0_2_axioo_1_594b4cca96b81648"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_594b4cca96b81648)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_594b4cca96b81648)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_594b4cca96b81648)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_594b4cca96b81648)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_594b4cca96b81648)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_594b4cca96b81648)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_594b4cca96b81648)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_594b4cca96b81648)]
    #[bench::space_run(args = (8usize), setup = setup_rust_594b4cca96b81648)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_594b4cca96b81648)]
    #[bench::alternating(args = (10usize), setup = setup_rust_594b4cca96b81648)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_594b4cca96b81648)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_594b4cca96b81648)]
    fn rust_594b4cca96b81648(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_594b4cca96b81648"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_594b4cca96b81648(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_594B4CCA96B81648,
        GROUP_NAME,
        "count_rust_0_2_axioo_1_594b4cca96b81648"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_594b4cca96b81648)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_594b4cca96b81648)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_594b4cca96b81648)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_594b4cca96b81648)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_594b4cca96b81648)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_594b4cca96b81648)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_594b4cca96b81648)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_594b4cca96b81648)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_594b4cca96b81648)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_594b4cca96b81648)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_594b4cca96b81648)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_594b4cca96b81648)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_594b4cca96b81648)]
    fn reference_594b4cca96b81648(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_594b4cca96b81648"
        );
        std::hint::black_box(result)
    }
    fn setup_native_66ae8e4c316da479(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_66AE8E4C316DA479,
        GROUP_NAME,
        "count_pcre_0_2_walton_primo_66ae8e4c316da479"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_66ae8e4c316da479)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_66ae8e4c316da479)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_66ae8e4c316da479)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_66ae8e4c316da479)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_66ae8e4c316da479)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_66ae8e4c316da479)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_66ae8e4c316da479)]
    #[bench::zero_run(args = (7usize), setup = setup_native_66ae8e4c316da479)]
    #[bench::space_run(args = (8usize), setup = setup_native_66ae8e4c316da479)]
    #[bench::newline_run(args = (9usize), setup = setup_native_66ae8e4c316da479)]
    #[bench::alternating(args = (10usize), setup = setup_native_66ae8e4c316da479)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_66ae8e4c316da479)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_66ae8e4c316da479)]
    fn native_66ae8e4c316da479(input: support::Input) -> usize {
        let result = native_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_66ae8e4c316da479"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_66ae8e4c316da479(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_66AE8E4C316DA479,
        GROUP_NAME,
        "count_rust_0_2_walton_primo_66ae8e4c316da479"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_66ae8e4c316da479)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_66ae8e4c316da479)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_66ae8e4c316da479)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_66ae8e4c316da479)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_66ae8e4c316da479)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_66ae8e4c316da479)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_66ae8e4c316da479)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_66ae8e4c316da479)]
    #[bench::space_run(args = (8usize), setup = setup_rust_66ae8e4c316da479)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_66ae8e4c316da479)]
    #[bench::alternating(args = (10usize), setup = setup_rust_66ae8e4c316da479)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_66ae8e4c316da479)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_66ae8e4c316da479)]
    fn rust_66ae8e4c316da479(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_66ae8e4c316da479"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_66ae8e4c316da479(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_66AE8E4C316DA479,
        GROUP_NAME,
        "count_rust_0_2_walton_primo_66ae8e4c316da479"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_66ae8e4c316da479)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_66ae8e4c316da479)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_66ae8e4c316da479)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_66ae8e4c316da479)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_66ae8e4c316da479)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_66ae8e4c316da479)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_66ae8e4c316da479)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_66ae8e4c316da479)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_66ae8e4c316da479)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_66ae8e4c316da479)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_66ae8e4c316da479)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_66ae8e4c316da479)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_66ae8e4c316da479)]
    fn reference_66ae8e4c316da479(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_66ae8e4c316da479"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d8dff7d25cb73300(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D8DFF7D25CB73300,
        GROUP_NAME,
        "count_pcre_0_2_polaroid_midc_d8dff7d25cb73300"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d8dff7d25cb73300)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d8dff7d25cb73300)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d8dff7d25cb73300)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d8dff7d25cb73300)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d8dff7d25cb73300)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d8dff7d25cb73300)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d8dff7d25cb73300)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d8dff7d25cb73300)]
    #[bench::space_run(args = (8usize), setup = setup_native_d8dff7d25cb73300)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d8dff7d25cb73300)]
    #[bench::alternating(args = (10usize), setup = setup_native_d8dff7d25cb73300)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d8dff7d25cb73300)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d8dff7d25cb73300)]
    fn native_d8dff7d25cb73300(input: support::Input) -> usize {
        let result = native_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d8dff7d25cb73300"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d8dff7d25cb73300(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D8DFF7D25CB73300,
        GROUP_NAME,
        "count_rust_0_2_polaroid_midc_d8dff7d25cb73300"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d8dff7d25cb73300)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d8dff7d25cb73300)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d8dff7d25cb73300)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d8dff7d25cb73300)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d8dff7d25cb73300)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d8dff7d25cb73300)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d8dff7d25cb73300)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d8dff7d25cb73300)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d8dff7d25cb73300)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d8dff7d25cb73300)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d8dff7d25cb73300)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d8dff7d25cb73300)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d8dff7d25cb73300)]
    fn rust_d8dff7d25cb73300(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d8dff7d25cb73300"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d8dff7d25cb73300(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D8DFF7D25CB73300,
        GROUP_NAME,
        "count_rust_0_2_polaroid_midc_d8dff7d25cb73300"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d8dff7d25cb73300)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d8dff7d25cb73300)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d8dff7d25cb73300)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d8dff7d25cb73300)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d8dff7d25cb73300)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d8dff7d25cb73300)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d8dff7d25cb73300)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d8dff7d25cb73300)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d8dff7d25cb73300)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d8dff7d25cb73300)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d8dff7d25cb73300)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d8dff7d25cb73300)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d8dff7d25cb73300)]
    fn reference_d8dff7d25cb73300(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d8dff7d25cb73300"
        );
        std::hint::black_box(result)
    }
    fn setup_native_2f3b7aa64f948fe9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_2F3B7AA64F948FE9,
        GROUP_NAME,
        "count_pcre_0_2_iball_andi_2f3b7aa64f948fe9"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_2f3b7aa64f948fe9)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_2f3b7aa64f948fe9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_2f3b7aa64f948fe9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_2f3b7aa64f948fe9)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_2f3b7aa64f948fe9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_2f3b7aa64f948fe9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_2f3b7aa64f948fe9)]
    #[bench::zero_run(args = (7usize), setup = setup_native_2f3b7aa64f948fe9)]
    #[bench::space_run(args = (8usize), setup = setup_native_2f3b7aa64f948fe9)]
    #[bench::newline_run(args = (9usize), setup = setup_native_2f3b7aa64f948fe9)]
    #[bench::alternating(args = (10usize), setup = setup_native_2f3b7aa64f948fe9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_2f3b7aa64f948fe9)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_2f3b7aa64f948fe9)]
    fn native_2f3b7aa64f948fe9(input: support::Input) -> usize {
        let result = native_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_2f3b7aa64f948fe9"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2f3b7aa64f948fe9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2F3B7AA64F948FE9,
        GROUP_NAME,
        "count_rust_0_2_iball_andi_2f3b7aa64f948fe9"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2f3b7aa64f948fe9)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2f3b7aa64f948fe9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2f3b7aa64f948fe9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2f3b7aa64f948fe9)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2f3b7aa64f948fe9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2f3b7aa64f948fe9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2f3b7aa64f948fe9)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2f3b7aa64f948fe9)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2f3b7aa64f948fe9)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2f3b7aa64f948fe9)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2f3b7aa64f948fe9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2f3b7aa64f948fe9)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2f3b7aa64f948fe9)]
    fn rust_2f3b7aa64f948fe9(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2f3b7aa64f948fe9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2f3b7aa64f948fe9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2F3B7AA64F948FE9,
        GROUP_NAME,
        "count_rust_0_2_iball_andi_2f3b7aa64f948fe9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2f3b7aa64f948fe9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2f3b7aa64f948fe9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2f3b7aa64f948fe9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2f3b7aa64f948fe9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2f3b7aa64f948fe9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2f3b7aa64f948fe9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2f3b7aa64f948fe9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2f3b7aa64f948fe9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2f3b7aa64f948fe9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2f3b7aa64f948fe9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2f3b7aa64f948fe9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2f3b7aa64f948fe9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2f3b7aa64f948fe9)]
    fn reference_2f3b7aa64f948fe9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2f3b7aa64f948fe9"
        );
        std::hint::black_box(result)
    }
    fn setup_native_8915a2cf967f556a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_8915A2CF967F556A,
        GROUP_NAME,
        "count_pcre_0_2_msi_primo_8915a2cf967f556a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_8915a2cf967f556a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_8915a2cf967f556a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_8915a2cf967f556a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_8915a2cf967f556a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_8915a2cf967f556a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_8915a2cf967f556a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_8915a2cf967f556a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_8915a2cf967f556a)]
    #[bench::space_run(args = (8usize), setup = setup_native_8915a2cf967f556a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_8915a2cf967f556a)]
    #[bench::alternating(args = (10usize), setup = setup_native_8915a2cf967f556a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_8915a2cf967f556a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_8915a2cf967f556a)]
    fn native_8915a2cf967f556a(input: support::Input) -> usize {
        let result = native_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_8915a2cf967f556a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8915a2cf967f556a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8915A2CF967F556A,
        GROUP_NAME,
        "count_rust_0_2_msi_primo_8915a2cf967f556a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8915a2cf967f556a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8915a2cf967f556a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8915a2cf967f556a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8915a2cf967f556a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8915a2cf967f556a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8915a2cf967f556a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8915a2cf967f556a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8915a2cf967f556a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8915a2cf967f556a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8915a2cf967f556a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8915a2cf967f556a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8915a2cf967f556a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8915a2cf967f556a)]
    fn rust_8915a2cf967f556a(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8915a2cf967f556a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8915a2cf967f556a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8915A2CF967F556A,
        GROUP_NAME,
        "count_rust_0_2_msi_primo_8915a2cf967f556a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8915a2cf967f556a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8915a2cf967f556a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8915a2cf967f556a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8915a2cf967f556a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8915a2cf967f556a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8915a2cf967f556a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8915a2cf967f556a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8915a2cf967f556a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8915a2cf967f556a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8915a2cf967f556a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8915a2cf967f556a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8915a2cf967f556a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8915a2cf967f556a)]
    fn reference_8915a2cf967f556a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8915a2cf967f556a"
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
                criterion::BenchmarkId::new(NATIVE_DDF0EB8D89B9DC2C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ddf0eb8d89b9dc2c(regime);
                    bencher.iter(|| native_ddf0eb8d89b9dc2c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DDF0EB8D89B9DC2C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ddf0eb8d89b9dc2c(regime);
                    bencher.iter(|| rust_ddf0eb8d89b9dc2c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DDF0EB8D89B9DC2C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ddf0eb8d89b9dc2c(regime);
                    bencher.iter(|| reference_ddf0eb8d89b9dc2c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E10C062CB5132088.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e10c062cb5132088(regime);
                    bencher.iter(|| native_e10c062cb5132088(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E10C062CB5132088.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e10c062cb5132088(regime);
                    bencher.iter(|| rust_e10c062cb5132088(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E10C062CB5132088.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e10c062cb5132088(regime);
                    bencher.iter(|| reference_e10c062cb5132088(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_FAE879C6662D481B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_fae879c6662d481b(regime);
                    bencher.iter(|| native_fae879c6662d481b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FAE879C6662D481B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_fae879c6662d481b(regime);
                    bencher.iter(|| rust_fae879c6662d481b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FAE879C6662D481B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_fae879c6662d481b(regime);
                    bencher.iter(|| reference_fae879c6662d481b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E529AFF29EC2CC37.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e529aff29ec2cc37(regime);
                    bencher.iter(|| native_e529aff29ec2cc37(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E529AFF29EC2CC37.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e529aff29ec2cc37(regime);
                    bencher.iter(|| rust_e529aff29ec2cc37(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E529AFF29EC2CC37.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e529aff29ec2cc37(regime);
                    bencher.iter(|| reference_e529aff29ec2cc37(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_66203BD9973B4502.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_66203bd9973b4502(regime);
                    bencher.iter(|| native_66203bd9973b4502(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_66203BD9973B4502.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_66203bd9973b4502(regime);
                    bencher.iter(|| rust_66203bd9973b4502(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_66203BD9973B4502.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_66203bd9973b4502(regime);
                    bencher.iter(|| reference_66203bd9973b4502(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_7613BEF8557F3518.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_7613bef8557f3518(regime);
                    bencher.iter(|| native_7613bef8557f3518(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7613BEF8557F3518.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7613bef8557f3518(regime);
                    bencher.iter(|| rust_7613bef8557f3518(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7613BEF8557F3518.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7613bef8557f3518(regime);
                    bencher.iter(|| reference_7613bef8557f3518(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_383734EC11920800.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_383734ec11920800(regime);
                    bencher.iter(|| native_383734ec11920800(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_383734EC11920800.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_383734ec11920800(regime);
                    bencher.iter(|| rust_383734ec11920800(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_383734EC11920800.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_383734ec11920800(regime);
                    bencher.iter(|| reference_383734ec11920800(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_18F836013AAD8F92.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_18f836013aad8f92(regime);
                    bencher.iter(|| native_18f836013aad8f92(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_18F836013AAD8F92.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_18f836013aad8f92(regime);
                    bencher.iter(|| rust_18f836013aad8f92(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_18F836013AAD8F92.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_18f836013aad8f92(regime);
                    bencher.iter(|| reference_18f836013aad8f92(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_5D4AEEBD8CAD466E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_5d4aeebd8cad466e(regime);
                    bencher.iter(|| native_5d4aeebd8cad466e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5D4AEEBD8CAD466E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5d4aeebd8cad466e(regime);
                    bencher.iter(|| rust_5d4aeebd8cad466e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5D4AEEBD8CAD466E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5d4aeebd8cad466e(regime);
                    bencher.iter(|| reference_5d4aeebd8cad466e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_5E917DBF513D2323.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_5e917dbf513d2323(regime);
                    bencher.iter(|| native_5e917dbf513d2323(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5E917DBF513D2323.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5e917dbf513d2323(regime);
                    bencher.iter(|| rust_5e917dbf513d2323(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5E917DBF513D2323.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5e917dbf513d2323(regime);
                    bencher.iter(|| reference_5e917dbf513d2323(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B670C31FF5EA44C8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b670c31ff5ea44c8(regime);
                    bencher.iter(|| native_b670c31ff5ea44c8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B670C31FF5EA44C8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b670c31ff5ea44c8(regime);
                    bencher.iter(|| rust_b670c31ff5ea44c8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B670C31FF5EA44C8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b670c31ff5ea44c8(regime);
                    bencher.iter(|| reference_b670c31ff5ea44c8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D2F99917B14FC557.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d2f99917b14fc557(regime);
                    bencher.iter(|| native_d2f99917b14fc557(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D2F99917B14FC557.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d2f99917b14fc557(regime);
                    bencher.iter(|| rust_d2f99917b14fc557(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D2F99917B14FC557.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d2f99917b14fc557(regime);
                    bencher.iter(|| reference_d2f99917b14fc557(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D4D4AA2059F3CEDE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d4d4aa2059f3cede(regime);
                    bencher.iter(|| native_d4d4aa2059f3cede(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D4D4AA2059F3CEDE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d4d4aa2059f3cede(regime);
                    bencher.iter(|| rust_d4d4aa2059f3cede(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D4D4AA2059F3CEDE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d4d4aa2059f3cede(regime);
                    bencher.iter(|| reference_d4d4aa2059f3cede(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_DDE61C021FECBDB0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_dde61c021fecbdb0(regime);
                    bencher.iter(|| native_dde61c021fecbdb0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DDE61C021FECBDB0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_dde61c021fecbdb0(regime);
                    bencher.iter(|| rust_dde61c021fecbdb0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DDE61C021FECBDB0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_dde61c021fecbdb0(regime);
                    bencher.iter(|| reference_dde61c021fecbdb0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E75E5A37611D7B40.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e75e5a37611d7b40(regime);
                    bencher.iter(|| native_e75e5a37611d7b40(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E75E5A37611D7B40.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e75e5a37611d7b40(regime);
                    bencher.iter(|| rust_e75e5a37611d7b40(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E75E5A37611D7B40.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e75e5a37611d7b40(regime);
                    bencher.iter(|| reference_e75e5a37611d7b40(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_696D64329D32934E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_696d64329d32934e(regime);
                    bencher.iter(|| native_696d64329d32934e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_696D64329D32934E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_696d64329d32934e(regime);
                    bencher.iter(|| rust_696d64329d32934e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_696D64329D32934E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_696d64329d32934e(regime);
                    bencher.iter(|| reference_696d64329d32934e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0B79EF5726071283.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0b79ef5726071283(regime);
                    bencher.iter(|| rust_0b79ef5726071283(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0B79EF5726071283.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0b79ef5726071283(regime);
                    bencher.iter(|| reference_0b79ef5726071283(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DDDB5DA6F02A0A04.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_dddb5da6f02a0a04(regime);
                    bencher.iter(|| rust_dddb5da6f02a0a04(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DDDB5DA6F02A0A04.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_dddb5da6f02a0a04(regime);
                    bencher.iter(|| reference_dddb5da6f02a0a04(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_265AAFED9F8B4156.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_265aafed9f8b4156(regime);
                    bencher.iter(|| native_265aafed9f8b4156(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_265AAFED9F8B4156.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_265aafed9f8b4156(regime);
                    bencher.iter(|| rust_265aafed9f8b4156(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_265AAFED9F8B4156.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_265aafed9f8b4156(regime);
                    bencher.iter(|| reference_265aafed9f8b4156(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_09E5FAB89EA77CA7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_09e5fab89ea77ca7(regime);
                    bencher.iter(|| native_09e5fab89ea77ca7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_09E5FAB89EA77CA7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_09e5fab89ea77ca7(regime);
                    bencher.iter(|| rust_09e5fab89ea77ca7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_09E5FAB89EA77CA7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_09e5fab89ea77ca7(regime);
                    bencher.iter(|| reference_09e5fab89ea77ca7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_06F4892019463AB3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_06f4892019463ab3(regime);
                    bencher.iter(|| native_06f4892019463ab3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_06F4892019463AB3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_06f4892019463ab3(regime);
                    bencher.iter(|| rust_06f4892019463ab3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_06F4892019463AB3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_06f4892019463ab3(regime);
                    bencher.iter(|| reference_06f4892019463ab3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_2537F89414A14C1C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_2537f89414a14c1c(regime);
                    bencher.iter(|| native_2537f89414a14c1c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2537F89414A14C1C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2537f89414a14c1c(regime);
                    bencher.iter(|| rust_2537f89414a14c1c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2537F89414A14C1C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2537f89414a14c1c(regime);
                    bencher.iter(|| reference_2537f89414a14c1c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_DBAA2116DD60A8B5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_dbaa2116dd60a8b5(regime);
                    bencher.iter(|| native_dbaa2116dd60a8b5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DBAA2116DD60A8B5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_dbaa2116dd60a8b5(regime);
                    bencher.iter(|| rust_dbaa2116dd60a8b5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DBAA2116DD60A8B5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_dbaa2116dd60a8b5(regime);
                    bencher.iter(|| reference_dbaa2116dd60a8b5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_EDADBB527096AD40.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_edadbb527096ad40(regime);
                    bencher.iter(|| native_edadbb527096ad40(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_EDADBB527096AD40.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_edadbb527096ad40(regime);
                    bencher.iter(|| rust_edadbb527096ad40(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_EDADBB527096AD40.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_edadbb527096ad40(regime);
                    bencher.iter(|| reference_edadbb527096ad40(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_71C1FEBC931FA286.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_71c1febc931fa286(regime);
                    bencher.iter(|| native_71c1febc931fa286(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_71C1FEBC931FA286.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_71c1febc931fa286(regime);
                    bencher.iter(|| rust_71c1febc931fa286(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_71C1FEBC931FA286.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_71c1febc931fa286(regime);
                    bencher.iter(|| reference_71c1febc931fa286(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_08042544C2E0A29F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_08042544c2e0a29f(regime);
                    bencher.iter(|| native_08042544c2e0a29f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_08042544C2E0A29F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_08042544c2e0a29f(regime);
                    bencher.iter(|| rust_08042544c2e0a29f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_08042544C2E0A29F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_08042544c2e0a29f(regime);
                    bencher.iter(|| reference_08042544c2e0a29f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_5773B5DD06B4A701.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_5773b5dd06b4a701(regime);
                    bencher.iter(|| native_5773b5dd06b4a701(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5773B5DD06B4A701.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5773b5dd06b4a701(regime);
                    bencher.iter(|| rust_5773b5dd06b4a701(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5773B5DD06B4A701.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5773b5dd06b4a701(regime);
                    bencher.iter(|| reference_5773b5dd06b4a701(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_594B4CCA96B81648.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_594b4cca96b81648(regime);
                    bencher.iter(|| native_594b4cca96b81648(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_594B4CCA96B81648.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_594b4cca96b81648(regime);
                    bencher.iter(|| rust_594b4cca96b81648(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_594B4CCA96B81648.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_594b4cca96b81648(regime);
                    bencher.iter(|| reference_594b4cca96b81648(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_66AE8E4C316DA479.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_66ae8e4c316da479(regime);
                    bencher.iter(|| native_66ae8e4c316da479(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_66AE8E4C316DA479.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_66ae8e4c316da479(regime);
                    bencher.iter(|| rust_66ae8e4c316da479(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_66AE8E4C316DA479.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_66ae8e4c316da479(regime);
                    bencher.iter(|| reference_66ae8e4c316da479(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D8DFF7D25CB73300.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d8dff7d25cb73300(regime);
                    bencher.iter(|| native_d8dff7d25cb73300(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D8DFF7D25CB73300.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d8dff7d25cb73300(regime);
                    bencher.iter(|| rust_d8dff7d25cb73300(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D8DFF7D25CB73300.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d8dff7d25cb73300(regime);
                    bencher.iter(|| reference_d8dff7d25cb73300(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_2F3B7AA64F948FE9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_2f3b7aa64f948fe9(regime);
                    bencher.iter(|| native_2f3b7aa64f948fe9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2F3B7AA64F948FE9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2f3b7aa64f948fe9(regime);
                    bencher.iter(|| rust_2f3b7aa64f948fe9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2F3B7AA64F948FE9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2f3b7aa64f948fe9(regime);
                    bencher.iter(|| reference_2f3b7aa64f948fe9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_8915A2CF967F556A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_8915a2cf967f556a(regime);
                    bencher.iter(|| native_8915a2cf967f556a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8915A2CF967F556A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8915a2cf967f556a(regime);
                    bencher.iter(|| rust_8915a2cf967f556a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8915A2CF967F556A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8915a2cf967f556a(regime);
                    bencher.iter(|| reference_8915a2cf967f556a(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_DDF0EB8D89B9DC2C , RUST_DDF0EB8D89B9DC2C , REFERENCE_DDF0EB8D89B9DC2C , NATIVE_E10C062CB5132088 , RUST_E10C062CB5132088 , REFERENCE_E10C062CB5132088 , NATIVE_FAE879C6662D481B , RUST_FAE879C6662D481B , REFERENCE_FAE879C6662D481B , NATIVE_E529AFF29EC2CC37 , RUST_E529AFF29EC2CC37 , REFERENCE_E529AFF29EC2CC37 , NATIVE_66203BD9973B4502 , RUST_66203BD9973B4502 , REFERENCE_66203BD9973B4502 , NATIVE_7613BEF8557F3518 , RUST_7613BEF8557F3518 , REFERENCE_7613BEF8557F3518 , NATIVE_383734EC11920800 , RUST_383734EC11920800 , REFERENCE_383734EC11920800 , NATIVE_18F836013AAD8F92 , RUST_18F836013AAD8F92 , REFERENCE_18F836013AAD8F92 , NATIVE_5D4AEEBD8CAD466E , RUST_5D4AEEBD8CAD466E , REFERENCE_5D4AEEBD8CAD466E , NATIVE_5E917DBF513D2323 , RUST_5E917DBF513D2323 , REFERENCE_5E917DBF513D2323 , NATIVE_B670C31FF5EA44C8 , RUST_B670C31FF5EA44C8 , REFERENCE_B670C31FF5EA44C8 , NATIVE_D2F99917B14FC557 , RUST_D2F99917B14FC557 , REFERENCE_D2F99917B14FC557 , NATIVE_D4D4AA2059F3CEDE , RUST_D4D4AA2059F3CEDE , REFERENCE_D4D4AA2059F3CEDE , NATIVE_DDE61C021FECBDB0 , RUST_DDE61C021FECBDB0 , REFERENCE_DDE61C021FECBDB0 , NATIVE_E75E5A37611D7B40 , RUST_E75E5A37611D7B40 , REFERENCE_E75E5A37611D7B40 , NATIVE_696D64329D32934E , RUST_696D64329D32934E , REFERENCE_696D64329D32934E , RUST_0B79EF5726071283 , REFERENCE_0B79EF5726071283 , RUST_DDDB5DA6F02A0A04 , REFERENCE_DDDB5DA6F02A0A04 , NATIVE_265AAFED9F8B4156 , RUST_265AAFED9F8B4156 , REFERENCE_265AAFED9F8B4156 , NATIVE_09E5FAB89EA77CA7 , RUST_09E5FAB89EA77CA7 , REFERENCE_09E5FAB89EA77CA7 , NATIVE_06F4892019463AB3 , RUST_06F4892019463AB3 , REFERENCE_06F4892019463AB3 , NATIVE_2537F89414A14C1C , RUST_2537F89414A14C1C , REFERENCE_2537F89414A14C1C , NATIVE_DBAA2116DD60A8B5 , RUST_DBAA2116DD60A8B5 , REFERENCE_DBAA2116DD60A8B5 , NATIVE_EDADBB527096AD40 , RUST_EDADBB527096AD40 , REFERENCE_EDADBB527096AD40 , NATIVE_71C1FEBC931FA286 , RUST_71C1FEBC931FA286 , REFERENCE_71C1FEBC931FA286 , NATIVE_08042544C2E0A29F , RUST_08042544C2E0A29F , REFERENCE_08042544C2E0A29F , NATIVE_5773B5DD06B4A701 , RUST_5773B5DD06B4A701 , REFERENCE_5773B5DD06B4A701 , NATIVE_594B4CCA96B81648 , RUST_594B4CCA96B81648 , REFERENCE_594B4CCA96B81648 , NATIVE_66AE8E4C316DA479 , RUST_66AE8E4C316DA479 , REFERENCE_66AE8E4C316DA479 , NATIVE_D8DFF7D25CB73300 , RUST_D8DFF7D25CB73300 , REFERENCE_D8DFF7D25CB73300 , NATIVE_2F3B7AA64F948FE9 , RUST_2F3B7AA64F948FE9 , REFERENCE_2F3B7AA64F948FE9 , NATIVE_8915A2CF967F556A , RUST_8915A2CF967F556A , REFERENCE_8915A2CF967F556A] , } , } ,);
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
