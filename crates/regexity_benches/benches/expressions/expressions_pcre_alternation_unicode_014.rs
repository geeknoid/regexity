//! Count workloads for related pcre expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_pcre_alternation_unicode_014";
regexity::regex!(
    Native0,
    "; {0,2}(V(?:100|700|800)[^;/]*)(?: Build|\\) AppleWebKit)",
    dialect = Pcre
);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(
    Rust0,
    "; {0,2}(V(?:100|700|800)[^;/]*)(?: Build|\\) AppleWebKit)",
    dialect = Rust
);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(
    Native1,
    "; {0,2}(Xperia (?:A8|Arc|Acro|Active|Live with Walkman|Mini|Neo|Play|Pro|Ray|X\\d+)[^;/]{0,50}) Build",
    dialect = Pcre
);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(
    Rust1,
    "; {0,2}(Xperia (?:A8|Arc|Acro|Active|Live with Walkman|Mini|Neo|Play|Pro|Ray|X\\d+)[^;/]{0,50}) Build",
    dialect = Rust
);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(
    Native2,
    "; {0,2}((?:MP[DQ]C|MPG\\d{1,4}|MP\\d{3,4}|MID(?:(?:10[234]|114|43|7[247]|8[24]|7)C|8[01]1))[^;/]*)(?: Build|\\) AppleWebKit)",
    dialect = Pcre
);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(
    Rust2,
    "; {0,2}((?:MP[DQ]C|MPG\\d{1,4}|MP\\d{3,4}|MID(?:(?:10[234]|114|43|7[247]|8[24]|7)C|8[01]1))[^;/]*)(?: Build|\\) AppleWebKit)",
    dialect = Rust
);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(
    Native3,
    "; {0,2}((?:HUAWEI[ _]?|Huawei[ _]|)Ascend[ _])([^;/]{1,100}) Build",
    dialect = Pcre
);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(
    Rust3,
    "; {0,2}((?:HUAWEI[ _]?|Huawei[ _]|)Ascend[ _])([^;/]{1,100}) Build",
    dialect = Rust
);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(
    Native4,
    "; {0,2}((?:BLU|Blu)[ _\\-])([^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
    dialect = Pcre
);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(
    Rust4,
    "; {0,2}((?:BLU|Blu)[ _\\-])([^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
    dialect = Rust
);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(
    Native5,
    "; {0,2}((?:SMB|smb)[^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
    dialect = Pcre
);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(
    Rust5,
    "; {0,2}((?:SMB|smb)[^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
    dialect = Rust
);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(
    Native6,
    "; {0,2}((?:CIUS|cius)[^;/]*)(?: Build|\\) AppleWebKit)",
    dialect = Pcre
);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(
    Rust6,
    "; {0,2}((?:CIUS|cius)[^;/]*)(?: Build|\\) AppleWebKit)",
    dialect = Rust
);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(
    Native7,
    "; {0,2}((?:HUAWEI|Huawei)[ _\\-]?)((?:G700-|MT-)[^;/]{1,100}) Build",
    dialect = Pcre
);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(
    Rust7,
    "; {0,2}((?:HUAWEI|Huawei)[ _\\-]?)((?:G700-|MT-)[^;/]{1,100}) Build",
    dialect = Rust
);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(
    Native8,
    "; {0,2}((?:HUAWEI|Huawei)[ _\\-]?)([^;/]{1,100}) Build",
    dialect = Pcre
);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(
    Rust8,
    "; {0,2}((?:HUAWEI|Huawei)[ _\\-]?)([^;/]{1,100}) Build",
    dialect = Rust
);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(
    Native9,
    "; {0,2}((?:B-Tab|B-TAB) ?\\d[^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
    dialect = Pcre
);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(
    Rust9,
    "; {0,2}((?:B-Tab|B-TAB) ?\\d[^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
    dialect = Rust
);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(
    Native10,
    "; {0,2}((?:FINE|Fine)\\d[^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
    dialect = Pcre
);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(
    Rust10,
    "; {0,2}((?:FINE|Fine)\\d[^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
    dialect = Rust
);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(
    Native11,
    "; {0,2}((?:EV|KM)-S\\d+[A-Z]?)(?: Build|\\) AppleWebKit)",
    dialect = Pcre
);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(
    Rust11,
    "; {0,2}((?:EV|KM)-S\\d+[A-Z]?)(?: Build|\\) AppleWebKit)",
    dialect = Rust
);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(
    Native12,
    "; {0,2}((?:ViewPad|ViewPhone|VSD)[^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
    dialect = Pcre
);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(
    Rust12,
    "; {0,2}((?:ViewPad|ViewPhone|VSD)[^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
    dialect = Rust
);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(
    Native13,
    "; {0,2}((?:Aquila|Clanga|Rapax)[^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
    dialect = Pcre
);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(
    Rust13,
    "; {0,2}((?:Aquila|Clanga|Rapax)[^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
    dialect = Rust
);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(
    Native14,
    "; {0,2}((?:TAB-PLAYTAB|TAB-PROTAB|PROTAB|PlayTabPro|Mobii[ _\\-]|TAB-P)[^;/]*)(?: Build|\\) AppleWebKit)",
    dialect = Pcre
);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(
    Rust14,
    "; {0,2}((?:TAB-PLAYTAB|TAB-PROTAB|PROTAB|PlayTabPro|Mobii[ _\\-]|TAB-P)[^;/]*)(?: Build|\\) AppleWebKit)",
    dialect = Rust
);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(
    Native15,
    "; {0,2}((?:SCH|SGH|SHV|SHW|SPH|SC|SM)\\-[A-Za-z0-9 ]{1,50})(/?[^ ]*|) Build",
    dialect = Pcre
);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(
    Rust15,
    "; {0,2}((?:SCH|SGH|SHV|SHW|SPH|SC|SM)\\-[A-Za-z0-9 ]{1,50})(/?[^ ]*|) Build",
    dialect = Rust
);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(
    Native16,
    "; {0,2}([A-Z]{2,4})(M\\d{3,}[A-Z]{2})([^;\\)\\/]*)(?: Build|[;\\)])",
    dialect = Pcre
);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(
    Rust16,
    "; {0,2}([A-Z]{2,4})(M\\d{3,}[A-Z]{2})([^;\\)\\/]*)(?: Build|[;\\)])",
    dialect = Rust
);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(
    Native17,
    "; {0,2}([^;]{1,200}) Build/(HONOR|Honor)",
    dialect = Pcre
);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(
    Rust17,
    "; {0,2}([^;]{1,200}) Build/(HONOR|Honor)",
    dialect = Rust
);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(
    Native18,
    "; {0,2}([^;/]{1,100}) Build[/ ]Huawei(MT1-U06|[A-Z]{1,50}\\d+[^\\);]{1,50})\\)",
    dialect = Pcre
);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(
    Rust18,
    "; {0,2}([^;/]{1,100}) Build[/ ]Huawei(MT1-U06|[A-Z]{1,50}\\d+[^\\);]{1,50})\\)",
    dialect = Rust
);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(
    Native19,
    "; {0,2}([^;]{1,200}) Build/(?:Huawei|HUAWEI)",
    dialect = Pcre
);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(
    Rust19,
    "; {0,2}([^;]{1,200}) Build/(?:Huawei|HUAWEI)",
    dialect = Rust
);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(
    Native20,
    "; {0,2}([^;/]{0,50})Coolpad[ _]([^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
    dialect = Pcre
);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(
    Rust20,
    "; {0,2}([^;/]{0,50})Coolpad[ _]([^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
    dialect = Rust
);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(
    Native21,
    "; {0,2}(Sprint )(.{1,200}?) {0,2}(?:Build|[;/])",
    dialect = Pcre
);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(
    Rust21,
    "; {0,2}(Sprint )(.{1,200}?) {0,2}(?:Build|[;/])",
    dialect = Rust
);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(
    Native22,
    "; {0,2}(ViewSonic-)([^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
    dialect = Pcre
);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(
    Rust22,
    "; {0,2}(ViewSonic-)([^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
    dialect = Rust
);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(
    Native23,
    "; {0,2}(MODECOM )([^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
    dialect = Pcre
);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(
    Rust23,
    "; {0,2}(MODECOM )([^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
    dialect = Rust
);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(
    Native24,
    "; ?(NEC-)(.{0,200}?)(?: Build|\\) AppleWebKit)",
    dialect = Pcre
);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(
    Rust24,
    "; ?(NEC-)(.{0,200}?)(?: Build|\\) AppleWebKit)",
    dialect = Rust
);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(
    Native25,
    "; {0,2}(moto)(.{0,50})(?: Build|\\) AppleWebKit)",
    dialect = Pcre
);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(
    Rust25,
    "; {0,2}(moto)(.{0,50})(?: Build|\\) AppleWebKit)",
    dialect = Rust
);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(
    Native26,
    "; {0,2}(BlackBird)[ _](I8.{0,200}?)(?: Build|\\) AppleWebKit)",
    dialect = Pcre
);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(
    Rust26,
    "; {0,2}(BlackBird)[ _](I8.{0,200}?)(?: Build|\\) AppleWebKit)",
    dialect = Rust
);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(
    Native27,
    "; {0,2}(POMP)[ _\\-](.{1,200}?) {0,2}(?:Build|[;/\\)])",
    dialect = Pcre
);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(
    Rust27,
    "; {0,2}(POMP)[ _\\-](.{1,200}?) {0,2}(?:Build|[;/\\)])",
    dialect = Rust
);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(
    Native28,
    "; {0,2}(Videocon)[ _\\-]([^;/]{1,100}?) {0,2}(?:Build|;)",
    dialect = Pcre
);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(
    Rust28,
    "; {0,2}(Videocon)[ _\\-]([^;/]{1,100}?) {0,2}(?:Build|;)",
    dialect = Rust
);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(
    Native29,
    "; {0,2}(I-Buddy)[ _]([^;/]{1,100}?) {0,2}(?:Build|;)",
    dialect = Pcre
);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(
    Rust29,
    "; {0,2}(I-Buddy)[ _]([^;/]{1,100}?) {0,2}(?:Build|;)",
    dialect = Rust
);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(
    Native30,
    "; {0,2}(Gionee)[ _\\-]([^;/]{1,100}?)(?:/[^;/]{1,100}|)(?: Build|\\) AppleWebKit)",
    dialect = Pcre
);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(
    Rust30,
    "; {0,2}(Gionee)[ _\\-]([^;/]{1,100}?)(?:/[^;/]{1,100}|)(?: Build|\\) AppleWebKit)",
    dialect = Rust
);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(
    Native31,
    "; {0,2}(JXD)[ _\\-]([^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
    dialect = Pcre
);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(
    Rust31,
    "; {0,2}(JXD)[ _\\-]([^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
    dialect = Rust
);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 4100usize,
        id: "abad84eaf03c74a8",
        pattern: "; {0,2}(V(?:100|700|800)[^;/]*)(?: Build|\\) AppleWebKit)",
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
        index: 4109usize,
        id: "37a42c341076a84f",
        pattern: "; {0,2}(Xperia (?:A8|Arc|Acro|Active|Live with Walkman|Mini|Neo|Play|Pro|Ray|X\\d+)[^;/]{0,50}) Build",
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
        index: 3792usize,
        id: "b8d39269b78c1b31",
        pattern: "; {0,2}((?:MP[DQ]C|MPG\\d{1,4}|MP\\d{3,4}|MID(?:(?:10[234]|114|43|7[247]|8[24]|7)C|8[01]1))[^;/]*)(?: Build|\\) AppleWebKit)",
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
        index: 3788usize,
        id: "ba41a7430bb7c90a",
        pattern: "; {0,2}((?:HUAWEI[ _]?|Huawei[ _]|)Ascend[ _])([^;/]{1,100}) Build",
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
        index: 3782usize,
        id: "55ce5995d56e296c",
        pattern: "; {0,2}((?:BLU|Blu)[ _\\-])([^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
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
        index: 3797usize,
        id: "1a7d49b450621ce9",
        pattern: "; {0,2}((?:SMB|smb)[^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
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
        index: 3783usize,
        id: "5a814d294d194510",
        pattern: "; {0,2}((?:CIUS|cius)[^;/]*)(?: Build|\\) AppleWebKit)",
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
        index: 3790usize,
        id: "a258133d3c9920c0",
        pattern: "; {0,2}((?:HUAWEI|Huawei)[ _\\-]?)((?:G700-|MT-)[^;/]{1,100}) Build",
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
        index: 3791usize,
        id: "f4531c80169bbcd7",
        pattern: "; {0,2}((?:HUAWEI|Huawei)[ _\\-]?)([^;/]{1,100}) Build",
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
        index: 3781usize,
        id: "3bdf4ac3c30ce03e",
        pattern: "; {0,2}((?:B-Tab|B-TAB) ?\\d[^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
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
        index: 3786usize,
        id: "4a822c504019e015",
        pattern: "; {0,2}((?:FINE|Fine)\\d[^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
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
        index: 3785usize,
        id: "3ff5648c7727bd17",
        pattern: "; {0,2}((?:EV|KM)-S\\d+[A-Z]?)(?: Build|\\) AppleWebKit)",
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
        index: 3799usize,
        id: "492c4f0e84869bb9",
        pattern: "; {0,2}((?:ViewPad|ViewPhone|VSD)[^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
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
        index: 3780usize,
        id: "6827bc26a05d4dee",
        pattern: "; {0,2}((?:Aquila|Clanga|Rapax)[^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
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
        index: 3798usize,
        id: "dd0d4279b00fc1af",
        pattern: "; {0,2}((?:TAB-PLAYTAB|TAB-PROTAB|PROTAB|PlayTabPro|Mobii[ _\\-]|TAB-P)[^;/]*)(?: Build|\\) AppleWebKit)",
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
        index: 3794usize,
        id: "41c38d8c2652d341",
        pattern: "; {0,2}((?:SCH|SGH|SHV|SHW|SPH|SC|SM)\\-[A-Za-z0-9 ]{1,50})(/?[^ ]*|) Build",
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
        index: 4117usize,
        id: "b5f3a7df7f1398cc",
        pattern: "; {0,2}([A-Z]{2,4})(M\\d{3,}[A-Z]{2})([^;\\)\\/]*)(?: Build|[;\\)])",
        engine: "UAParser regex (PCRE-compatible)",
        url: "https://github.com/ua-parser/uap-core/blob/73e7340c3ed8055051607b296bf46ead7aa5f19e/regexes.yaml",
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
        index: 4129usize,
        id: "25582c5f37493e9b",
        pattern: "; {0,2}([^;]{1,200}) Build/(HONOR|Honor)",
        engine: "UAParser regex (PCRE-compatible)",
        url: "https://github.com/ua-parser/uap-core/blob/73e7340c3ed8055051607b296bf46ead7aa5f19e/regexes.yaml",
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
        index: 4126usize,
        id: "eb4830fc01c0333a",
        pattern: "; {0,2}([^;/]{1,100}) Build[/ ]Huawei(MT1-U06|[A-Z]{1,50}\\d+[^\\);]{1,50})\\)",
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
        index: 4128usize,
        id: "04086235ca2c8b24",
        pattern: "; {0,2}([^;]{1,200}) Build/(?:Huawei|HUAWEI)",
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
        index: 4125usize,
        id: "23d8372ca00f1fea",
        pattern: "; {0,2}([^;/]{0,50})Coolpad[ _]([^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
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
        index: 4070usize,
        id: "a5b3b6efa074c69e",
        pattern: "; {0,2}(Sprint )(.{1,200}?) {0,2}(?:Build|[;/])",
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
        index: 4102usize,
        id: "431f006042a6d1da",
        pattern: "; {0,2}(ViewSonic-)([^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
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
        index: 4000usize,
        id: "80111b5b8c7b8350",
        pattern: "; {0,2}(MODECOM )([^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
        engine: "UAParser regex (PCRE-compatible)",
        url: "https://github.com/ua-parser/uap-core/blob/73e7340c3ed8055051607b296bf46ead7aa5f19e/regexes.yaml",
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
        index: 3763usize,
        id: "d8fc8e5ada4c943c",
        pattern: "; ?(NEC-)(.{0,200}?)(?: Build|\\) AppleWebKit)",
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
        index: 4142usize,
        id: "2f6224bfad0c3213",
        pattern: "; {0,2}(moto)(.{0,50})(?: Build|\\) AppleWebKit)",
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
        index: 3900usize,
        id: "9613000c269f2b4a",
        pattern: "; {0,2}(BlackBird)[ _](I8.{0,200}?)(?: Build|\\) AppleWebKit)",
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
        index: 4035usize,
        id: "61aa19bb140d9d6f",
        pattern: "; {0,2}(POMP)[ _\\-](.{1,200}?) {0,2}(?:Build|[;/\\)])",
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
        index: 4101usize,
        id: "ccb2a1d8cbd7fa75",
        pattern: "; {0,2}(Videocon)[ _\\-]([^;/]{1,100}?) {0,2}(?:Build|;)",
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
        index: 3946usize,
        id: "f66fed53e24aab29",
        pattern: "; {0,2}(I-Buddy)[ _]([^;/]{1,100}?) {0,2}(?:Build|;)",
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
        index: 3937usize,
        id: "bf54e0ca176eefc0",
        pattern: "; {0,2}(Gionee)[ _\\-]([^;/]{1,100}?)(?:/[^;/]{1,100}|)(?: Build|\\) AppleWebKit)",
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
        index: 3980usize,
        id: "0ab19f3fd85efe8c",
        pattern: "; {0,2}(JXD)[ _\\-]([^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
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
    fn setup_native_abad84eaf03c74a8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_ABAD84EAF03C74A8,
        GROUP_NAME,
        "count_pcre_0_2_v_100_abad84eaf03c74a8"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_abad84eaf03c74a8)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_abad84eaf03c74a8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_abad84eaf03c74a8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_abad84eaf03c74a8)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_abad84eaf03c74a8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_abad84eaf03c74a8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_abad84eaf03c74a8)]
    #[bench::zero_run(args = (7usize), setup = setup_native_abad84eaf03c74a8)]
    #[bench::space_run(args = (8usize), setup = setup_native_abad84eaf03c74a8)]
    #[bench::newline_run(args = (9usize), setup = setup_native_abad84eaf03c74a8)]
    #[bench::alternating(args = (10usize), setup = setup_native_abad84eaf03c74a8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_abad84eaf03c74a8)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_abad84eaf03c74a8)]
    fn native_abad84eaf03c74a8(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_abad84eaf03c74a8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_abad84eaf03c74a8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_ABAD84EAF03C74A8,
        GROUP_NAME,
        "count_rust_0_2_v_100_abad84eaf03c74a8"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_abad84eaf03c74a8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_abad84eaf03c74a8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_abad84eaf03c74a8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_abad84eaf03c74a8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_abad84eaf03c74a8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_abad84eaf03c74a8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_abad84eaf03c74a8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_abad84eaf03c74a8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_abad84eaf03c74a8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_abad84eaf03c74a8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_abad84eaf03c74a8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_abad84eaf03c74a8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_abad84eaf03c74a8)]
    fn rust_abad84eaf03c74a8(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_abad84eaf03c74a8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_abad84eaf03c74a8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_ABAD84EAF03C74A8,
        GROUP_NAME,
        "count_rust_0_2_v_100_abad84eaf03c74a8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_abad84eaf03c74a8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_abad84eaf03c74a8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_abad84eaf03c74a8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_abad84eaf03c74a8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_abad84eaf03c74a8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_abad84eaf03c74a8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_abad84eaf03c74a8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_abad84eaf03c74a8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_abad84eaf03c74a8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_abad84eaf03c74a8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_abad84eaf03c74a8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_abad84eaf03c74a8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_abad84eaf03c74a8)]
    fn reference_abad84eaf03c74a8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_abad84eaf03c74a8"
        );
        std::hint::black_box(result)
    }
    fn setup_native_37a42c341076a84f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_37A42C341076A84F,
        GROUP_NAME,
        "count_pcre_0_2_xperia_a8_37a42c341076a84f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_37a42c341076a84f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_37a42c341076a84f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_37a42c341076a84f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_37a42c341076a84f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_37a42c341076a84f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_37a42c341076a84f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_37a42c341076a84f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_37a42c341076a84f)]
    #[bench::space_run(args = (8usize), setup = setup_native_37a42c341076a84f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_37a42c341076a84f)]
    #[bench::alternating(args = (10usize), setup = setup_native_37a42c341076a84f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_37a42c341076a84f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_37a42c341076a84f)]
    fn native_37a42c341076a84f(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_37a42c341076a84f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_37a42c341076a84f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_37A42C341076A84F,
        GROUP_NAME,
        "count_rust_0_2_xperia_a8_37a42c341076a84f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_37a42c341076a84f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_37a42c341076a84f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_37a42c341076a84f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_37a42c341076a84f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_37a42c341076a84f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_37a42c341076a84f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_37a42c341076a84f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_37a42c341076a84f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_37a42c341076a84f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_37a42c341076a84f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_37a42c341076a84f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_37a42c341076a84f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_37a42c341076a84f)]
    fn rust_37a42c341076a84f(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_37a42c341076a84f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_37a42c341076a84f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_37A42C341076A84F,
        GROUP_NAME,
        "count_rust_0_2_xperia_a8_37a42c341076a84f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_37a42c341076a84f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_37a42c341076a84f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_37a42c341076a84f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_37a42c341076a84f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_37a42c341076a84f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_37a42c341076a84f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_37a42c341076a84f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_37a42c341076a84f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_37a42c341076a84f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_37a42c341076a84f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_37a42c341076a84f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_37a42c341076a84f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_37a42c341076a84f)]
    fn reference_37a42c341076a84f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_37a42c341076a84f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b8d39269b78c1b31(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B8D39269B78C1B31,
        GROUP_NAME,
        "count_pcre_0_2_mp_dq_b8d39269b78c1b31"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b8d39269b78c1b31)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b8d39269b78c1b31)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b8d39269b78c1b31)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b8d39269b78c1b31)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b8d39269b78c1b31)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b8d39269b78c1b31)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b8d39269b78c1b31)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b8d39269b78c1b31)]
    #[bench::space_run(args = (8usize), setup = setup_native_b8d39269b78c1b31)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b8d39269b78c1b31)]
    #[bench::alternating(args = (10usize), setup = setup_native_b8d39269b78c1b31)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b8d39269b78c1b31)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b8d39269b78c1b31)]
    fn native_b8d39269b78c1b31(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b8d39269b78c1b31"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b8d39269b78c1b31(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B8D39269B78C1B31,
        GROUP_NAME,
        "count_rust_0_2_mp_dq_b8d39269b78c1b31"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b8d39269b78c1b31)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b8d39269b78c1b31)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b8d39269b78c1b31)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b8d39269b78c1b31)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b8d39269b78c1b31)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b8d39269b78c1b31)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b8d39269b78c1b31)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b8d39269b78c1b31)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b8d39269b78c1b31)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b8d39269b78c1b31)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b8d39269b78c1b31)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b8d39269b78c1b31)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b8d39269b78c1b31)]
    fn rust_b8d39269b78c1b31(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b8d39269b78c1b31"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b8d39269b78c1b31(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B8D39269B78C1B31,
        GROUP_NAME,
        "count_rust_0_2_mp_dq_b8d39269b78c1b31"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b8d39269b78c1b31)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b8d39269b78c1b31)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b8d39269b78c1b31)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b8d39269b78c1b31)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b8d39269b78c1b31)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b8d39269b78c1b31)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b8d39269b78c1b31)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b8d39269b78c1b31)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b8d39269b78c1b31)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b8d39269b78c1b31)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b8d39269b78c1b31)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b8d39269b78c1b31)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b8d39269b78c1b31)]
    fn reference_b8d39269b78c1b31(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b8d39269b78c1b31"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ba41a7430bb7c90a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_BA41A7430BB7C90A,
        GROUP_NAME,
        "count_pcre_0_2_huawei_huawei_ba41a7430bb7c90a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ba41a7430bb7c90a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ba41a7430bb7c90a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ba41a7430bb7c90a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ba41a7430bb7c90a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ba41a7430bb7c90a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ba41a7430bb7c90a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ba41a7430bb7c90a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ba41a7430bb7c90a)]
    #[bench::space_run(args = (8usize), setup = setup_native_ba41a7430bb7c90a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ba41a7430bb7c90a)]
    #[bench::alternating(args = (10usize), setup = setup_native_ba41a7430bb7c90a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ba41a7430bb7c90a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ba41a7430bb7c90a)]
    fn native_ba41a7430bb7c90a(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ba41a7430bb7c90a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ba41a7430bb7c90a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_BA41A7430BB7C90A,
        GROUP_NAME,
        "count_rust_0_2_huawei_huawei_ba41a7430bb7c90a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ba41a7430bb7c90a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ba41a7430bb7c90a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ba41a7430bb7c90a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ba41a7430bb7c90a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ba41a7430bb7c90a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ba41a7430bb7c90a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ba41a7430bb7c90a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ba41a7430bb7c90a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ba41a7430bb7c90a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ba41a7430bb7c90a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ba41a7430bb7c90a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ba41a7430bb7c90a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ba41a7430bb7c90a)]
    fn rust_ba41a7430bb7c90a(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ba41a7430bb7c90a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ba41a7430bb7c90a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BA41A7430BB7C90A,
        GROUP_NAME,
        "count_rust_0_2_huawei_huawei_ba41a7430bb7c90a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ba41a7430bb7c90a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ba41a7430bb7c90a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ba41a7430bb7c90a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ba41a7430bb7c90a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ba41a7430bb7c90a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ba41a7430bb7c90a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ba41a7430bb7c90a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ba41a7430bb7c90a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ba41a7430bb7c90a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ba41a7430bb7c90a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ba41a7430bb7c90a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ba41a7430bb7c90a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ba41a7430bb7c90a)]
    fn reference_ba41a7430bb7c90a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ba41a7430bb7c90a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_55ce5995d56e296c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_55CE5995D56E296C,
        GROUP_NAME,
        "count_pcre_0_2_blu_blu_55ce5995d56e296c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_55ce5995d56e296c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_55ce5995d56e296c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_55ce5995d56e296c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_55ce5995d56e296c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_55ce5995d56e296c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_55ce5995d56e296c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_55ce5995d56e296c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_55ce5995d56e296c)]
    #[bench::space_run(args = (8usize), setup = setup_native_55ce5995d56e296c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_55ce5995d56e296c)]
    #[bench::alternating(args = (10usize), setup = setup_native_55ce5995d56e296c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_55ce5995d56e296c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_55ce5995d56e296c)]
    fn native_55ce5995d56e296c(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_55ce5995d56e296c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_55ce5995d56e296c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_55CE5995D56E296C,
        GROUP_NAME,
        "count_rust_0_2_blu_blu_55ce5995d56e296c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_55ce5995d56e296c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_55ce5995d56e296c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_55ce5995d56e296c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_55ce5995d56e296c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_55ce5995d56e296c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_55ce5995d56e296c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_55ce5995d56e296c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_55ce5995d56e296c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_55ce5995d56e296c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_55ce5995d56e296c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_55ce5995d56e296c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_55ce5995d56e296c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_55ce5995d56e296c)]
    fn rust_55ce5995d56e296c(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_55ce5995d56e296c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_55ce5995d56e296c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_55CE5995D56E296C,
        GROUP_NAME,
        "count_rust_0_2_blu_blu_55ce5995d56e296c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_55ce5995d56e296c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_55ce5995d56e296c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_55ce5995d56e296c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_55ce5995d56e296c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_55ce5995d56e296c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_55ce5995d56e296c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_55ce5995d56e296c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_55ce5995d56e296c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_55ce5995d56e296c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_55ce5995d56e296c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_55ce5995d56e296c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_55ce5995d56e296c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_55ce5995d56e296c)]
    fn reference_55ce5995d56e296c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_55ce5995d56e296c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_1a7d49b450621ce9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_1A7D49B450621CE9,
        GROUP_NAME,
        "count_pcre_0_2_smb_smb_1a7d49b450621ce9"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_1a7d49b450621ce9)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_1a7d49b450621ce9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_1a7d49b450621ce9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_1a7d49b450621ce9)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_1a7d49b450621ce9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_1a7d49b450621ce9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_1a7d49b450621ce9)]
    #[bench::zero_run(args = (7usize), setup = setup_native_1a7d49b450621ce9)]
    #[bench::space_run(args = (8usize), setup = setup_native_1a7d49b450621ce9)]
    #[bench::newline_run(args = (9usize), setup = setup_native_1a7d49b450621ce9)]
    #[bench::alternating(args = (10usize), setup = setup_native_1a7d49b450621ce9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_1a7d49b450621ce9)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_1a7d49b450621ce9)]
    fn native_1a7d49b450621ce9(input: support::Input) -> usize {
        let result = native_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_1a7d49b450621ce9"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1a7d49b450621ce9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1A7D49B450621CE9,
        GROUP_NAME,
        "count_rust_0_2_smb_smb_1a7d49b450621ce9"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1a7d49b450621ce9)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1a7d49b450621ce9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1a7d49b450621ce9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1a7d49b450621ce9)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1a7d49b450621ce9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1a7d49b450621ce9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1a7d49b450621ce9)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1a7d49b450621ce9)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1a7d49b450621ce9)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1a7d49b450621ce9)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1a7d49b450621ce9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1a7d49b450621ce9)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1a7d49b450621ce9)]
    fn rust_1a7d49b450621ce9(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1a7d49b450621ce9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1a7d49b450621ce9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1A7D49B450621CE9,
        GROUP_NAME,
        "count_rust_0_2_smb_smb_1a7d49b450621ce9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1a7d49b450621ce9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1a7d49b450621ce9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1a7d49b450621ce9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1a7d49b450621ce9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1a7d49b450621ce9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1a7d49b450621ce9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1a7d49b450621ce9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1a7d49b450621ce9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1a7d49b450621ce9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1a7d49b450621ce9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1a7d49b450621ce9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1a7d49b450621ce9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1a7d49b450621ce9)]
    fn reference_1a7d49b450621ce9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1a7d49b450621ce9"
        );
        std::hint::black_box(result)
    }
    fn setup_native_5a814d294d194510(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_5A814D294D194510,
        GROUP_NAME,
        "count_pcre_0_2_cius_cius_5a814d294d194510"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_5a814d294d194510)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_5a814d294d194510)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_5a814d294d194510)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_5a814d294d194510)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_5a814d294d194510)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_5a814d294d194510)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_5a814d294d194510)]
    #[bench::zero_run(args = (7usize), setup = setup_native_5a814d294d194510)]
    #[bench::space_run(args = (8usize), setup = setup_native_5a814d294d194510)]
    #[bench::newline_run(args = (9usize), setup = setup_native_5a814d294d194510)]
    #[bench::alternating(args = (10usize), setup = setup_native_5a814d294d194510)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_5a814d294d194510)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_5a814d294d194510)]
    fn native_5a814d294d194510(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_5a814d294d194510"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5a814d294d194510(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5A814D294D194510,
        GROUP_NAME,
        "count_rust_0_2_cius_cius_5a814d294d194510"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5a814d294d194510)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5a814d294d194510)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5a814d294d194510)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5a814d294d194510)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5a814d294d194510)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5a814d294d194510)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5a814d294d194510)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5a814d294d194510)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5a814d294d194510)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5a814d294d194510)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5a814d294d194510)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5a814d294d194510)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5a814d294d194510)]
    fn rust_5a814d294d194510(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5a814d294d194510"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5a814d294d194510(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5A814D294D194510,
        GROUP_NAME,
        "count_rust_0_2_cius_cius_5a814d294d194510"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5a814d294d194510)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5a814d294d194510)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5a814d294d194510)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5a814d294d194510)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5a814d294d194510)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5a814d294d194510)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5a814d294d194510)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5a814d294d194510)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5a814d294d194510)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5a814d294d194510)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5a814d294d194510)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5a814d294d194510)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5a814d294d194510)]
    fn reference_5a814d294d194510(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5a814d294d194510"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a258133d3c9920c0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A258133D3C9920C0,
        GROUP_NAME,
        "count_pcre_0_2_huawei_huawei_a258133d3c9920c0"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a258133d3c9920c0)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a258133d3c9920c0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a258133d3c9920c0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a258133d3c9920c0)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a258133d3c9920c0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a258133d3c9920c0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a258133d3c9920c0)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a258133d3c9920c0)]
    #[bench::space_run(args = (8usize), setup = setup_native_a258133d3c9920c0)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a258133d3c9920c0)]
    #[bench::alternating(args = (10usize), setup = setup_native_a258133d3c9920c0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a258133d3c9920c0)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a258133d3c9920c0)]
    fn native_a258133d3c9920c0(input: support::Input) -> usize {
        let result = native_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a258133d3c9920c0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a258133d3c9920c0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A258133D3C9920C0,
        GROUP_NAME,
        "count_rust_0_2_huawei_huawei_a258133d3c9920c0"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a258133d3c9920c0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a258133d3c9920c0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a258133d3c9920c0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a258133d3c9920c0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a258133d3c9920c0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a258133d3c9920c0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a258133d3c9920c0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a258133d3c9920c0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a258133d3c9920c0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a258133d3c9920c0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a258133d3c9920c0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a258133d3c9920c0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a258133d3c9920c0)]
    fn rust_a258133d3c9920c0(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a258133d3c9920c0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a258133d3c9920c0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A258133D3C9920C0,
        GROUP_NAME,
        "count_rust_0_2_huawei_huawei_a258133d3c9920c0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a258133d3c9920c0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a258133d3c9920c0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a258133d3c9920c0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a258133d3c9920c0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a258133d3c9920c0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a258133d3c9920c0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a258133d3c9920c0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a258133d3c9920c0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a258133d3c9920c0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a258133d3c9920c0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a258133d3c9920c0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a258133d3c9920c0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a258133d3c9920c0)]
    fn reference_a258133d3c9920c0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a258133d3c9920c0"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f4531c80169bbcd7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F4531C80169BBCD7,
        GROUP_NAME,
        "count_pcre_0_2_huawei_huawei_f4531c80169bbcd7"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f4531c80169bbcd7)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f4531c80169bbcd7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f4531c80169bbcd7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f4531c80169bbcd7)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f4531c80169bbcd7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f4531c80169bbcd7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f4531c80169bbcd7)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f4531c80169bbcd7)]
    #[bench::space_run(args = (8usize), setup = setup_native_f4531c80169bbcd7)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f4531c80169bbcd7)]
    #[bench::alternating(args = (10usize), setup = setup_native_f4531c80169bbcd7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f4531c80169bbcd7)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f4531c80169bbcd7)]
    fn native_f4531c80169bbcd7(input: support::Input) -> usize {
        let result = native_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f4531c80169bbcd7"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f4531c80169bbcd7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F4531C80169BBCD7,
        GROUP_NAME,
        "count_rust_0_2_huawei_huawei_f4531c80169bbcd7"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f4531c80169bbcd7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f4531c80169bbcd7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f4531c80169bbcd7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f4531c80169bbcd7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f4531c80169bbcd7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f4531c80169bbcd7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f4531c80169bbcd7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f4531c80169bbcd7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f4531c80169bbcd7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f4531c80169bbcd7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f4531c80169bbcd7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f4531c80169bbcd7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f4531c80169bbcd7)]
    fn rust_f4531c80169bbcd7(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f4531c80169bbcd7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f4531c80169bbcd7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F4531C80169BBCD7,
        GROUP_NAME,
        "count_rust_0_2_huawei_huawei_f4531c80169bbcd7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f4531c80169bbcd7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f4531c80169bbcd7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f4531c80169bbcd7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f4531c80169bbcd7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f4531c80169bbcd7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f4531c80169bbcd7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f4531c80169bbcd7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f4531c80169bbcd7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f4531c80169bbcd7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f4531c80169bbcd7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f4531c80169bbcd7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f4531c80169bbcd7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f4531c80169bbcd7)]
    fn reference_f4531c80169bbcd7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f4531c80169bbcd7"
        );
        std::hint::black_box(result)
    }
    fn setup_native_3bdf4ac3c30ce03e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_3BDF4AC3C30CE03E,
        GROUP_NAME,
        "count_pcre_0_2_b_tab_3bdf4ac3c30ce03e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_3bdf4ac3c30ce03e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_3bdf4ac3c30ce03e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_3bdf4ac3c30ce03e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_3bdf4ac3c30ce03e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_3bdf4ac3c30ce03e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_3bdf4ac3c30ce03e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_3bdf4ac3c30ce03e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_3bdf4ac3c30ce03e)]
    #[bench::space_run(args = (8usize), setup = setup_native_3bdf4ac3c30ce03e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_3bdf4ac3c30ce03e)]
    #[bench::alternating(args = (10usize), setup = setup_native_3bdf4ac3c30ce03e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_3bdf4ac3c30ce03e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_3bdf4ac3c30ce03e)]
    fn native_3bdf4ac3c30ce03e(input: support::Input) -> usize {
        let result = native_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_3bdf4ac3c30ce03e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3bdf4ac3c30ce03e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3BDF4AC3C30CE03E,
        GROUP_NAME,
        "count_rust_0_2_b_tab_3bdf4ac3c30ce03e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3bdf4ac3c30ce03e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3bdf4ac3c30ce03e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3bdf4ac3c30ce03e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3bdf4ac3c30ce03e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3bdf4ac3c30ce03e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3bdf4ac3c30ce03e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3bdf4ac3c30ce03e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3bdf4ac3c30ce03e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3bdf4ac3c30ce03e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3bdf4ac3c30ce03e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3bdf4ac3c30ce03e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3bdf4ac3c30ce03e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3bdf4ac3c30ce03e)]
    fn rust_3bdf4ac3c30ce03e(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3bdf4ac3c30ce03e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3bdf4ac3c30ce03e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3BDF4AC3C30CE03E,
        GROUP_NAME,
        "count_rust_0_2_b_tab_3bdf4ac3c30ce03e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3bdf4ac3c30ce03e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3bdf4ac3c30ce03e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3bdf4ac3c30ce03e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3bdf4ac3c30ce03e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3bdf4ac3c30ce03e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3bdf4ac3c30ce03e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3bdf4ac3c30ce03e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3bdf4ac3c30ce03e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3bdf4ac3c30ce03e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3bdf4ac3c30ce03e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3bdf4ac3c30ce03e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3bdf4ac3c30ce03e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3bdf4ac3c30ce03e)]
    fn reference_3bdf4ac3c30ce03e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3bdf4ac3c30ce03e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_4a822c504019e015(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_4A822C504019E015,
        GROUP_NAME,
        "count_pcre_0_2_fine_fine_4a822c504019e015"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_4a822c504019e015)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_4a822c504019e015)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_4a822c504019e015)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_4a822c504019e015)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_4a822c504019e015)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_4a822c504019e015)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_4a822c504019e015)]
    #[bench::zero_run(args = (7usize), setup = setup_native_4a822c504019e015)]
    #[bench::space_run(args = (8usize), setup = setup_native_4a822c504019e015)]
    #[bench::newline_run(args = (9usize), setup = setup_native_4a822c504019e015)]
    #[bench::alternating(args = (10usize), setup = setup_native_4a822c504019e015)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_4a822c504019e015)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_4a822c504019e015)]
    fn native_4a822c504019e015(input: support::Input) -> usize {
        let result = native_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_4a822c504019e015"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4a822c504019e015(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4A822C504019E015,
        GROUP_NAME,
        "count_rust_0_2_fine_fine_4a822c504019e015"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4a822c504019e015)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4a822c504019e015)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4a822c504019e015)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4a822c504019e015)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4a822c504019e015)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4a822c504019e015)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4a822c504019e015)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4a822c504019e015)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4a822c504019e015)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4a822c504019e015)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4a822c504019e015)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4a822c504019e015)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4a822c504019e015)]
    fn rust_4a822c504019e015(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4a822c504019e015"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4a822c504019e015(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4A822C504019E015,
        GROUP_NAME,
        "count_rust_0_2_fine_fine_4a822c504019e015"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4a822c504019e015)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4a822c504019e015)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4a822c504019e015)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4a822c504019e015)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4a822c504019e015)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4a822c504019e015)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4a822c504019e015)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4a822c504019e015)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4a822c504019e015)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4a822c504019e015)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4a822c504019e015)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4a822c504019e015)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4a822c504019e015)]
    fn reference_4a822c504019e015(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4a822c504019e015"
        );
        std::hint::black_box(result)
    }
    fn setup_native_3ff5648c7727bd17(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_3FF5648C7727BD17,
        GROUP_NAME,
        "count_pcre_0_2_ev_km_3ff5648c7727bd17"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_3ff5648c7727bd17)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_3ff5648c7727bd17)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_3ff5648c7727bd17)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_3ff5648c7727bd17)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_3ff5648c7727bd17)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_3ff5648c7727bd17)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_3ff5648c7727bd17)]
    #[bench::zero_run(args = (7usize), setup = setup_native_3ff5648c7727bd17)]
    #[bench::space_run(args = (8usize), setup = setup_native_3ff5648c7727bd17)]
    #[bench::newline_run(args = (9usize), setup = setup_native_3ff5648c7727bd17)]
    #[bench::alternating(args = (10usize), setup = setup_native_3ff5648c7727bd17)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_3ff5648c7727bd17)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_3ff5648c7727bd17)]
    fn native_3ff5648c7727bd17(input: support::Input) -> usize {
        let result = native_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_3ff5648c7727bd17"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3ff5648c7727bd17(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3FF5648C7727BD17,
        GROUP_NAME,
        "count_rust_0_2_ev_km_3ff5648c7727bd17"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3ff5648c7727bd17)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3ff5648c7727bd17)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3ff5648c7727bd17)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3ff5648c7727bd17)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3ff5648c7727bd17)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3ff5648c7727bd17)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3ff5648c7727bd17)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3ff5648c7727bd17)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3ff5648c7727bd17)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3ff5648c7727bd17)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3ff5648c7727bd17)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3ff5648c7727bd17)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3ff5648c7727bd17)]
    fn rust_3ff5648c7727bd17(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3ff5648c7727bd17"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3ff5648c7727bd17(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3FF5648C7727BD17,
        GROUP_NAME,
        "count_rust_0_2_ev_km_3ff5648c7727bd17"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3ff5648c7727bd17)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3ff5648c7727bd17)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3ff5648c7727bd17)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3ff5648c7727bd17)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3ff5648c7727bd17)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3ff5648c7727bd17)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3ff5648c7727bd17)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3ff5648c7727bd17)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3ff5648c7727bd17)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3ff5648c7727bd17)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3ff5648c7727bd17)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3ff5648c7727bd17)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3ff5648c7727bd17)]
    fn reference_3ff5648c7727bd17(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3ff5648c7727bd17"
        );
        std::hint::black_box(result)
    }
    fn setup_native_492c4f0e84869bb9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_492C4F0E84869BB9,
        GROUP_NAME,
        "count_pcre_0_2_viewpad_viewphone_492c4f0e84869bb9"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_492c4f0e84869bb9)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_492c4f0e84869bb9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_492c4f0e84869bb9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_492c4f0e84869bb9)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_492c4f0e84869bb9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_492c4f0e84869bb9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_492c4f0e84869bb9)]
    #[bench::zero_run(args = (7usize), setup = setup_native_492c4f0e84869bb9)]
    #[bench::space_run(args = (8usize), setup = setup_native_492c4f0e84869bb9)]
    #[bench::newline_run(args = (9usize), setup = setup_native_492c4f0e84869bb9)]
    #[bench::alternating(args = (10usize), setup = setup_native_492c4f0e84869bb9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_492c4f0e84869bb9)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_492c4f0e84869bb9)]
    fn native_492c4f0e84869bb9(input: support::Input) -> usize {
        let result = native_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_492c4f0e84869bb9"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_492c4f0e84869bb9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_492C4F0E84869BB9,
        GROUP_NAME,
        "count_rust_0_2_viewpad_viewphone_492c4f0e84869bb9"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_492c4f0e84869bb9)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_492c4f0e84869bb9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_492c4f0e84869bb9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_492c4f0e84869bb9)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_492c4f0e84869bb9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_492c4f0e84869bb9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_492c4f0e84869bb9)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_492c4f0e84869bb9)]
    #[bench::space_run(args = (8usize), setup = setup_rust_492c4f0e84869bb9)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_492c4f0e84869bb9)]
    #[bench::alternating(args = (10usize), setup = setup_rust_492c4f0e84869bb9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_492c4f0e84869bb9)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_492c4f0e84869bb9)]
    fn rust_492c4f0e84869bb9(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_492c4f0e84869bb9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_492c4f0e84869bb9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_492C4F0E84869BB9,
        GROUP_NAME,
        "count_rust_0_2_viewpad_viewphone_492c4f0e84869bb9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_492c4f0e84869bb9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_492c4f0e84869bb9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_492c4f0e84869bb9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_492c4f0e84869bb9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_492c4f0e84869bb9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_492c4f0e84869bb9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_492c4f0e84869bb9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_492c4f0e84869bb9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_492c4f0e84869bb9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_492c4f0e84869bb9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_492c4f0e84869bb9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_492c4f0e84869bb9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_492c4f0e84869bb9)]
    fn reference_492c4f0e84869bb9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_492c4f0e84869bb9"
        );
        std::hint::black_box(result)
    }
    fn setup_native_6827bc26a05d4dee(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_6827BC26A05D4DEE,
        GROUP_NAME,
        "count_pcre_0_2_aquila_clanga_6827bc26a05d4dee"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_6827bc26a05d4dee)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_6827bc26a05d4dee)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_6827bc26a05d4dee)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_6827bc26a05d4dee)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_6827bc26a05d4dee)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_6827bc26a05d4dee)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_6827bc26a05d4dee)]
    #[bench::zero_run(args = (7usize), setup = setup_native_6827bc26a05d4dee)]
    #[bench::space_run(args = (8usize), setup = setup_native_6827bc26a05d4dee)]
    #[bench::newline_run(args = (9usize), setup = setup_native_6827bc26a05d4dee)]
    #[bench::alternating(args = (10usize), setup = setup_native_6827bc26a05d4dee)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_6827bc26a05d4dee)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_6827bc26a05d4dee)]
    fn native_6827bc26a05d4dee(input: support::Input) -> usize {
        let result = native_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_6827bc26a05d4dee"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6827bc26a05d4dee(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6827BC26A05D4DEE,
        GROUP_NAME,
        "count_rust_0_2_aquila_clanga_6827bc26a05d4dee"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6827bc26a05d4dee)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6827bc26a05d4dee)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6827bc26a05d4dee)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6827bc26a05d4dee)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6827bc26a05d4dee)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6827bc26a05d4dee)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6827bc26a05d4dee)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6827bc26a05d4dee)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6827bc26a05d4dee)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6827bc26a05d4dee)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6827bc26a05d4dee)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6827bc26a05d4dee)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6827bc26a05d4dee)]
    fn rust_6827bc26a05d4dee(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6827bc26a05d4dee"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6827bc26a05d4dee(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6827BC26A05D4DEE,
        GROUP_NAME,
        "count_rust_0_2_aquila_clanga_6827bc26a05d4dee"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6827bc26a05d4dee)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6827bc26a05d4dee)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6827bc26a05d4dee)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6827bc26a05d4dee)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6827bc26a05d4dee)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6827bc26a05d4dee)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6827bc26a05d4dee)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6827bc26a05d4dee)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6827bc26a05d4dee)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6827bc26a05d4dee)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6827bc26a05d4dee)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6827bc26a05d4dee)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6827bc26a05d4dee)]
    fn reference_6827bc26a05d4dee(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6827bc26a05d4dee"
        );
        std::hint::black_box(result)
    }
    fn setup_native_dd0d4279b00fc1af(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_DD0D4279B00FC1AF,
        GROUP_NAME,
        "count_pcre_0_2_tab_playtab_dd0d4279b00fc1af"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_dd0d4279b00fc1af)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_dd0d4279b00fc1af)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_dd0d4279b00fc1af)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_dd0d4279b00fc1af)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_dd0d4279b00fc1af)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_dd0d4279b00fc1af)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_dd0d4279b00fc1af)]
    #[bench::zero_run(args = (7usize), setup = setup_native_dd0d4279b00fc1af)]
    #[bench::space_run(args = (8usize), setup = setup_native_dd0d4279b00fc1af)]
    #[bench::newline_run(args = (9usize), setup = setup_native_dd0d4279b00fc1af)]
    #[bench::alternating(args = (10usize), setup = setup_native_dd0d4279b00fc1af)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_dd0d4279b00fc1af)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_dd0d4279b00fc1af)]
    fn native_dd0d4279b00fc1af(input: support::Input) -> usize {
        let result = native_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_dd0d4279b00fc1af"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_dd0d4279b00fc1af(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_DD0D4279B00FC1AF,
        GROUP_NAME,
        "count_rust_0_2_tab_playtab_dd0d4279b00fc1af"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_dd0d4279b00fc1af)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_dd0d4279b00fc1af)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_dd0d4279b00fc1af)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_dd0d4279b00fc1af)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_dd0d4279b00fc1af)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_dd0d4279b00fc1af)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_dd0d4279b00fc1af)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_dd0d4279b00fc1af)]
    #[bench::space_run(args = (8usize), setup = setup_rust_dd0d4279b00fc1af)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_dd0d4279b00fc1af)]
    #[bench::alternating(args = (10usize), setup = setup_rust_dd0d4279b00fc1af)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_dd0d4279b00fc1af)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_dd0d4279b00fc1af)]
    fn rust_dd0d4279b00fc1af(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_dd0d4279b00fc1af"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_dd0d4279b00fc1af(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DD0D4279B00FC1AF,
        GROUP_NAME,
        "count_rust_0_2_tab_playtab_dd0d4279b00fc1af"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_dd0d4279b00fc1af)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_dd0d4279b00fc1af)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_dd0d4279b00fc1af)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_dd0d4279b00fc1af)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_dd0d4279b00fc1af)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_dd0d4279b00fc1af)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_dd0d4279b00fc1af)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_dd0d4279b00fc1af)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_dd0d4279b00fc1af)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_dd0d4279b00fc1af)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_dd0d4279b00fc1af)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_dd0d4279b00fc1af)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_dd0d4279b00fc1af)]
    fn reference_dd0d4279b00fc1af(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_dd0d4279b00fc1af"
        );
        std::hint::black_box(result)
    }
    fn setup_native_41c38d8c2652d341(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_41C38D8C2652D341,
        GROUP_NAME,
        "count_pcre_0_2_sch_sgh_41c38d8c2652d341"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_41c38d8c2652d341)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_41c38d8c2652d341)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_41c38d8c2652d341)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_41c38d8c2652d341)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_41c38d8c2652d341)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_41c38d8c2652d341)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_41c38d8c2652d341)]
    #[bench::zero_run(args = (7usize), setup = setup_native_41c38d8c2652d341)]
    #[bench::space_run(args = (8usize), setup = setup_native_41c38d8c2652d341)]
    #[bench::newline_run(args = (9usize), setup = setup_native_41c38d8c2652d341)]
    #[bench::alternating(args = (10usize), setup = setup_native_41c38d8c2652d341)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_41c38d8c2652d341)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_41c38d8c2652d341)]
    fn native_41c38d8c2652d341(input: support::Input) -> usize {
        let result = native_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_41c38d8c2652d341"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_41c38d8c2652d341(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_41C38D8C2652D341,
        GROUP_NAME,
        "count_rust_0_2_sch_sgh_41c38d8c2652d341"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_41c38d8c2652d341)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_41c38d8c2652d341)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_41c38d8c2652d341)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_41c38d8c2652d341)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_41c38d8c2652d341)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_41c38d8c2652d341)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_41c38d8c2652d341)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_41c38d8c2652d341)]
    #[bench::space_run(args = (8usize), setup = setup_rust_41c38d8c2652d341)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_41c38d8c2652d341)]
    #[bench::alternating(args = (10usize), setup = setup_rust_41c38d8c2652d341)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_41c38d8c2652d341)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_41c38d8c2652d341)]
    fn rust_41c38d8c2652d341(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_41c38d8c2652d341"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_41c38d8c2652d341(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_41C38D8C2652D341,
        GROUP_NAME,
        "count_rust_0_2_sch_sgh_41c38d8c2652d341"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_41c38d8c2652d341)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_41c38d8c2652d341)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_41c38d8c2652d341)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_41c38d8c2652d341)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_41c38d8c2652d341)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_41c38d8c2652d341)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_41c38d8c2652d341)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_41c38d8c2652d341)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_41c38d8c2652d341)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_41c38d8c2652d341)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_41c38d8c2652d341)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_41c38d8c2652d341)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_41c38d8c2652d341)]
    fn reference_41c38d8c2652d341(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_41c38d8c2652d341"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b5f3a7df7f1398cc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B5F3A7DF7F1398CC,
        GROUP_NAME,
        "count_pcre_0_2_a_z_b5f3a7df7f1398cc"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b5f3a7df7f1398cc)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b5f3a7df7f1398cc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b5f3a7df7f1398cc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b5f3a7df7f1398cc)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b5f3a7df7f1398cc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b5f3a7df7f1398cc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b5f3a7df7f1398cc)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b5f3a7df7f1398cc)]
    #[bench::space_run(args = (8usize), setup = setup_native_b5f3a7df7f1398cc)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b5f3a7df7f1398cc)]
    #[bench::alternating(args = (10usize), setup = setup_native_b5f3a7df7f1398cc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b5f3a7df7f1398cc)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b5f3a7df7f1398cc)]
    fn native_b5f3a7df7f1398cc(input: support::Input) -> usize {
        let result = native_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b5f3a7df7f1398cc"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b5f3a7df7f1398cc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B5F3A7DF7F1398CC,
        GROUP_NAME,
        "count_rust_0_2_a_z_b5f3a7df7f1398cc"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b5f3a7df7f1398cc)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b5f3a7df7f1398cc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b5f3a7df7f1398cc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b5f3a7df7f1398cc)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b5f3a7df7f1398cc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b5f3a7df7f1398cc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b5f3a7df7f1398cc)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b5f3a7df7f1398cc)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b5f3a7df7f1398cc)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b5f3a7df7f1398cc)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b5f3a7df7f1398cc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b5f3a7df7f1398cc)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b5f3a7df7f1398cc)]
    fn rust_b5f3a7df7f1398cc(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b5f3a7df7f1398cc"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b5f3a7df7f1398cc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B5F3A7DF7F1398CC,
        GROUP_NAME,
        "count_rust_0_2_a_z_b5f3a7df7f1398cc"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b5f3a7df7f1398cc)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b5f3a7df7f1398cc)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b5f3a7df7f1398cc)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b5f3a7df7f1398cc)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b5f3a7df7f1398cc)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b5f3a7df7f1398cc)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b5f3a7df7f1398cc)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b5f3a7df7f1398cc)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b5f3a7df7f1398cc)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b5f3a7df7f1398cc)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b5f3a7df7f1398cc)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b5f3a7df7f1398cc)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b5f3a7df7f1398cc)]
    fn reference_b5f3a7df7f1398cc(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b5f3a7df7f1398cc"
        );
        std::hint::black_box(result)
    }
    fn setup_native_25582c5f37493e9b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_25582C5F37493E9B,
        GROUP_NAME,
        "count_pcre_0_2_1_200_25582c5f37493e9b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_25582c5f37493e9b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_25582c5f37493e9b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_25582c5f37493e9b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_25582c5f37493e9b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_25582c5f37493e9b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_25582c5f37493e9b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_25582c5f37493e9b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_25582c5f37493e9b)]
    #[bench::space_run(args = (8usize), setup = setup_native_25582c5f37493e9b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_25582c5f37493e9b)]
    #[bench::alternating(args = (10usize), setup = setup_native_25582c5f37493e9b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_25582c5f37493e9b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_25582c5f37493e9b)]
    fn native_25582c5f37493e9b(input: support::Input) -> usize {
        let result = native_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_25582c5f37493e9b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_25582c5f37493e9b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_25582C5F37493E9B,
        GROUP_NAME,
        "count_rust_0_2_1_200_25582c5f37493e9b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_25582c5f37493e9b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_25582c5f37493e9b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_25582c5f37493e9b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_25582c5f37493e9b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_25582c5f37493e9b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_25582c5f37493e9b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_25582c5f37493e9b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_25582c5f37493e9b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_25582c5f37493e9b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_25582c5f37493e9b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_25582c5f37493e9b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_25582c5f37493e9b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_25582c5f37493e9b)]
    fn rust_25582c5f37493e9b(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_25582c5f37493e9b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_25582c5f37493e9b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_25582C5F37493E9B,
        GROUP_NAME,
        "count_rust_0_2_1_200_25582c5f37493e9b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_25582c5f37493e9b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_25582c5f37493e9b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_25582c5f37493e9b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_25582c5f37493e9b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_25582c5f37493e9b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_25582c5f37493e9b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_25582c5f37493e9b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_25582c5f37493e9b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_25582c5f37493e9b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_25582c5f37493e9b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_25582c5f37493e9b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_25582c5f37493e9b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_25582c5f37493e9b)]
    fn reference_25582c5f37493e9b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_25582c5f37493e9b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_eb4830fc01c0333a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_EB4830FC01C0333A,
        GROUP_NAME,
        "count_pcre_0_2_1_100_eb4830fc01c0333a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_eb4830fc01c0333a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_eb4830fc01c0333a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_eb4830fc01c0333a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_eb4830fc01c0333a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_eb4830fc01c0333a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_eb4830fc01c0333a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_eb4830fc01c0333a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_eb4830fc01c0333a)]
    #[bench::space_run(args = (8usize), setup = setup_native_eb4830fc01c0333a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_eb4830fc01c0333a)]
    #[bench::alternating(args = (10usize), setup = setup_native_eb4830fc01c0333a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_eb4830fc01c0333a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_eb4830fc01c0333a)]
    fn native_eb4830fc01c0333a(input: support::Input) -> usize {
        let result = native_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_eb4830fc01c0333a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_eb4830fc01c0333a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_EB4830FC01C0333A,
        GROUP_NAME,
        "count_rust_0_2_1_100_eb4830fc01c0333a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_eb4830fc01c0333a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_eb4830fc01c0333a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_eb4830fc01c0333a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_eb4830fc01c0333a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_eb4830fc01c0333a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_eb4830fc01c0333a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_eb4830fc01c0333a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_eb4830fc01c0333a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_eb4830fc01c0333a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_eb4830fc01c0333a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_eb4830fc01c0333a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_eb4830fc01c0333a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_eb4830fc01c0333a)]
    fn rust_eb4830fc01c0333a(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_eb4830fc01c0333a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_eb4830fc01c0333a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_EB4830FC01C0333A,
        GROUP_NAME,
        "count_rust_0_2_1_100_eb4830fc01c0333a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_eb4830fc01c0333a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_eb4830fc01c0333a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_eb4830fc01c0333a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_eb4830fc01c0333a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_eb4830fc01c0333a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_eb4830fc01c0333a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_eb4830fc01c0333a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_eb4830fc01c0333a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_eb4830fc01c0333a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_eb4830fc01c0333a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_eb4830fc01c0333a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_eb4830fc01c0333a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_eb4830fc01c0333a)]
    fn reference_eb4830fc01c0333a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_eb4830fc01c0333a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_04086235ca2c8b24(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_04086235CA2C8B24,
        GROUP_NAME,
        "count_pcre_0_2_1_200_04086235ca2c8b24"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_04086235ca2c8b24)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_04086235ca2c8b24)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_04086235ca2c8b24)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_04086235ca2c8b24)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_04086235ca2c8b24)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_04086235ca2c8b24)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_04086235ca2c8b24)]
    #[bench::zero_run(args = (7usize), setup = setup_native_04086235ca2c8b24)]
    #[bench::space_run(args = (8usize), setup = setup_native_04086235ca2c8b24)]
    #[bench::newline_run(args = (9usize), setup = setup_native_04086235ca2c8b24)]
    #[bench::alternating(args = (10usize), setup = setup_native_04086235ca2c8b24)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_04086235ca2c8b24)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_04086235ca2c8b24)]
    fn native_04086235ca2c8b24(input: support::Input) -> usize {
        let result = native_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_04086235ca2c8b24"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_04086235ca2c8b24(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_04086235CA2C8B24,
        GROUP_NAME,
        "count_rust_0_2_1_200_04086235ca2c8b24"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_04086235ca2c8b24)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_04086235ca2c8b24)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_04086235ca2c8b24)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_04086235ca2c8b24)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_04086235ca2c8b24)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_04086235ca2c8b24)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_04086235ca2c8b24)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_04086235ca2c8b24)]
    #[bench::space_run(args = (8usize), setup = setup_rust_04086235ca2c8b24)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_04086235ca2c8b24)]
    #[bench::alternating(args = (10usize), setup = setup_rust_04086235ca2c8b24)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_04086235ca2c8b24)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_04086235ca2c8b24)]
    fn rust_04086235ca2c8b24(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_04086235ca2c8b24"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_04086235ca2c8b24(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_04086235CA2C8B24,
        GROUP_NAME,
        "count_rust_0_2_1_200_04086235ca2c8b24"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_04086235ca2c8b24)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_04086235ca2c8b24)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_04086235ca2c8b24)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_04086235ca2c8b24)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_04086235ca2c8b24)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_04086235ca2c8b24)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_04086235ca2c8b24)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_04086235ca2c8b24)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_04086235ca2c8b24)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_04086235ca2c8b24)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_04086235ca2c8b24)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_04086235ca2c8b24)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_04086235ca2c8b24)]
    fn reference_04086235ca2c8b24(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_04086235ca2c8b24"
        );
        std::hint::black_box(result)
    }
    fn setup_native_23d8372ca00f1fea(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_23D8372CA00F1FEA,
        GROUP_NAME,
        "count_pcre_0_2_0_50_23d8372ca00f1fea"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_23d8372ca00f1fea)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_23d8372ca00f1fea)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_23d8372ca00f1fea)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_23d8372ca00f1fea)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_23d8372ca00f1fea)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_23d8372ca00f1fea)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_23d8372ca00f1fea)]
    #[bench::zero_run(args = (7usize), setup = setup_native_23d8372ca00f1fea)]
    #[bench::space_run(args = (8usize), setup = setup_native_23d8372ca00f1fea)]
    #[bench::newline_run(args = (9usize), setup = setup_native_23d8372ca00f1fea)]
    #[bench::alternating(args = (10usize), setup = setup_native_23d8372ca00f1fea)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_23d8372ca00f1fea)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_23d8372ca00f1fea)]
    fn native_23d8372ca00f1fea(input: support::Input) -> usize {
        let result = native_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_23d8372ca00f1fea"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_23d8372ca00f1fea(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_23D8372CA00F1FEA,
        GROUP_NAME,
        "count_rust_0_2_0_50_23d8372ca00f1fea"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_23d8372ca00f1fea)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_23d8372ca00f1fea)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_23d8372ca00f1fea)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_23d8372ca00f1fea)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_23d8372ca00f1fea)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_23d8372ca00f1fea)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_23d8372ca00f1fea)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_23d8372ca00f1fea)]
    #[bench::space_run(args = (8usize), setup = setup_rust_23d8372ca00f1fea)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_23d8372ca00f1fea)]
    #[bench::alternating(args = (10usize), setup = setup_rust_23d8372ca00f1fea)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_23d8372ca00f1fea)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_23d8372ca00f1fea)]
    fn rust_23d8372ca00f1fea(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_23d8372ca00f1fea"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_23d8372ca00f1fea(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_23D8372CA00F1FEA,
        GROUP_NAME,
        "count_rust_0_2_0_50_23d8372ca00f1fea"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_23d8372ca00f1fea)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_23d8372ca00f1fea)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_23d8372ca00f1fea)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_23d8372ca00f1fea)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_23d8372ca00f1fea)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_23d8372ca00f1fea)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_23d8372ca00f1fea)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_23d8372ca00f1fea)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_23d8372ca00f1fea)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_23d8372ca00f1fea)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_23d8372ca00f1fea)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_23d8372ca00f1fea)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_23d8372ca00f1fea)]
    fn reference_23d8372ca00f1fea(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_23d8372ca00f1fea"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a5b3b6efa074c69e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A5B3B6EFA074C69E,
        GROUP_NAME,
        "count_pcre_0_2_sprint_1_a5b3b6efa074c69e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a5b3b6efa074c69e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a5b3b6efa074c69e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a5b3b6efa074c69e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a5b3b6efa074c69e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a5b3b6efa074c69e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a5b3b6efa074c69e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a5b3b6efa074c69e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a5b3b6efa074c69e)]
    #[bench::space_run(args = (8usize), setup = setup_native_a5b3b6efa074c69e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a5b3b6efa074c69e)]
    #[bench::alternating(args = (10usize), setup = setup_native_a5b3b6efa074c69e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a5b3b6efa074c69e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a5b3b6efa074c69e)]
    fn native_a5b3b6efa074c69e(input: support::Input) -> usize {
        let result = native_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a5b3b6efa074c69e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a5b3b6efa074c69e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A5B3B6EFA074C69E,
        GROUP_NAME,
        "count_rust_0_2_sprint_1_a5b3b6efa074c69e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a5b3b6efa074c69e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a5b3b6efa074c69e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a5b3b6efa074c69e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a5b3b6efa074c69e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a5b3b6efa074c69e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a5b3b6efa074c69e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a5b3b6efa074c69e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a5b3b6efa074c69e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a5b3b6efa074c69e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a5b3b6efa074c69e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a5b3b6efa074c69e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a5b3b6efa074c69e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a5b3b6efa074c69e)]
    fn rust_a5b3b6efa074c69e(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a5b3b6efa074c69e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a5b3b6efa074c69e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A5B3B6EFA074C69E,
        GROUP_NAME,
        "count_rust_0_2_sprint_1_a5b3b6efa074c69e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a5b3b6efa074c69e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a5b3b6efa074c69e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a5b3b6efa074c69e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a5b3b6efa074c69e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a5b3b6efa074c69e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a5b3b6efa074c69e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a5b3b6efa074c69e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a5b3b6efa074c69e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a5b3b6efa074c69e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a5b3b6efa074c69e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a5b3b6efa074c69e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a5b3b6efa074c69e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a5b3b6efa074c69e)]
    fn reference_a5b3b6efa074c69e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a5b3b6efa074c69e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_431f006042a6d1da(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_431F006042A6D1DA,
        GROUP_NAME,
        "count_pcre_0_2_viewsonic_1_431f006042a6d1da"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_431f006042a6d1da)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_431f006042a6d1da)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_431f006042a6d1da)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_431f006042a6d1da)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_431f006042a6d1da)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_431f006042a6d1da)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_431f006042a6d1da)]
    #[bench::zero_run(args = (7usize), setup = setup_native_431f006042a6d1da)]
    #[bench::space_run(args = (8usize), setup = setup_native_431f006042a6d1da)]
    #[bench::newline_run(args = (9usize), setup = setup_native_431f006042a6d1da)]
    #[bench::alternating(args = (10usize), setup = setup_native_431f006042a6d1da)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_431f006042a6d1da)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_431f006042a6d1da)]
    fn native_431f006042a6d1da(input: support::Input) -> usize {
        let result = native_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_431f006042a6d1da"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_431f006042a6d1da(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_431F006042A6D1DA,
        GROUP_NAME,
        "count_rust_0_2_viewsonic_1_431f006042a6d1da"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_431f006042a6d1da)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_431f006042a6d1da)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_431f006042a6d1da)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_431f006042a6d1da)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_431f006042a6d1da)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_431f006042a6d1da)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_431f006042a6d1da)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_431f006042a6d1da)]
    #[bench::space_run(args = (8usize), setup = setup_rust_431f006042a6d1da)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_431f006042a6d1da)]
    #[bench::alternating(args = (10usize), setup = setup_rust_431f006042a6d1da)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_431f006042a6d1da)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_431f006042a6d1da)]
    fn rust_431f006042a6d1da(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_431f006042a6d1da"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_431f006042a6d1da(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_431F006042A6D1DA,
        GROUP_NAME,
        "count_rust_0_2_viewsonic_1_431f006042a6d1da"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_431f006042a6d1da)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_431f006042a6d1da)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_431f006042a6d1da)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_431f006042a6d1da)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_431f006042a6d1da)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_431f006042a6d1da)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_431f006042a6d1da)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_431f006042a6d1da)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_431f006042a6d1da)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_431f006042a6d1da)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_431f006042a6d1da)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_431f006042a6d1da)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_431f006042a6d1da)]
    fn reference_431f006042a6d1da(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_431f006042a6d1da"
        );
        std::hint::black_box(result)
    }
    fn setup_native_80111b5b8c7b8350(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_80111B5B8C7B8350,
        GROUP_NAME,
        "count_pcre_0_2_modecom_1_80111b5b8c7b8350"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_80111b5b8c7b8350)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_80111b5b8c7b8350)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_80111b5b8c7b8350)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_80111b5b8c7b8350)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_80111b5b8c7b8350)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_80111b5b8c7b8350)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_80111b5b8c7b8350)]
    #[bench::zero_run(args = (7usize), setup = setup_native_80111b5b8c7b8350)]
    #[bench::space_run(args = (8usize), setup = setup_native_80111b5b8c7b8350)]
    #[bench::newline_run(args = (9usize), setup = setup_native_80111b5b8c7b8350)]
    #[bench::alternating(args = (10usize), setup = setup_native_80111b5b8c7b8350)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_80111b5b8c7b8350)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_80111b5b8c7b8350)]
    fn native_80111b5b8c7b8350(input: support::Input) -> usize {
        let result = native_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_80111b5b8c7b8350"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_80111b5b8c7b8350(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_80111B5B8C7B8350,
        GROUP_NAME,
        "count_rust_0_2_modecom_1_80111b5b8c7b8350"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_80111b5b8c7b8350)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_80111b5b8c7b8350)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_80111b5b8c7b8350)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_80111b5b8c7b8350)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_80111b5b8c7b8350)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_80111b5b8c7b8350)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_80111b5b8c7b8350)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_80111b5b8c7b8350)]
    #[bench::space_run(args = (8usize), setup = setup_rust_80111b5b8c7b8350)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_80111b5b8c7b8350)]
    #[bench::alternating(args = (10usize), setup = setup_rust_80111b5b8c7b8350)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_80111b5b8c7b8350)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_80111b5b8c7b8350)]
    fn rust_80111b5b8c7b8350(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_80111b5b8c7b8350"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_80111b5b8c7b8350(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_80111B5B8C7B8350,
        GROUP_NAME,
        "count_rust_0_2_modecom_1_80111b5b8c7b8350"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_80111b5b8c7b8350)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_80111b5b8c7b8350)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_80111b5b8c7b8350)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_80111b5b8c7b8350)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_80111b5b8c7b8350)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_80111b5b8c7b8350)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_80111b5b8c7b8350)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_80111b5b8c7b8350)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_80111b5b8c7b8350)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_80111b5b8c7b8350)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_80111b5b8c7b8350)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_80111b5b8c7b8350)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_80111b5b8c7b8350)]
    fn reference_80111b5b8c7b8350(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_80111b5b8c7b8350"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d8fc8e5ada4c943c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D8FC8E5ADA4C943C,
        GROUP_NAME,
        "count_pcre_nec_0_200_build_d8fc8e5ada4c943c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d8fc8e5ada4c943c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d8fc8e5ada4c943c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d8fc8e5ada4c943c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d8fc8e5ada4c943c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d8fc8e5ada4c943c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d8fc8e5ada4c943c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d8fc8e5ada4c943c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d8fc8e5ada4c943c)]
    #[bench::space_run(args = (8usize), setup = setup_native_d8fc8e5ada4c943c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d8fc8e5ada4c943c)]
    #[bench::alternating(args = (10usize), setup = setup_native_d8fc8e5ada4c943c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d8fc8e5ada4c943c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d8fc8e5ada4c943c)]
    fn native_d8fc8e5ada4c943c(input: support::Input) -> usize {
        let result = native_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d8fc8e5ada4c943c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d8fc8e5ada4c943c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D8FC8E5ADA4C943C,
        GROUP_NAME,
        "count_rust_nec_0_200_build_d8fc8e5ada4c943c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d8fc8e5ada4c943c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d8fc8e5ada4c943c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d8fc8e5ada4c943c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d8fc8e5ada4c943c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d8fc8e5ada4c943c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d8fc8e5ada4c943c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d8fc8e5ada4c943c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d8fc8e5ada4c943c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d8fc8e5ada4c943c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d8fc8e5ada4c943c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d8fc8e5ada4c943c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d8fc8e5ada4c943c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d8fc8e5ada4c943c)]
    fn rust_d8fc8e5ada4c943c(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d8fc8e5ada4c943c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d8fc8e5ada4c943c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D8FC8E5ADA4C943C,
        GROUP_NAME,
        "count_rust_nec_0_200_build_d8fc8e5ada4c943c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d8fc8e5ada4c943c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d8fc8e5ada4c943c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d8fc8e5ada4c943c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d8fc8e5ada4c943c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d8fc8e5ada4c943c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d8fc8e5ada4c943c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d8fc8e5ada4c943c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d8fc8e5ada4c943c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d8fc8e5ada4c943c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d8fc8e5ada4c943c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d8fc8e5ada4c943c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d8fc8e5ada4c943c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d8fc8e5ada4c943c)]
    fn reference_d8fc8e5ada4c943c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d8fc8e5ada4c943c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_2f6224bfad0c3213(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_2F6224BFAD0C3213,
        GROUP_NAME,
        "count_pcre_0_2_moto_0_2f6224bfad0c3213"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_2f6224bfad0c3213)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_2f6224bfad0c3213)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_2f6224bfad0c3213)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_2f6224bfad0c3213)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_2f6224bfad0c3213)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_2f6224bfad0c3213)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_2f6224bfad0c3213)]
    #[bench::zero_run(args = (7usize), setup = setup_native_2f6224bfad0c3213)]
    #[bench::space_run(args = (8usize), setup = setup_native_2f6224bfad0c3213)]
    #[bench::newline_run(args = (9usize), setup = setup_native_2f6224bfad0c3213)]
    #[bench::alternating(args = (10usize), setup = setup_native_2f6224bfad0c3213)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_2f6224bfad0c3213)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_2f6224bfad0c3213)]
    fn native_2f6224bfad0c3213(input: support::Input) -> usize {
        let result = native_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_2f6224bfad0c3213"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2f6224bfad0c3213(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2F6224BFAD0C3213,
        GROUP_NAME,
        "count_rust_0_2_moto_0_2f6224bfad0c3213"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2f6224bfad0c3213)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2f6224bfad0c3213)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2f6224bfad0c3213)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2f6224bfad0c3213)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2f6224bfad0c3213)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2f6224bfad0c3213)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2f6224bfad0c3213)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2f6224bfad0c3213)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2f6224bfad0c3213)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2f6224bfad0c3213)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2f6224bfad0c3213)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2f6224bfad0c3213)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2f6224bfad0c3213)]
    fn rust_2f6224bfad0c3213(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2f6224bfad0c3213"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2f6224bfad0c3213(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2F6224BFAD0C3213,
        GROUP_NAME,
        "count_rust_0_2_moto_0_2f6224bfad0c3213"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2f6224bfad0c3213)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2f6224bfad0c3213)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2f6224bfad0c3213)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2f6224bfad0c3213)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2f6224bfad0c3213)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2f6224bfad0c3213)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2f6224bfad0c3213)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2f6224bfad0c3213)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2f6224bfad0c3213)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2f6224bfad0c3213)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2f6224bfad0c3213)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2f6224bfad0c3213)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2f6224bfad0c3213)]
    fn reference_2f6224bfad0c3213(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2f6224bfad0c3213"
        );
        std::hint::black_box(result)
    }
    fn setup_native_9613000c269f2b4a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_9613000C269F2B4A,
        GROUP_NAME,
        "count_pcre_0_2_blackbird_i8_9613000c269f2b4a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_9613000c269f2b4a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_9613000c269f2b4a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_9613000c269f2b4a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_9613000c269f2b4a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_9613000c269f2b4a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_9613000c269f2b4a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_9613000c269f2b4a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_9613000c269f2b4a)]
    #[bench::space_run(args = (8usize), setup = setup_native_9613000c269f2b4a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_9613000c269f2b4a)]
    #[bench::alternating(args = (10usize), setup = setup_native_9613000c269f2b4a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_9613000c269f2b4a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_9613000c269f2b4a)]
    fn native_9613000c269f2b4a(input: support::Input) -> usize {
        let result = native_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_9613000c269f2b4a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9613000c269f2b4a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9613000C269F2B4A,
        GROUP_NAME,
        "count_rust_0_2_blackbird_i8_9613000c269f2b4a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9613000c269f2b4a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9613000c269f2b4a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9613000c269f2b4a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9613000c269f2b4a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9613000c269f2b4a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9613000c269f2b4a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9613000c269f2b4a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9613000c269f2b4a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9613000c269f2b4a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9613000c269f2b4a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9613000c269f2b4a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9613000c269f2b4a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9613000c269f2b4a)]
    fn rust_9613000c269f2b4a(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9613000c269f2b4a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9613000c269f2b4a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9613000C269F2B4A,
        GROUP_NAME,
        "count_rust_0_2_blackbird_i8_9613000c269f2b4a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9613000c269f2b4a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9613000c269f2b4a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9613000c269f2b4a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9613000c269f2b4a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9613000c269f2b4a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9613000c269f2b4a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9613000c269f2b4a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9613000c269f2b4a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9613000c269f2b4a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9613000c269f2b4a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9613000c269f2b4a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9613000c269f2b4a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9613000c269f2b4a)]
    fn reference_9613000c269f2b4a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9613000c269f2b4a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_61aa19bb140d9d6f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_61AA19BB140D9D6F,
        GROUP_NAME,
        "count_pcre_0_2_pomp_1_61aa19bb140d9d6f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_61aa19bb140d9d6f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_61aa19bb140d9d6f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_61aa19bb140d9d6f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_61aa19bb140d9d6f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_61aa19bb140d9d6f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_61aa19bb140d9d6f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_61aa19bb140d9d6f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_61aa19bb140d9d6f)]
    #[bench::space_run(args = (8usize), setup = setup_native_61aa19bb140d9d6f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_61aa19bb140d9d6f)]
    #[bench::alternating(args = (10usize), setup = setup_native_61aa19bb140d9d6f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_61aa19bb140d9d6f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_61aa19bb140d9d6f)]
    fn native_61aa19bb140d9d6f(input: support::Input) -> usize {
        let result = native_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_61aa19bb140d9d6f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_61aa19bb140d9d6f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_61AA19BB140D9D6F,
        GROUP_NAME,
        "count_rust_0_2_pomp_1_61aa19bb140d9d6f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_61aa19bb140d9d6f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_61aa19bb140d9d6f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_61aa19bb140d9d6f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_61aa19bb140d9d6f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_61aa19bb140d9d6f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_61aa19bb140d9d6f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_61aa19bb140d9d6f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_61aa19bb140d9d6f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_61aa19bb140d9d6f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_61aa19bb140d9d6f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_61aa19bb140d9d6f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_61aa19bb140d9d6f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_61aa19bb140d9d6f)]
    fn rust_61aa19bb140d9d6f(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_61aa19bb140d9d6f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_61aa19bb140d9d6f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_61AA19BB140D9D6F,
        GROUP_NAME,
        "count_rust_0_2_pomp_1_61aa19bb140d9d6f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_61aa19bb140d9d6f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_61aa19bb140d9d6f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_61aa19bb140d9d6f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_61aa19bb140d9d6f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_61aa19bb140d9d6f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_61aa19bb140d9d6f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_61aa19bb140d9d6f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_61aa19bb140d9d6f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_61aa19bb140d9d6f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_61aa19bb140d9d6f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_61aa19bb140d9d6f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_61aa19bb140d9d6f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_61aa19bb140d9d6f)]
    fn reference_61aa19bb140d9d6f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_61aa19bb140d9d6f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ccb2a1d8cbd7fa75(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_CCB2A1D8CBD7FA75,
        GROUP_NAME,
        "count_pcre_0_2_videocon_1_ccb2a1d8cbd7fa75"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ccb2a1d8cbd7fa75)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ccb2a1d8cbd7fa75)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ccb2a1d8cbd7fa75)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ccb2a1d8cbd7fa75)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ccb2a1d8cbd7fa75)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ccb2a1d8cbd7fa75)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ccb2a1d8cbd7fa75)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ccb2a1d8cbd7fa75)]
    #[bench::space_run(args = (8usize), setup = setup_native_ccb2a1d8cbd7fa75)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ccb2a1d8cbd7fa75)]
    #[bench::alternating(args = (10usize), setup = setup_native_ccb2a1d8cbd7fa75)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ccb2a1d8cbd7fa75)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ccb2a1d8cbd7fa75)]
    fn native_ccb2a1d8cbd7fa75(input: support::Input) -> usize {
        let result = native_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ccb2a1d8cbd7fa75"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ccb2a1d8cbd7fa75(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_CCB2A1D8CBD7FA75,
        GROUP_NAME,
        "count_rust_0_2_videocon_1_ccb2a1d8cbd7fa75"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ccb2a1d8cbd7fa75)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ccb2a1d8cbd7fa75)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ccb2a1d8cbd7fa75)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ccb2a1d8cbd7fa75)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ccb2a1d8cbd7fa75)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ccb2a1d8cbd7fa75)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ccb2a1d8cbd7fa75)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ccb2a1d8cbd7fa75)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ccb2a1d8cbd7fa75)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ccb2a1d8cbd7fa75)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ccb2a1d8cbd7fa75)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ccb2a1d8cbd7fa75)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ccb2a1d8cbd7fa75)]
    fn rust_ccb2a1d8cbd7fa75(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ccb2a1d8cbd7fa75"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ccb2a1d8cbd7fa75(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CCB2A1D8CBD7FA75,
        GROUP_NAME,
        "count_rust_0_2_videocon_1_ccb2a1d8cbd7fa75"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ccb2a1d8cbd7fa75)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ccb2a1d8cbd7fa75)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ccb2a1d8cbd7fa75)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ccb2a1d8cbd7fa75)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ccb2a1d8cbd7fa75)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ccb2a1d8cbd7fa75)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ccb2a1d8cbd7fa75)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ccb2a1d8cbd7fa75)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ccb2a1d8cbd7fa75)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ccb2a1d8cbd7fa75)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ccb2a1d8cbd7fa75)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ccb2a1d8cbd7fa75)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ccb2a1d8cbd7fa75)]
    fn reference_ccb2a1d8cbd7fa75(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ccb2a1d8cbd7fa75"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f66fed53e24aab29(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F66FED53E24AAB29,
        GROUP_NAME,
        "count_pcre_0_2_i_buddy_f66fed53e24aab29"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f66fed53e24aab29)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f66fed53e24aab29)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f66fed53e24aab29)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f66fed53e24aab29)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f66fed53e24aab29)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f66fed53e24aab29)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f66fed53e24aab29)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f66fed53e24aab29)]
    #[bench::space_run(args = (8usize), setup = setup_native_f66fed53e24aab29)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f66fed53e24aab29)]
    #[bench::alternating(args = (10usize), setup = setup_native_f66fed53e24aab29)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f66fed53e24aab29)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f66fed53e24aab29)]
    fn native_f66fed53e24aab29(input: support::Input) -> usize {
        let result = native_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f66fed53e24aab29"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f66fed53e24aab29(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F66FED53E24AAB29,
        GROUP_NAME,
        "count_rust_0_2_i_buddy_f66fed53e24aab29"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f66fed53e24aab29)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f66fed53e24aab29)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f66fed53e24aab29)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f66fed53e24aab29)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f66fed53e24aab29)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f66fed53e24aab29)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f66fed53e24aab29)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f66fed53e24aab29)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f66fed53e24aab29)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f66fed53e24aab29)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f66fed53e24aab29)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f66fed53e24aab29)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f66fed53e24aab29)]
    fn rust_f66fed53e24aab29(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f66fed53e24aab29"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f66fed53e24aab29(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F66FED53E24AAB29,
        GROUP_NAME,
        "count_rust_0_2_i_buddy_f66fed53e24aab29"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f66fed53e24aab29)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f66fed53e24aab29)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f66fed53e24aab29)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f66fed53e24aab29)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f66fed53e24aab29)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f66fed53e24aab29)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f66fed53e24aab29)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f66fed53e24aab29)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f66fed53e24aab29)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f66fed53e24aab29)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f66fed53e24aab29)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f66fed53e24aab29)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f66fed53e24aab29)]
    fn reference_f66fed53e24aab29(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f66fed53e24aab29"
        );
        std::hint::black_box(result)
    }
    fn setup_native_bf54e0ca176eefc0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_BF54E0CA176EEFC0,
        GROUP_NAME,
        "count_pcre_0_2_gionee_1_bf54e0ca176eefc0"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_bf54e0ca176eefc0)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_bf54e0ca176eefc0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_bf54e0ca176eefc0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_bf54e0ca176eefc0)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_bf54e0ca176eefc0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_bf54e0ca176eefc0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_bf54e0ca176eefc0)]
    #[bench::zero_run(args = (7usize), setup = setup_native_bf54e0ca176eefc0)]
    #[bench::space_run(args = (8usize), setup = setup_native_bf54e0ca176eefc0)]
    #[bench::newline_run(args = (9usize), setup = setup_native_bf54e0ca176eefc0)]
    #[bench::alternating(args = (10usize), setup = setup_native_bf54e0ca176eefc0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_bf54e0ca176eefc0)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_bf54e0ca176eefc0)]
    fn native_bf54e0ca176eefc0(input: support::Input) -> usize {
        let result = native_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_bf54e0ca176eefc0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_bf54e0ca176eefc0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_BF54E0CA176EEFC0,
        GROUP_NAME,
        "count_rust_0_2_gionee_1_bf54e0ca176eefc0"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_bf54e0ca176eefc0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_bf54e0ca176eefc0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_bf54e0ca176eefc0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_bf54e0ca176eefc0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_bf54e0ca176eefc0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_bf54e0ca176eefc0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_bf54e0ca176eefc0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_bf54e0ca176eefc0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_bf54e0ca176eefc0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_bf54e0ca176eefc0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_bf54e0ca176eefc0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_bf54e0ca176eefc0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_bf54e0ca176eefc0)]
    fn rust_bf54e0ca176eefc0(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_bf54e0ca176eefc0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_bf54e0ca176eefc0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BF54E0CA176EEFC0,
        GROUP_NAME,
        "count_rust_0_2_gionee_1_bf54e0ca176eefc0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_bf54e0ca176eefc0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_bf54e0ca176eefc0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_bf54e0ca176eefc0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_bf54e0ca176eefc0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_bf54e0ca176eefc0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_bf54e0ca176eefc0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_bf54e0ca176eefc0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_bf54e0ca176eefc0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_bf54e0ca176eefc0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_bf54e0ca176eefc0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_bf54e0ca176eefc0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_bf54e0ca176eefc0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_bf54e0ca176eefc0)]
    fn reference_bf54e0ca176eefc0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_bf54e0ca176eefc0"
        );
        std::hint::black_box(result)
    }
    fn setup_native_0ab19f3fd85efe8c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_0AB19F3FD85EFE8C,
        GROUP_NAME,
        "count_pcre_0_2_jxd_1_0ab19f3fd85efe8c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_0ab19f3fd85efe8c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_0ab19f3fd85efe8c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_0ab19f3fd85efe8c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_0ab19f3fd85efe8c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_0ab19f3fd85efe8c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_0ab19f3fd85efe8c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_0ab19f3fd85efe8c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_0ab19f3fd85efe8c)]
    #[bench::space_run(args = (8usize), setup = setup_native_0ab19f3fd85efe8c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_0ab19f3fd85efe8c)]
    #[bench::alternating(args = (10usize), setup = setup_native_0ab19f3fd85efe8c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_0ab19f3fd85efe8c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_0ab19f3fd85efe8c)]
    fn native_0ab19f3fd85efe8c(input: support::Input) -> usize {
        let result = native_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_0ab19f3fd85efe8c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0ab19f3fd85efe8c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0AB19F3FD85EFE8C,
        GROUP_NAME,
        "count_rust_0_2_jxd_1_0ab19f3fd85efe8c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0ab19f3fd85efe8c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0ab19f3fd85efe8c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0ab19f3fd85efe8c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0ab19f3fd85efe8c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0ab19f3fd85efe8c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0ab19f3fd85efe8c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0ab19f3fd85efe8c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0ab19f3fd85efe8c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0ab19f3fd85efe8c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0ab19f3fd85efe8c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0ab19f3fd85efe8c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0ab19f3fd85efe8c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0ab19f3fd85efe8c)]
    fn rust_0ab19f3fd85efe8c(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0ab19f3fd85efe8c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0ab19f3fd85efe8c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0AB19F3FD85EFE8C,
        GROUP_NAME,
        "count_rust_0_2_jxd_1_0ab19f3fd85efe8c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0ab19f3fd85efe8c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0ab19f3fd85efe8c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0ab19f3fd85efe8c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0ab19f3fd85efe8c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0ab19f3fd85efe8c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0ab19f3fd85efe8c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0ab19f3fd85efe8c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0ab19f3fd85efe8c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0ab19f3fd85efe8c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0ab19f3fd85efe8c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0ab19f3fd85efe8c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0ab19f3fd85efe8c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0ab19f3fd85efe8c)]
    fn reference_0ab19f3fd85efe8c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0ab19f3fd85efe8c"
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
                criterion::BenchmarkId::new(NATIVE_ABAD84EAF03C74A8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_abad84eaf03c74a8(regime);
                    bencher.iter(|| native_abad84eaf03c74a8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_ABAD84EAF03C74A8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_abad84eaf03c74a8(regime);
                    bencher.iter(|| rust_abad84eaf03c74a8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_ABAD84EAF03C74A8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_abad84eaf03c74a8(regime);
                    bencher.iter(|| reference_abad84eaf03c74a8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_37A42C341076A84F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_37a42c341076a84f(regime);
                    bencher.iter(|| native_37a42c341076a84f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_37A42C341076A84F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_37a42c341076a84f(regime);
                    bencher.iter(|| rust_37a42c341076a84f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_37A42C341076A84F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_37a42c341076a84f(regime);
                    bencher.iter(|| reference_37a42c341076a84f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B8D39269B78C1B31.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b8d39269b78c1b31(regime);
                    bencher.iter(|| native_b8d39269b78c1b31(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B8D39269B78C1B31.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b8d39269b78c1b31(regime);
                    bencher.iter(|| rust_b8d39269b78c1b31(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B8D39269B78C1B31.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b8d39269b78c1b31(regime);
                    bencher.iter(|| reference_b8d39269b78c1b31(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_BA41A7430BB7C90A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ba41a7430bb7c90a(regime);
                    bencher.iter(|| native_ba41a7430bb7c90a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BA41A7430BB7C90A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ba41a7430bb7c90a(regime);
                    bencher.iter(|| rust_ba41a7430bb7c90a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BA41A7430BB7C90A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ba41a7430bb7c90a(regime);
                    bencher.iter(|| reference_ba41a7430bb7c90a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_55CE5995D56E296C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_55ce5995d56e296c(regime);
                    bencher.iter(|| native_55ce5995d56e296c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_55CE5995D56E296C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_55ce5995d56e296c(regime);
                    bencher.iter(|| rust_55ce5995d56e296c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_55CE5995D56E296C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_55ce5995d56e296c(regime);
                    bencher.iter(|| reference_55ce5995d56e296c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_1A7D49B450621CE9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_1a7d49b450621ce9(regime);
                    bencher.iter(|| native_1a7d49b450621ce9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1A7D49B450621CE9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1a7d49b450621ce9(regime);
                    bencher.iter(|| rust_1a7d49b450621ce9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1A7D49B450621CE9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1a7d49b450621ce9(regime);
                    bencher.iter(|| reference_1a7d49b450621ce9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_5A814D294D194510.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_5a814d294d194510(regime);
                    bencher.iter(|| native_5a814d294d194510(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5A814D294D194510.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5a814d294d194510(regime);
                    bencher.iter(|| rust_5a814d294d194510(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5A814D294D194510.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5a814d294d194510(regime);
                    bencher.iter(|| reference_5a814d294d194510(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A258133D3C9920C0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a258133d3c9920c0(regime);
                    bencher.iter(|| native_a258133d3c9920c0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A258133D3C9920C0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a258133d3c9920c0(regime);
                    bencher.iter(|| rust_a258133d3c9920c0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A258133D3C9920C0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a258133d3c9920c0(regime);
                    bencher.iter(|| reference_a258133d3c9920c0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F4531C80169BBCD7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f4531c80169bbcd7(regime);
                    bencher.iter(|| native_f4531c80169bbcd7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F4531C80169BBCD7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f4531c80169bbcd7(regime);
                    bencher.iter(|| rust_f4531c80169bbcd7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F4531C80169BBCD7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f4531c80169bbcd7(regime);
                    bencher.iter(|| reference_f4531c80169bbcd7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_3BDF4AC3C30CE03E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_3bdf4ac3c30ce03e(regime);
                    bencher.iter(|| native_3bdf4ac3c30ce03e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3BDF4AC3C30CE03E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3bdf4ac3c30ce03e(regime);
                    bencher.iter(|| rust_3bdf4ac3c30ce03e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3BDF4AC3C30CE03E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3bdf4ac3c30ce03e(regime);
                    bencher.iter(|| reference_3bdf4ac3c30ce03e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_4A822C504019E015.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_4a822c504019e015(regime);
                    bencher.iter(|| native_4a822c504019e015(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4A822C504019E015.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4a822c504019e015(regime);
                    bencher.iter(|| rust_4a822c504019e015(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4A822C504019E015.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4a822c504019e015(regime);
                    bencher.iter(|| reference_4a822c504019e015(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_3FF5648C7727BD17.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_3ff5648c7727bd17(regime);
                    bencher.iter(|| native_3ff5648c7727bd17(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3FF5648C7727BD17.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3ff5648c7727bd17(regime);
                    bencher.iter(|| rust_3ff5648c7727bd17(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3FF5648C7727BD17.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3ff5648c7727bd17(regime);
                    bencher.iter(|| reference_3ff5648c7727bd17(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_492C4F0E84869BB9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_492c4f0e84869bb9(regime);
                    bencher.iter(|| native_492c4f0e84869bb9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_492C4F0E84869BB9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_492c4f0e84869bb9(regime);
                    bencher.iter(|| rust_492c4f0e84869bb9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_492C4F0E84869BB9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_492c4f0e84869bb9(regime);
                    bencher.iter(|| reference_492c4f0e84869bb9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_6827BC26A05D4DEE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_6827bc26a05d4dee(regime);
                    bencher.iter(|| native_6827bc26a05d4dee(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6827BC26A05D4DEE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6827bc26a05d4dee(regime);
                    bencher.iter(|| rust_6827bc26a05d4dee(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6827BC26A05D4DEE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6827bc26a05d4dee(regime);
                    bencher.iter(|| reference_6827bc26a05d4dee(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_DD0D4279B00FC1AF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_dd0d4279b00fc1af(regime);
                    bencher.iter(|| native_dd0d4279b00fc1af(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DD0D4279B00FC1AF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_dd0d4279b00fc1af(regime);
                    bencher.iter(|| rust_dd0d4279b00fc1af(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DD0D4279B00FC1AF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_dd0d4279b00fc1af(regime);
                    bencher.iter(|| reference_dd0d4279b00fc1af(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_41C38D8C2652D341.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_41c38d8c2652d341(regime);
                    bencher.iter(|| native_41c38d8c2652d341(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_41C38D8C2652D341.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_41c38d8c2652d341(regime);
                    bencher.iter(|| rust_41c38d8c2652d341(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_41C38D8C2652D341.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_41c38d8c2652d341(regime);
                    bencher.iter(|| reference_41c38d8c2652d341(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B5F3A7DF7F1398CC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b5f3a7df7f1398cc(regime);
                    bencher.iter(|| native_b5f3a7df7f1398cc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B5F3A7DF7F1398CC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b5f3a7df7f1398cc(regime);
                    bencher.iter(|| rust_b5f3a7df7f1398cc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B5F3A7DF7F1398CC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b5f3a7df7f1398cc(regime);
                    bencher.iter(|| reference_b5f3a7df7f1398cc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_25582C5F37493E9B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_25582c5f37493e9b(regime);
                    bencher.iter(|| native_25582c5f37493e9b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_25582C5F37493E9B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_25582c5f37493e9b(regime);
                    bencher.iter(|| rust_25582c5f37493e9b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_25582C5F37493E9B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_25582c5f37493e9b(regime);
                    bencher.iter(|| reference_25582c5f37493e9b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_EB4830FC01C0333A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_eb4830fc01c0333a(regime);
                    bencher.iter(|| native_eb4830fc01c0333a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_EB4830FC01C0333A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_eb4830fc01c0333a(regime);
                    bencher.iter(|| rust_eb4830fc01c0333a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_EB4830FC01C0333A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_eb4830fc01c0333a(regime);
                    bencher.iter(|| reference_eb4830fc01c0333a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_04086235CA2C8B24.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_04086235ca2c8b24(regime);
                    bencher.iter(|| native_04086235ca2c8b24(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_04086235CA2C8B24.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_04086235ca2c8b24(regime);
                    bencher.iter(|| rust_04086235ca2c8b24(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_04086235CA2C8B24.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_04086235ca2c8b24(regime);
                    bencher.iter(|| reference_04086235ca2c8b24(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_23D8372CA00F1FEA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_23d8372ca00f1fea(regime);
                    bencher.iter(|| native_23d8372ca00f1fea(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_23D8372CA00F1FEA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_23d8372ca00f1fea(regime);
                    bencher.iter(|| rust_23d8372ca00f1fea(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_23D8372CA00F1FEA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_23d8372ca00f1fea(regime);
                    bencher.iter(|| reference_23d8372ca00f1fea(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A5B3B6EFA074C69E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a5b3b6efa074c69e(regime);
                    bencher.iter(|| native_a5b3b6efa074c69e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A5B3B6EFA074C69E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a5b3b6efa074c69e(regime);
                    bencher.iter(|| rust_a5b3b6efa074c69e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A5B3B6EFA074C69E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a5b3b6efa074c69e(regime);
                    bencher.iter(|| reference_a5b3b6efa074c69e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_431F006042A6D1DA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_431f006042a6d1da(regime);
                    bencher.iter(|| native_431f006042a6d1da(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_431F006042A6D1DA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_431f006042a6d1da(regime);
                    bencher.iter(|| rust_431f006042a6d1da(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_431F006042A6D1DA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_431f006042a6d1da(regime);
                    bencher.iter(|| reference_431f006042a6d1da(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_80111B5B8C7B8350.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_80111b5b8c7b8350(regime);
                    bencher.iter(|| native_80111b5b8c7b8350(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_80111B5B8C7B8350.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_80111b5b8c7b8350(regime);
                    bencher.iter(|| rust_80111b5b8c7b8350(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_80111B5B8C7B8350.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_80111b5b8c7b8350(regime);
                    bencher.iter(|| reference_80111b5b8c7b8350(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D8FC8E5ADA4C943C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d8fc8e5ada4c943c(regime);
                    bencher.iter(|| native_d8fc8e5ada4c943c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D8FC8E5ADA4C943C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d8fc8e5ada4c943c(regime);
                    bencher.iter(|| rust_d8fc8e5ada4c943c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D8FC8E5ADA4C943C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d8fc8e5ada4c943c(regime);
                    bencher.iter(|| reference_d8fc8e5ada4c943c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_2F6224BFAD0C3213.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_2f6224bfad0c3213(regime);
                    bencher.iter(|| native_2f6224bfad0c3213(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2F6224BFAD0C3213.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2f6224bfad0c3213(regime);
                    bencher.iter(|| rust_2f6224bfad0c3213(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2F6224BFAD0C3213.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2f6224bfad0c3213(regime);
                    bencher.iter(|| reference_2f6224bfad0c3213(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_9613000C269F2B4A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_9613000c269f2b4a(regime);
                    bencher.iter(|| native_9613000c269f2b4a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9613000C269F2B4A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9613000c269f2b4a(regime);
                    bencher.iter(|| rust_9613000c269f2b4a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9613000C269F2B4A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9613000c269f2b4a(regime);
                    bencher.iter(|| reference_9613000c269f2b4a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_61AA19BB140D9D6F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_61aa19bb140d9d6f(regime);
                    bencher.iter(|| native_61aa19bb140d9d6f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_61AA19BB140D9D6F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_61aa19bb140d9d6f(regime);
                    bencher.iter(|| rust_61aa19bb140d9d6f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_61AA19BB140D9D6F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_61aa19bb140d9d6f(regime);
                    bencher.iter(|| reference_61aa19bb140d9d6f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_CCB2A1D8CBD7FA75.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ccb2a1d8cbd7fa75(regime);
                    bencher.iter(|| native_ccb2a1d8cbd7fa75(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CCB2A1D8CBD7FA75.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ccb2a1d8cbd7fa75(regime);
                    bencher.iter(|| rust_ccb2a1d8cbd7fa75(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CCB2A1D8CBD7FA75.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ccb2a1d8cbd7fa75(regime);
                    bencher.iter(|| reference_ccb2a1d8cbd7fa75(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F66FED53E24AAB29.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f66fed53e24aab29(regime);
                    bencher.iter(|| native_f66fed53e24aab29(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F66FED53E24AAB29.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f66fed53e24aab29(regime);
                    bencher.iter(|| rust_f66fed53e24aab29(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F66FED53E24AAB29.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f66fed53e24aab29(regime);
                    bencher.iter(|| reference_f66fed53e24aab29(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_BF54E0CA176EEFC0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_bf54e0ca176eefc0(regime);
                    bencher.iter(|| native_bf54e0ca176eefc0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BF54E0CA176EEFC0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_bf54e0ca176eefc0(regime);
                    bencher.iter(|| rust_bf54e0ca176eefc0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BF54E0CA176EEFC0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_bf54e0ca176eefc0(regime);
                    bencher.iter(|| reference_bf54e0ca176eefc0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_0AB19F3FD85EFE8C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_0ab19f3fd85efe8c(regime);
                    bencher.iter(|| native_0ab19f3fd85efe8c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0AB19F3FD85EFE8C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0ab19f3fd85efe8c(regime);
                    bencher.iter(|| rust_0ab19f3fd85efe8c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0AB19F3FD85EFE8C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0ab19f3fd85efe8c(regime);
                    bencher.iter(|| reference_0ab19f3fd85efe8c(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_ABAD84EAF03C74A8 , RUST_ABAD84EAF03C74A8 , REFERENCE_ABAD84EAF03C74A8 , NATIVE_37A42C341076A84F , RUST_37A42C341076A84F , REFERENCE_37A42C341076A84F , NATIVE_B8D39269B78C1B31 , RUST_B8D39269B78C1B31 , REFERENCE_B8D39269B78C1B31 , NATIVE_BA41A7430BB7C90A , RUST_BA41A7430BB7C90A , REFERENCE_BA41A7430BB7C90A , NATIVE_55CE5995D56E296C , RUST_55CE5995D56E296C , REFERENCE_55CE5995D56E296C , NATIVE_1A7D49B450621CE9 , RUST_1A7D49B450621CE9 , REFERENCE_1A7D49B450621CE9 , NATIVE_5A814D294D194510 , RUST_5A814D294D194510 , REFERENCE_5A814D294D194510 , NATIVE_A258133D3C9920C0 , RUST_A258133D3C9920C0 , REFERENCE_A258133D3C9920C0 , NATIVE_F4531C80169BBCD7 , RUST_F4531C80169BBCD7 , REFERENCE_F4531C80169BBCD7 , NATIVE_3BDF4AC3C30CE03E , RUST_3BDF4AC3C30CE03E , REFERENCE_3BDF4AC3C30CE03E , NATIVE_4A822C504019E015 , RUST_4A822C504019E015 , REFERENCE_4A822C504019E015 , NATIVE_3FF5648C7727BD17 , RUST_3FF5648C7727BD17 , REFERENCE_3FF5648C7727BD17 , NATIVE_492C4F0E84869BB9 , RUST_492C4F0E84869BB9 , REFERENCE_492C4F0E84869BB9 , NATIVE_6827BC26A05D4DEE , RUST_6827BC26A05D4DEE , REFERENCE_6827BC26A05D4DEE , NATIVE_DD0D4279B00FC1AF , RUST_DD0D4279B00FC1AF , REFERENCE_DD0D4279B00FC1AF , NATIVE_41C38D8C2652D341 , RUST_41C38D8C2652D341 , REFERENCE_41C38D8C2652D341 , NATIVE_B5F3A7DF7F1398CC , RUST_B5F3A7DF7F1398CC , REFERENCE_B5F3A7DF7F1398CC , NATIVE_25582C5F37493E9B , RUST_25582C5F37493E9B , REFERENCE_25582C5F37493E9B , NATIVE_EB4830FC01C0333A , RUST_EB4830FC01C0333A , REFERENCE_EB4830FC01C0333A , NATIVE_04086235CA2C8B24 , RUST_04086235CA2C8B24 , REFERENCE_04086235CA2C8B24 , NATIVE_23D8372CA00F1FEA , RUST_23D8372CA00F1FEA , REFERENCE_23D8372CA00F1FEA , NATIVE_A5B3B6EFA074C69E , RUST_A5B3B6EFA074C69E , REFERENCE_A5B3B6EFA074C69E , NATIVE_431F006042A6D1DA , RUST_431F006042A6D1DA , REFERENCE_431F006042A6D1DA , NATIVE_80111B5B8C7B8350 , RUST_80111B5B8C7B8350 , REFERENCE_80111B5B8C7B8350 , NATIVE_D8FC8E5ADA4C943C , RUST_D8FC8E5ADA4C943C , REFERENCE_D8FC8E5ADA4C943C , NATIVE_2F6224BFAD0C3213 , RUST_2F6224BFAD0C3213 , REFERENCE_2F6224BFAD0C3213 , NATIVE_9613000C269F2B4A , RUST_9613000C269F2B4A , REFERENCE_9613000C269F2B4A , NATIVE_61AA19BB140D9D6F , RUST_61AA19BB140D9D6F , REFERENCE_61AA19BB140D9D6F , NATIVE_CCB2A1D8CBD7FA75 , RUST_CCB2A1D8CBD7FA75 , REFERENCE_CCB2A1D8CBD7FA75 , NATIVE_F66FED53E24AAB29 , RUST_F66FED53E24AAB29 , REFERENCE_F66FED53E24AAB29 , NATIVE_BF54E0CA176EEFC0 , RUST_BF54E0CA176EEFC0 , REFERENCE_BF54E0CA176EEFC0 , NATIVE_0AB19F3FD85EFE8C , RUST_0AB19F3FD85EFE8C , REFERENCE_0AB19F3FD85EFE8C] , } , } ,);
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
