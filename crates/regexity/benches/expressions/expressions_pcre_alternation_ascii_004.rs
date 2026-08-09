//! Count workloads for related pcre expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_pcre_alternation_ascii_004";
regexity::regex!(
    Native0,
    "12\\.5\\.0\\.24(21|22|23|24|25|26|27|28|29|30|31|33|34)",
    dialect = Pcre
);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(
    Rust0,
    "12\\.5\\.0\\.24(21|22|23|24|25|26|27|28|29|30|31|33|34)",
    dialect = Rust
);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(Native1, "src=[\"'](data|&)", dialect = Pcre);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "src=[\"'](data|&)", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(Native2, "U[A-Z][A-Z](7|8|16|32)(BE|LE)*", dialect = Pcre);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, "U[A-Z][A-Z](7|8|16|32)(BE|LE)*", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(Native3, "src=\"(\\.\\.\\/|\\.\\/)+", dialect = Pcre);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Rust3, "src=\"(\\.\\.\\/|\\.\\/)+", dialect = Rust);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(
    Native4,
    "bundler(/(?:runtime|inline))?\\.rb",
    dialect = Pcre
);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Rust4, "bundler(/(?:runtime|inline))?\\.rb", dialect = Rust);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(
    Native5,
    "Ubuntu(-Server)? (14|16|18|20|22|24)\\.04",
    dialect = Pcre
);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(
    Rust5,
    "Ubuntu(-Server)? (14|16|18|20|22|24)\\.04",
    dialect = Rust
);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(
    Native6,
    "; {0,2}([Ff]olio ?100)(?: Build|\\) AppleWebKit)",
    dialect = Pcre
);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(
    Rust6,
    "; {0,2}([Ff]olio ?100)(?: Build|\\) AppleWebKit)",
    dialect = Rust
);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(
    Native7,
    "; {0,2}([Ss]treak ?7)(?: Build|\\) AppleWebKit)",
    dialect = Pcre
);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(
    Rust7,
    "; {0,2}([Ss]treak ?7)(?: Build|\\) AppleWebKit)",
    dialect = Rust
);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(
    Native8,
    "; {0,2}(A10 [Bb]asic2?)(?: Build|\\) AppleWebKit)",
    dialect = Pcre
);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(
    Rust8,
    "; {0,2}(A10 [Bb]asic2?)(?: Build|\\) AppleWebKit)",
    dialect = Rust
);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(
    Native9,
    "; {0,2}(TPC[0-9]{4,5})(?: Build|\\) AppleWebKit)",
    dialect = Pcre
);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(
    Rust9,
    "; {0,2}(TPC[0-9]{4,5})(?: Build|\\) AppleWebKit)",
    dialect = Rust
);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(
    Native10,
    "; {0,2}(G100W?)(?: Build|\\) AppleWebKit)",
    dialect = Pcre
);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(
    Rust10,
    "; {0,2}(G100W?)(?: Build|\\) AppleWebKit)",
    dialect = Rust
);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(
    Native11,
    "; {0,2}(X-?5|X-?3)(?: Build|\\) AppleWebKit)",
    dialect = Pcre
);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(
    Rust11,
    "; {0,2}(X-?5|X-?3)(?: Build|\\) AppleWebKit)",
    dialect = Rust
);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(
    Native12,
    "; {0,2}(ISW?[0-9]{2}[A-Z]{0,2})(?: Build|\\) AppleWebKit)",
    dialect = Pcre
);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(
    Rust12,
    "; {0,2}(ISW?[0-9]{2}[A-Z]{0,2})(?: Build|\\) AppleWebKit)",
    dialect = Rust
);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(
    Native13,
    "; {0,2}(one ?touch) (EVO7|T10|T20)(?: Build|\\) AppleWebKit)",
    dialect = Pcre
);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(
    Rust13,
    "; {0,2}(one ?touch) (EVO7|T10|T20)(?: Build|\\) AppleWebKit)",
    dialect = Rust
);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(
    Native14,
    "; {0,2}(SBM(?:003SH|005SH|006SH|007SH|102SH)) Build",
    dialect = Pcre
);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(
    Rust14,
    "; {0,2}(SBM(?:003SH|005SH|006SH|007SH|102SH)) Build",
    dialect = Rust
);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(
    Native15,
    "; {0,2}(AN(?:7|8|9|10|13)[A-Z0-9]{1,4})(?: Build|\\) AppleWebKit)",
    dialect = Pcre
);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(
    Rust15,
    "; {0,2}(AN(?:7|8|9|10|13)[A-Z0-9]{1,4})(?: Build|\\) AppleWebKit)",
    dialect = Rust
);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(
    Native16,
    "; {0,2}((?:HUAWEI|Huawei)[ \\-]?)(MediaPad) Build",
    dialect = Pcre
);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(
    Rust16,
    "; {0,2}((?:HUAWEI|Huawei)[ \\-]?)(MediaPad) Build",
    dialect = Rust
);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(
    Native17,
    "; {0,2}((?:ADR8995|ADR910L|ADR930L|ADR930VW|PTL21|P8000)(?: 4G|)) Build/",
    dialect = Pcre
);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(
    Rust17,
    "; {0,2}((?:ADR8995|ADR910L|ADR930L|ADR930VW|PTL21|P8000)(?: 4G|)) Build/",
    dialect = Rust
);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(
    Native18,
    "; {0,2}((?:SCH|SGH|SHV|SHW|SPH|SC|SM)\\-[A-Za-z0-9]{5,6})[\\)]",
    dialect = Pcre
);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(
    Rust18,
    "; {0,2}((?:SCH|SGH|SHV|SHW|SPH|SC|SM)\\-[A-Za-z0-9]{5,6})[\\)]",
    dialect = Rust
);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(
    Native19,
    "; {0,2}(Sony)([A-Za-z0-9\\-]+)(?: Build|\\) AppleWebKit)",
    dialect = Pcre
);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(
    Rust19,
    "; {0,2}(Sony)([A-Za-z0-9\\-]+)(?: Build|\\) AppleWebKit)",
    dialect = Rust
);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(
    Native20,
    "; {0,2}(XCD)[ _]?(28|35)(?: Build|\\) AppleWebKit)",
    dialect = Pcre
);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(
    Rust20,
    "; {0,2}(XCD)[ _]?(28|35)(?: Build|\\) AppleWebKit)",
    dialect = Rust
);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(
    Native21,
    "; {0,2}(TAB) ?([78][12]4)(?: Build|\\) AppleWebKit)",
    dialect = Pcre
);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(
    Rust21,
    "; {0,2}(TAB) ?([78][12]4)(?: Build|\\) AppleWebKit)",
    dialect = Rust
);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(
    Native22,
    "; {0,2}(PAD) ?(100[12])(?: Build|\\) AppleWebKit)",
    dialect = Pcre
);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(
    Rust22,
    "; {0,2}(PAD) ?(100[12])(?: Build|\\) AppleWebKit)",
    dialect = Rust
);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(
    Native23,
    "; {0,2}(SELECT) ?(7)(?: Build|\\) AppleWebKit)",
    dialect = Pcre
);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(
    Rust23,
    "; {0,2}(SELECT) ?(7)(?: Build|\\) AppleWebKit)",
    dialect = Rust
);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(
    Native24,
    "; {0,2}(PEDI)_(PLUS)_(W)(?: Build|\\) AppleWebKit)",
    dialect = Pcre
);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(
    Rust24,
    "; {0,2}(PEDI)_(PLUS)_(W)(?: Build|\\) AppleWebKit)",
    dialect = Rust
);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(Native25, "; {0,2}(MIX) (Build|MIUI)/", dialect = Pcre);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(Rust25, "; {0,2}(MIX) (Build|MIUI)/", dialect = Rust);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(
    Native26,
    "; {0,2}(IS12F)(?: Build|\\) AppleWebKit)",
    dialect = Pcre
);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(
    Rust26,
    "; {0,2}(IS12F)(?: Build|\\) AppleWebKit)",
    dialect = Rust
);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(
    Native27,
    "; {0,2}(IS11PT)(?: Build|\\) AppleWebKit)",
    dialect = Pcre
);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(
    Rust27,
    "; {0,2}(IS11PT)(?: Build|\\) AppleWebKit)",
    dialect = Rust
);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(
    Native28,
    "; {0,2}(IS12S)(?: Build|\\) AppleWebKit)",
    dialect = Pcre
);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(
    Rust28,
    "; {0,2}(IS12S)(?: Build|\\) AppleWebKit)",
    dialect = Rust
);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(
    Native29,
    "; {0,2}(T-Hub2)(?: Build|\\) AppleWebKit)",
    dialect = Pcre
);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(
    Rust29,
    "; {0,2}(T-Hub2)(?: Build|\\) AppleWebKit)",
    dialect = Rust
);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(
    Native30,
    "; {0,2}(M702pro)(?: Build|\\) AppleWebKit)",
    dialect = Pcre
);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(
    Rust30,
    "; {0,2}(M702pro)(?: Build|\\) AppleWebKit)",
    dialect = Rust
);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(
    Native31,
    "; {0,2}(Garminfone)(?: Build|\\) AppleWebKit)",
    dialect = Pcre
);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(
    Rust31,
    "; {0,2}(Garminfone)(?: Build|\\) AppleWebKit)",
    dialect = Rust
);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 3695usize,
        id: "ac212fc42adb8317",
        pattern: "12\\.5\\.0\\.24(21|22|23|24|25|26|27|28|29|30|31|33|34)",
        engine: "YARA regex",
        url: "https://github.com/Neo23x0/signature-base/blob/e737ebd96c27a52ee99485d4d3e02e9c256d1d3a/yara/threat_compromised_daemon_tools_lite_may26.yar",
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
        index: 13766usize,
        id: "c32209ee9904e558",
        pattern: "src=[\"'](data|&)",
        engine: "Ruby Onigmo",
        url: "https://github.com/forem/forem/blob/e42bbe20603b18de948f38532650e7a11694af92/app/services/markdown_processor/parser.rb",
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
        index: 5209usize,
        id: "ec743c46d9af1f57",
        pattern: "U[A-Z][A-Z](7|8|16|32)(BE|LE)*",
        engine: "PHP PCRE2",
        url: "https://github.com/roundcube/roundcubemail/blob/3283b0e9e86f38e73d8f3736857d48ab9c175867/program/lib/Roundcube/rcube_charset.php",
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
        index: 13761usize,
        id: "ef32dc30ea82344e",
        pattern: "src=\"(\\.\\.\\/|\\.\\/)+",
        engine: "PHP PCRE2",
        url: "https://github.com/PrestaShop/PrestaShop/blob/240824bcc7d68af4651202816394296651ab013d/src/Core/Image/Parser/ImageTagSourceParser.php",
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
        index: 13124usize,
        id: "79f12e15164f1025",
        pattern: "bundler(/(?:runtime|inline))?\\.rb",
        engine: "Ruby Onigmo",
        url: "https://github.com/sinatra/sinatra/blob/cb22afd7902b566b6eaba6c4ea89739494a65d12/lib/sinatra/base.rb",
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
        index: 5210usize,
        id: "0e43215ab269ff46",
        pattern: "Ubuntu(-Server)? (14|16|18|20|22|24)\\.04",
        engine: "Ruby Onigmo",
        url: "https://github.com/Homebrew/brew/blob/129222b69eba9db6099742c4d1fd3ff49866b452/Library/Homebrew/dev-cmd/formula-analytics.rb",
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
        index: 4120usize,
        id: "9833e4c00741cc1b",
        pattern: "; {0,2}([Ff]olio ?100)(?: Build|\\) AppleWebKit)",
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
        index: 4121usize,
        id: "b5f0c40ea530e961",
        pattern: "; {0,2}([Ss]treak ?7)(?: Build|\\) AppleWebKit)",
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
        index: 3865usize,
        id: "d13f901e0aa21eb7",
        pattern: "; {0,2}(A10 [Bb]asic2?)(?: Build|\\) AppleWebKit)",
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
        index: 4094usize,
        id: "58fa737e6d625c8c",
        pattern: "; {0,2}(TPC[0-9]{4,5})(?: Build|\\) AppleWebKit)",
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
        index: 3927usize,
        id: "67887c184192f768",
        pattern: "; {0,2}(G100W?)(?: Build|\\) AppleWebKit)",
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
        index: 4106usize,
        id: "3754fd2b7c901da6",
        pattern: "; {0,2}(X-?5|X-?3)(?: Build|\\) AppleWebKit)",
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
        index: 3972usize,
        id: "8b386b025a300d36",
        pattern: "; {0,2}(ISW?[0-9]{2}[A-Z]{0,2})(?: Build|\\) AppleWebKit)",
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
        index: 4144usize,
        id: "ff254f8a8f0ccd5f",
        pattern: "; {0,2}(one ?touch) (EVO7|T10|T20)(?: Build|\\) AppleWebKit)",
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
        index: 4050usize,
        id: "f94c0a89ba2948d4",
        pattern: "; {0,2}(SBM(?:003SH|005SH|006SH|007SH|102SH)) Build",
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
        index: 3882usize,
        id: "032990ea37f41b5b",
        pattern: "; {0,2}(AN(?:7|8|9|10|13)[A-Z0-9]{1,4})(?: Build|\\) AppleWebKit)",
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
        index: 3789usize,
        id: "78d706aafe285899",
        pattern: "; {0,2}((?:HUAWEI|Huawei)[ \\-]?)(MediaPad) Build",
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
        index: 3779usize,
        id: "7cf040e65dd1dff2",
        pattern: "; {0,2}((?:ADR8995|ADR910L|ADR930L|ADR930VW|PTL21|P8000)(?: 4G|)) Build/",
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
        index: 3795usize,
        id: "98a2f5af8df678cc",
        pattern: "; {0,2}((?:SCH|SGH|SHV|SHW|SPH|SC|SM)\\-[A-Za-z0-9]{5,6})[\\)]",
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
        index: 4069usize,
        id: "449117e9c17aadee",
        pattern: "; {0,2}(Sony)([A-Za-z0-9\\-]+)(?: Build|\\) AppleWebKit)",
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
        index: 4108usize,
        id: "f832e962d867fe7e",
        pattern: "; {0,2}(XCD)[ _]?(28|35)(?: Build|\\) AppleWebKit)",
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
        index: 4081usize,
        id: "575712a3cf637115",
        pattern: "; {0,2}(TAB) ?([78][12]4)(?: Build|\\) AppleWebKit)",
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
        index: 4030usize,
        id: "fa7758297a18828d",
        pattern: "; {0,2}(PAD) ?(100[12])(?: Build|\\) AppleWebKit)",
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
        index: 4052usize,
        id: "a88851acdc46fb91",
        pattern: "; {0,2}(SELECT) ?(7)(?: Build|\\) AppleWebKit)",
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
        index: 4033usize,
        id: "46a5bc91eeb83e7b",
        pattern: "; {0,2}(PEDI)_(PLUS)_(W)(?: Build|\\) AppleWebKit)",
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
        index: 3998usize,
        id: "a558f84be800646b",
        pattern: "; {0,2}(MIX) (Build|MIUI)/",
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
        index: 3962usize,
        id: "01a1e3ffc6f7e761",
        pattern: "; {0,2}(IS12F)(?: Build|\\) AppleWebKit)",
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
        index: 3960usize,
        id: "1a239b9830a6bab0",
        pattern: "; {0,2}(IS11PT)(?: Build|\\) AppleWebKit)",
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
        index: 3964usize,
        id: "1cc15a978a3912f2",
        pattern: "; {0,2}(IS12S)(?: Build|\\) AppleWebKit)",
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
        index: 4072usize,
        id: "20b9567f540ba132",
        pattern: "; {0,2}(T-Hub2)(?: Build|\\) AppleWebKit)",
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
        index: 3993usize,
        id: "269ef7aebf6af28b",
        pattern: "; {0,2}(M702pro)(?: Build|\\) AppleWebKit)",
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
        index: 3934usize,
        id: "341db9e07debefe6",
        pattern: "; {0,2}(Garminfone)(?: Build|\\) AppleWebKit)",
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
    fn setup_native_ac212fc42adb8317(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_AC212FC42ADB8317,
        GROUP_NAME,
        "count_pcre_12_5_0_24_ac212fc42adb8317"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ac212fc42adb8317)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ac212fc42adb8317)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ac212fc42adb8317)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ac212fc42adb8317)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ac212fc42adb8317)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ac212fc42adb8317)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ac212fc42adb8317)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ac212fc42adb8317)]
    #[bench::space_run(args = (8usize), setup = setup_native_ac212fc42adb8317)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ac212fc42adb8317)]
    #[bench::alternating(args = (10usize), setup = setup_native_ac212fc42adb8317)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ac212fc42adb8317)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ac212fc42adb8317)]
    fn native_ac212fc42adb8317(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ac212fc42adb8317"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ac212fc42adb8317(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_AC212FC42ADB8317,
        GROUP_NAME,
        "count_rust_12_5_0_24_ac212fc42adb8317"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ac212fc42adb8317)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ac212fc42adb8317)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ac212fc42adb8317)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ac212fc42adb8317)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ac212fc42adb8317)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ac212fc42adb8317)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ac212fc42adb8317)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ac212fc42adb8317)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ac212fc42adb8317)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ac212fc42adb8317)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ac212fc42adb8317)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ac212fc42adb8317)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ac212fc42adb8317)]
    fn rust_ac212fc42adb8317(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ac212fc42adb8317"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ac212fc42adb8317(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_AC212FC42ADB8317,
        GROUP_NAME,
        "count_rust_12_5_0_24_ac212fc42adb8317"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ac212fc42adb8317)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ac212fc42adb8317)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ac212fc42adb8317)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ac212fc42adb8317)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ac212fc42adb8317)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ac212fc42adb8317)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ac212fc42adb8317)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ac212fc42adb8317)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ac212fc42adb8317)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ac212fc42adb8317)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ac212fc42adb8317)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ac212fc42adb8317)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ac212fc42adb8317)]
    fn reference_ac212fc42adb8317(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ac212fc42adb8317"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c32209ee9904e558(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C32209EE9904E558,
        GROUP_NAME,
        "count_rust_src_data_c32209ee9904e558"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c32209ee9904e558)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c32209ee9904e558)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c32209ee9904e558)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c32209ee9904e558)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c32209ee9904e558)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c32209ee9904e558)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c32209ee9904e558)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c32209ee9904e558)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c32209ee9904e558)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c32209ee9904e558)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c32209ee9904e558)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c32209ee9904e558)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c32209ee9904e558)]
    fn rust_c32209ee9904e558(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c32209ee9904e558"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c32209ee9904e558(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C32209EE9904E558,
        GROUP_NAME,
        "count_rust_src_data_c32209ee9904e558"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c32209ee9904e558)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c32209ee9904e558)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c32209ee9904e558)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c32209ee9904e558)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c32209ee9904e558)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c32209ee9904e558)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c32209ee9904e558)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c32209ee9904e558)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c32209ee9904e558)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c32209ee9904e558)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c32209ee9904e558)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c32209ee9904e558)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c32209ee9904e558)]
    fn reference_c32209ee9904e558(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c32209ee9904e558"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ec743c46d9af1f57(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_EC743C46D9AF1F57,
        GROUP_NAME,
        "count_pcre_u_a_z_a_ec743c46d9af1f57"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ec743c46d9af1f57)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ec743c46d9af1f57)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ec743c46d9af1f57)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ec743c46d9af1f57)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ec743c46d9af1f57)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ec743c46d9af1f57)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ec743c46d9af1f57)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ec743c46d9af1f57)]
    #[bench::space_run(args = (8usize), setup = setup_native_ec743c46d9af1f57)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ec743c46d9af1f57)]
    #[bench::alternating(args = (10usize), setup = setup_native_ec743c46d9af1f57)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ec743c46d9af1f57)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ec743c46d9af1f57)]
    fn native_ec743c46d9af1f57(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ec743c46d9af1f57"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ec743c46d9af1f57(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_EC743C46D9AF1F57,
        GROUP_NAME,
        "count_rust_u_a_z_a_ec743c46d9af1f57"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ec743c46d9af1f57)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ec743c46d9af1f57)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ec743c46d9af1f57)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ec743c46d9af1f57)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ec743c46d9af1f57)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ec743c46d9af1f57)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ec743c46d9af1f57)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ec743c46d9af1f57)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ec743c46d9af1f57)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ec743c46d9af1f57)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ec743c46d9af1f57)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ec743c46d9af1f57)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ec743c46d9af1f57)]
    fn rust_ec743c46d9af1f57(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ec743c46d9af1f57"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ec743c46d9af1f57(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_EC743C46D9AF1F57,
        GROUP_NAME,
        "count_rust_u_a_z_a_ec743c46d9af1f57"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ec743c46d9af1f57)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ec743c46d9af1f57)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ec743c46d9af1f57)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ec743c46d9af1f57)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ec743c46d9af1f57)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ec743c46d9af1f57)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ec743c46d9af1f57)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ec743c46d9af1f57)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ec743c46d9af1f57)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ec743c46d9af1f57)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ec743c46d9af1f57)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ec743c46d9af1f57)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ec743c46d9af1f57)]
    fn reference_ec743c46d9af1f57(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ec743c46d9af1f57"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ef32dc30ea82344e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_EF32DC30EA82344E, GROUP_NAME, "count_rust_src_ef32dc30ea82344e")]
    #[bench::empty(args = (0usize), setup = setup_rust_ef32dc30ea82344e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ef32dc30ea82344e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ef32dc30ea82344e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ef32dc30ea82344e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ef32dc30ea82344e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ef32dc30ea82344e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ef32dc30ea82344e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ef32dc30ea82344e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ef32dc30ea82344e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ef32dc30ea82344e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ef32dc30ea82344e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ef32dc30ea82344e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ef32dc30ea82344e)]
    fn rust_ef32dc30ea82344e(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ef32dc30ea82344e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ef32dc30ea82344e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_EF32DC30EA82344E,
        GROUP_NAME,
        "count_rust_src_ef32dc30ea82344e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ef32dc30ea82344e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ef32dc30ea82344e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ef32dc30ea82344e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ef32dc30ea82344e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ef32dc30ea82344e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ef32dc30ea82344e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ef32dc30ea82344e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ef32dc30ea82344e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ef32dc30ea82344e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ef32dc30ea82344e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ef32dc30ea82344e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ef32dc30ea82344e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ef32dc30ea82344e)]
    fn reference_ef32dc30ea82344e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ef32dc30ea82344e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_79f12e15164f1025(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_79F12E15164F1025,
        GROUP_NAME,
        "count_rust_bundler_runtime_inline_rb_79f12e15164f1025"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_79f12e15164f1025)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_79f12e15164f1025)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_79f12e15164f1025)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_79f12e15164f1025)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_79f12e15164f1025)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_79f12e15164f1025)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_79f12e15164f1025)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_79f12e15164f1025)]
    #[bench::space_run(args = (8usize), setup = setup_rust_79f12e15164f1025)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_79f12e15164f1025)]
    #[bench::alternating(args = (10usize), setup = setup_rust_79f12e15164f1025)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_79f12e15164f1025)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_79f12e15164f1025)]
    fn rust_79f12e15164f1025(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_79f12e15164f1025"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_79f12e15164f1025(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_79F12E15164F1025,
        GROUP_NAME,
        "count_rust_bundler_runtime_inline_rb_79f12e15164f1025"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_79f12e15164f1025)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_79f12e15164f1025)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_79f12e15164f1025)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_79f12e15164f1025)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_79f12e15164f1025)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_79f12e15164f1025)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_79f12e15164f1025)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_79f12e15164f1025)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_79f12e15164f1025)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_79f12e15164f1025)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_79f12e15164f1025)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_79f12e15164f1025)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_79f12e15164f1025)]
    fn reference_79f12e15164f1025(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_79f12e15164f1025"
        );
        std::hint::black_box(result)
    }
    fn setup_native_0e43215ab269ff46(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_0E43215AB269FF46,
        GROUP_NAME,
        "count_pcre_ubuntu_server_14_16_0e43215ab269ff46"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_0e43215ab269ff46)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_0e43215ab269ff46)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_0e43215ab269ff46)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_0e43215ab269ff46)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_0e43215ab269ff46)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_0e43215ab269ff46)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_0e43215ab269ff46)]
    #[bench::zero_run(args = (7usize), setup = setup_native_0e43215ab269ff46)]
    #[bench::space_run(args = (8usize), setup = setup_native_0e43215ab269ff46)]
    #[bench::newline_run(args = (9usize), setup = setup_native_0e43215ab269ff46)]
    #[bench::alternating(args = (10usize), setup = setup_native_0e43215ab269ff46)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_0e43215ab269ff46)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_0e43215ab269ff46)]
    fn native_0e43215ab269ff46(input: support::Input) -> usize {
        let result = native_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_0e43215ab269ff46"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0e43215ab269ff46(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0E43215AB269FF46,
        GROUP_NAME,
        "count_rust_ubuntu_server_14_16_0e43215ab269ff46"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0e43215ab269ff46)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0e43215ab269ff46)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0e43215ab269ff46)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0e43215ab269ff46)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0e43215ab269ff46)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0e43215ab269ff46)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0e43215ab269ff46)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0e43215ab269ff46)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0e43215ab269ff46)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0e43215ab269ff46)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0e43215ab269ff46)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0e43215ab269ff46)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0e43215ab269ff46)]
    fn rust_0e43215ab269ff46(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0e43215ab269ff46"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0e43215ab269ff46(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0E43215AB269FF46,
        GROUP_NAME,
        "count_rust_ubuntu_server_14_16_0e43215ab269ff46"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0e43215ab269ff46)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0e43215ab269ff46)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0e43215ab269ff46)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0e43215ab269ff46)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0e43215ab269ff46)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0e43215ab269ff46)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0e43215ab269ff46)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0e43215ab269ff46)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0e43215ab269ff46)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0e43215ab269ff46)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0e43215ab269ff46)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0e43215ab269ff46)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0e43215ab269ff46)]
    fn reference_0e43215ab269ff46(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0e43215ab269ff46"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9833e4c00741cc1b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9833E4C00741CC1B,
        GROUP_NAME,
        "count_rust_0_2_ff_olio_9833e4c00741cc1b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9833e4c00741cc1b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9833e4c00741cc1b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9833e4c00741cc1b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9833e4c00741cc1b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9833e4c00741cc1b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9833e4c00741cc1b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9833e4c00741cc1b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9833e4c00741cc1b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9833e4c00741cc1b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9833e4c00741cc1b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9833e4c00741cc1b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9833e4c00741cc1b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9833e4c00741cc1b)]
    fn rust_9833e4c00741cc1b(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9833e4c00741cc1b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9833e4c00741cc1b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9833E4C00741CC1B,
        GROUP_NAME,
        "count_rust_0_2_ff_olio_9833e4c00741cc1b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9833e4c00741cc1b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9833e4c00741cc1b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9833e4c00741cc1b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9833e4c00741cc1b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9833e4c00741cc1b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9833e4c00741cc1b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9833e4c00741cc1b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9833e4c00741cc1b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9833e4c00741cc1b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9833e4c00741cc1b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9833e4c00741cc1b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9833e4c00741cc1b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9833e4c00741cc1b)]
    fn reference_9833e4c00741cc1b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9833e4c00741cc1b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b5f0c40ea530e961(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B5F0C40EA530E961,
        GROUP_NAME,
        "count_rust_0_2_ss_treak_b5f0c40ea530e961"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b5f0c40ea530e961)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b5f0c40ea530e961)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b5f0c40ea530e961)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b5f0c40ea530e961)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b5f0c40ea530e961)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b5f0c40ea530e961)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b5f0c40ea530e961)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b5f0c40ea530e961)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b5f0c40ea530e961)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b5f0c40ea530e961)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b5f0c40ea530e961)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b5f0c40ea530e961)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b5f0c40ea530e961)]
    fn rust_b5f0c40ea530e961(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b5f0c40ea530e961"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b5f0c40ea530e961(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B5F0C40EA530E961,
        GROUP_NAME,
        "count_rust_0_2_ss_treak_b5f0c40ea530e961"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b5f0c40ea530e961)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b5f0c40ea530e961)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b5f0c40ea530e961)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b5f0c40ea530e961)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b5f0c40ea530e961)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b5f0c40ea530e961)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b5f0c40ea530e961)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b5f0c40ea530e961)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b5f0c40ea530e961)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b5f0c40ea530e961)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b5f0c40ea530e961)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b5f0c40ea530e961)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b5f0c40ea530e961)]
    fn reference_b5f0c40ea530e961(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b5f0c40ea530e961"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d13f901e0aa21eb7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D13F901E0AA21EB7,
        GROUP_NAME,
        "count_rust_0_2_a10_bb_d13f901e0aa21eb7"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d13f901e0aa21eb7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d13f901e0aa21eb7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d13f901e0aa21eb7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d13f901e0aa21eb7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d13f901e0aa21eb7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d13f901e0aa21eb7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d13f901e0aa21eb7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d13f901e0aa21eb7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d13f901e0aa21eb7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d13f901e0aa21eb7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d13f901e0aa21eb7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d13f901e0aa21eb7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d13f901e0aa21eb7)]
    fn rust_d13f901e0aa21eb7(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d13f901e0aa21eb7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d13f901e0aa21eb7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D13F901E0AA21EB7,
        GROUP_NAME,
        "count_rust_0_2_a10_bb_d13f901e0aa21eb7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d13f901e0aa21eb7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d13f901e0aa21eb7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d13f901e0aa21eb7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d13f901e0aa21eb7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d13f901e0aa21eb7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d13f901e0aa21eb7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d13f901e0aa21eb7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d13f901e0aa21eb7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d13f901e0aa21eb7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d13f901e0aa21eb7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d13f901e0aa21eb7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d13f901e0aa21eb7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d13f901e0aa21eb7)]
    fn reference_d13f901e0aa21eb7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d13f901e0aa21eb7"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_58fa737e6d625c8c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_58FA737E6D625C8C,
        GROUP_NAME,
        "count_rust_0_2_tpc_0_58fa737e6d625c8c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_58fa737e6d625c8c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_58fa737e6d625c8c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_58fa737e6d625c8c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_58fa737e6d625c8c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_58fa737e6d625c8c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_58fa737e6d625c8c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_58fa737e6d625c8c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_58fa737e6d625c8c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_58fa737e6d625c8c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_58fa737e6d625c8c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_58fa737e6d625c8c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_58fa737e6d625c8c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_58fa737e6d625c8c)]
    fn rust_58fa737e6d625c8c(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_58fa737e6d625c8c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_58fa737e6d625c8c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_58FA737E6D625C8C,
        GROUP_NAME,
        "count_rust_0_2_tpc_0_58fa737e6d625c8c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_58fa737e6d625c8c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_58fa737e6d625c8c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_58fa737e6d625c8c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_58fa737e6d625c8c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_58fa737e6d625c8c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_58fa737e6d625c8c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_58fa737e6d625c8c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_58fa737e6d625c8c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_58fa737e6d625c8c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_58fa737e6d625c8c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_58fa737e6d625c8c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_58fa737e6d625c8c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_58fa737e6d625c8c)]
    fn reference_58fa737e6d625c8c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_58fa737e6d625c8c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_67887c184192f768(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_67887C184192F768,
        GROUP_NAME,
        "count_rust_0_2_g100w_build_67887c184192f768"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_67887c184192f768)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_67887c184192f768)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_67887c184192f768)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_67887c184192f768)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_67887c184192f768)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_67887c184192f768)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_67887c184192f768)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_67887c184192f768)]
    #[bench::space_run(args = (8usize), setup = setup_rust_67887c184192f768)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_67887c184192f768)]
    #[bench::alternating(args = (10usize), setup = setup_rust_67887c184192f768)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_67887c184192f768)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_67887c184192f768)]
    fn rust_67887c184192f768(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_67887c184192f768"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_67887c184192f768(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_67887C184192F768,
        GROUP_NAME,
        "count_rust_0_2_g100w_build_67887c184192f768"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_67887c184192f768)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_67887c184192f768)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_67887c184192f768)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_67887c184192f768)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_67887c184192f768)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_67887c184192f768)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_67887c184192f768)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_67887c184192f768)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_67887c184192f768)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_67887c184192f768)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_67887c184192f768)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_67887c184192f768)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_67887c184192f768)]
    fn reference_67887c184192f768(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_67887c184192f768"
        );
        std::hint::black_box(result)
    }
    fn setup_native_3754fd2b7c901da6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_3754FD2B7C901DA6,
        GROUP_NAME,
        "count_pcre_0_2_x_5_3754fd2b7c901da6"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_3754fd2b7c901da6)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_3754fd2b7c901da6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_3754fd2b7c901da6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_3754fd2b7c901da6)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_3754fd2b7c901da6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_3754fd2b7c901da6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_3754fd2b7c901da6)]
    #[bench::zero_run(args = (7usize), setup = setup_native_3754fd2b7c901da6)]
    #[bench::space_run(args = (8usize), setup = setup_native_3754fd2b7c901da6)]
    #[bench::newline_run(args = (9usize), setup = setup_native_3754fd2b7c901da6)]
    #[bench::alternating(args = (10usize), setup = setup_native_3754fd2b7c901da6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_3754fd2b7c901da6)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_3754fd2b7c901da6)]
    fn native_3754fd2b7c901da6(input: support::Input) -> usize {
        let result = native_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_3754fd2b7c901da6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3754fd2b7c901da6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3754FD2B7C901DA6,
        GROUP_NAME,
        "count_rust_0_2_x_5_3754fd2b7c901da6"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3754fd2b7c901da6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3754fd2b7c901da6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3754fd2b7c901da6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3754fd2b7c901da6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3754fd2b7c901da6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3754fd2b7c901da6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3754fd2b7c901da6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3754fd2b7c901da6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3754fd2b7c901da6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3754fd2b7c901da6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3754fd2b7c901da6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3754fd2b7c901da6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3754fd2b7c901da6)]
    fn rust_3754fd2b7c901da6(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3754fd2b7c901da6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3754fd2b7c901da6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3754FD2B7C901DA6,
        GROUP_NAME,
        "count_rust_0_2_x_5_3754fd2b7c901da6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3754fd2b7c901da6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3754fd2b7c901da6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3754fd2b7c901da6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3754fd2b7c901da6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3754fd2b7c901da6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3754fd2b7c901da6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3754fd2b7c901da6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3754fd2b7c901da6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3754fd2b7c901da6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3754fd2b7c901da6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3754fd2b7c901da6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3754fd2b7c901da6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3754fd2b7c901da6)]
    fn reference_3754fd2b7c901da6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3754fd2b7c901da6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8b386b025a300d36(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8B386B025A300D36,
        GROUP_NAME,
        "count_rust_0_2_isw_0_8b386b025a300d36"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8b386b025a300d36)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8b386b025a300d36)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8b386b025a300d36)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8b386b025a300d36)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8b386b025a300d36)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8b386b025a300d36)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8b386b025a300d36)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8b386b025a300d36)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8b386b025a300d36)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8b386b025a300d36)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8b386b025a300d36)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8b386b025a300d36)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8b386b025a300d36)]
    fn rust_8b386b025a300d36(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8b386b025a300d36"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8b386b025a300d36(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8B386B025A300D36,
        GROUP_NAME,
        "count_rust_0_2_isw_0_8b386b025a300d36"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8b386b025a300d36)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8b386b025a300d36)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8b386b025a300d36)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8b386b025a300d36)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8b386b025a300d36)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8b386b025a300d36)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8b386b025a300d36)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8b386b025a300d36)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8b386b025a300d36)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8b386b025a300d36)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8b386b025a300d36)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8b386b025a300d36)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8b386b025a300d36)]
    fn reference_8b386b025a300d36(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8b386b025a300d36"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ff254f8a8f0ccd5f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_FF254F8A8F0CCD5F,
        GROUP_NAME,
        "count_pcre_0_2_one_touch_ff254f8a8f0ccd5f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ff254f8a8f0ccd5f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ff254f8a8f0ccd5f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ff254f8a8f0ccd5f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ff254f8a8f0ccd5f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ff254f8a8f0ccd5f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ff254f8a8f0ccd5f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ff254f8a8f0ccd5f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ff254f8a8f0ccd5f)]
    #[bench::space_run(args = (8usize), setup = setup_native_ff254f8a8f0ccd5f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ff254f8a8f0ccd5f)]
    #[bench::alternating(args = (10usize), setup = setup_native_ff254f8a8f0ccd5f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ff254f8a8f0ccd5f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ff254f8a8f0ccd5f)]
    fn native_ff254f8a8f0ccd5f(input: support::Input) -> usize {
        let result = native_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ff254f8a8f0ccd5f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ff254f8a8f0ccd5f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_FF254F8A8F0CCD5F,
        GROUP_NAME,
        "count_rust_0_2_one_touch_ff254f8a8f0ccd5f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ff254f8a8f0ccd5f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ff254f8a8f0ccd5f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ff254f8a8f0ccd5f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ff254f8a8f0ccd5f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ff254f8a8f0ccd5f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ff254f8a8f0ccd5f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ff254f8a8f0ccd5f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ff254f8a8f0ccd5f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ff254f8a8f0ccd5f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ff254f8a8f0ccd5f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ff254f8a8f0ccd5f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ff254f8a8f0ccd5f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ff254f8a8f0ccd5f)]
    fn rust_ff254f8a8f0ccd5f(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ff254f8a8f0ccd5f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ff254f8a8f0ccd5f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FF254F8A8F0CCD5F,
        GROUP_NAME,
        "count_rust_0_2_one_touch_ff254f8a8f0ccd5f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ff254f8a8f0ccd5f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ff254f8a8f0ccd5f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ff254f8a8f0ccd5f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ff254f8a8f0ccd5f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ff254f8a8f0ccd5f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ff254f8a8f0ccd5f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ff254f8a8f0ccd5f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ff254f8a8f0ccd5f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ff254f8a8f0ccd5f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ff254f8a8f0ccd5f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ff254f8a8f0ccd5f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ff254f8a8f0ccd5f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ff254f8a8f0ccd5f)]
    fn reference_ff254f8a8f0ccd5f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ff254f8a8f0ccd5f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f94c0a89ba2948d4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F94C0A89BA2948D4,
        GROUP_NAME,
        "count_pcre_0_2_sbm_003sh_f94c0a89ba2948d4"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f94c0a89ba2948d4)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f94c0a89ba2948d4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f94c0a89ba2948d4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f94c0a89ba2948d4)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f94c0a89ba2948d4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f94c0a89ba2948d4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f94c0a89ba2948d4)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f94c0a89ba2948d4)]
    #[bench::space_run(args = (8usize), setup = setup_native_f94c0a89ba2948d4)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f94c0a89ba2948d4)]
    #[bench::alternating(args = (10usize), setup = setup_native_f94c0a89ba2948d4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f94c0a89ba2948d4)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f94c0a89ba2948d4)]
    fn native_f94c0a89ba2948d4(input: support::Input) -> usize {
        let result = native_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f94c0a89ba2948d4"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f94c0a89ba2948d4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F94C0A89BA2948D4,
        GROUP_NAME,
        "count_rust_0_2_sbm_003sh_f94c0a89ba2948d4"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f94c0a89ba2948d4)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f94c0a89ba2948d4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f94c0a89ba2948d4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f94c0a89ba2948d4)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f94c0a89ba2948d4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f94c0a89ba2948d4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f94c0a89ba2948d4)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f94c0a89ba2948d4)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f94c0a89ba2948d4)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f94c0a89ba2948d4)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f94c0a89ba2948d4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f94c0a89ba2948d4)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f94c0a89ba2948d4)]
    fn rust_f94c0a89ba2948d4(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f94c0a89ba2948d4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f94c0a89ba2948d4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F94C0A89BA2948D4,
        GROUP_NAME,
        "count_rust_0_2_sbm_003sh_f94c0a89ba2948d4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f94c0a89ba2948d4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f94c0a89ba2948d4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f94c0a89ba2948d4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f94c0a89ba2948d4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f94c0a89ba2948d4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f94c0a89ba2948d4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f94c0a89ba2948d4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f94c0a89ba2948d4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f94c0a89ba2948d4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f94c0a89ba2948d4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f94c0a89ba2948d4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f94c0a89ba2948d4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f94c0a89ba2948d4)]
    fn reference_f94c0a89ba2948d4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f94c0a89ba2948d4"
        );
        std::hint::black_box(result)
    }
    fn setup_native_032990ea37f41b5b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_032990EA37F41B5B,
        GROUP_NAME,
        "count_pcre_0_2_an_7_032990ea37f41b5b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_032990ea37f41b5b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_032990ea37f41b5b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_032990ea37f41b5b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_032990ea37f41b5b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_032990ea37f41b5b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_032990ea37f41b5b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_032990ea37f41b5b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_032990ea37f41b5b)]
    #[bench::space_run(args = (8usize), setup = setup_native_032990ea37f41b5b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_032990ea37f41b5b)]
    #[bench::alternating(args = (10usize), setup = setup_native_032990ea37f41b5b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_032990ea37f41b5b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_032990ea37f41b5b)]
    fn native_032990ea37f41b5b(input: support::Input) -> usize {
        let result = native_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_032990ea37f41b5b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_032990ea37f41b5b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_032990EA37F41B5B,
        GROUP_NAME,
        "count_rust_0_2_an_7_032990ea37f41b5b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_032990ea37f41b5b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_032990ea37f41b5b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_032990ea37f41b5b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_032990ea37f41b5b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_032990ea37f41b5b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_032990ea37f41b5b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_032990ea37f41b5b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_032990ea37f41b5b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_032990ea37f41b5b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_032990ea37f41b5b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_032990ea37f41b5b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_032990ea37f41b5b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_032990ea37f41b5b)]
    fn rust_032990ea37f41b5b(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_032990ea37f41b5b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_032990ea37f41b5b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_032990EA37F41B5B,
        GROUP_NAME,
        "count_rust_0_2_an_7_032990ea37f41b5b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_032990ea37f41b5b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_032990ea37f41b5b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_032990ea37f41b5b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_032990ea37f41b5b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_032990ea37f41b5b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_032990ea37f41b5b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_032990ea37f41b5b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_032990ea37f41b5b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_032990ea37f41b5b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_032990ea37f41b5b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_032990ea37f41b5b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_032990ea37f41b5b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_032990ea37f41b5b)]
    fn reference_032990ea37f41b5b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_032990ea37f41b5b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_78d706aafe285899(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_78D706AAFE285899,
        GROUP_NAME,
        "count_pcre_0_2_huawei_huawei_78d706aafe285899"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_78d706aafe285899)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_78d706aafe285899)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_78d706aafe285899)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_78d706aafe285899)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_78d706aafe285899)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_78d706aafe285899)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_78d706aafe285899)]
    #[bench::zero_run(args = (7usize), setup = setup_native_78d706aafe285899)]
    #[bench::space_run(args = (8usize), setup = setup_native_78d706aafe285899)]
    #[bench::newline_run(args = (9usize), setup = setup_native_78d706aafe285899)]
    #[bench::alternating(args = (10usize), setup = setup_native_78d706aafe285899)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_78d706aafe285899)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_78d706aafe285899)]
    fn native_78d706aafe285899(input: support::Input) -> usize {
        let result = native_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_78d706aafe285899"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_78d706aafe285899(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_78D706AAFE285899,
        GROUP_NAME,
        "count_rust_0_2_huawei_huawei_78d706aafe285899"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_78d706aafe285899)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_78d706aafe285899)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_78d706aafe285899)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_78d706aafe285899)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_78d706aafe285899)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_78d706aafe285899)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_78d706aafe285899)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_78d706aafe285899)]
    #[bench::space_run(args = (8usize), setup = setup_rust_78d706aafe285899)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_78d706aafe285899)]
    #[bench::alternating(args = (10usize), setup = setup_rust_78d706aafe285899)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_78d706aafe285899)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_78d706aafe285899)]
    fn rust_78d706aafe285899(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_78d706aafe285899"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_78d706aafe285899(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_78D706AAFE285899,
        GROUP_NAME,
        "count_rust_0_2_huawei_huawei_78d706aafe285899"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_78d706aafe285899)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_78d706aafe285899)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_78d706aafe285899)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_78d706aafe285899)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_78d706aafe285899)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_78d706aafe285899)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_78d706aafe285899)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_78d706aafe285899)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_78d706aafe285899)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_78d706aafe285899)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_78d706aafe285899)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_78d706aafe285899)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_78d706aafe285899)]
    fn reference_78d706aafe285899(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_78d706aafe285899"
        );
        std::hint::black_box(result)
    }
    fn setup_native_7cf040e65dd1dff2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_7CF040E65DD1DFF2,
        GROUP_NAME,
        "count_pcre_0_2_adr8995_adr910l_7cf040e65dd1dff2"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_7cf040e65dd1dff2)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_7cf040e65dd1dff2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_7cf040e65dd1dff2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_7cf040e65dd1dff2)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_7cf040e65dd1dff2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_7cf040e65dd1dff2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_7cf040e65dd1dff2)]
    #[bench::zero_run(args = (7usize), setup = setup_native_7cf040e65dd1dff2)]
    #[bench::space_run(args = (8usize), setup = setup_native_7cf040e65dd1dff2)]
    #[bench::newline_run(args = (9usize), setup = setup_native_7cf040e65dd1dff2)]
    #[bench::alternating(args = (10usize), setup = setup_native_7cf040e65dd1dff2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_7cf040e65dd1dff2)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_7cf040e65dd1dff2)]
    fn native_7cf040e65dd1dff2(input: support::Input) -> usize {
        let result = native_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_7cf040e65dd1dff2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7cf040e65dd1dff2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7CF040E65DD1DFF2,
        GROUP_NAME,
        "count_rust_0_2_adr8995_adr910l_7cf040e65dd1dff2"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7cf040e65dd1dff2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7cf040e65dd1dff2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7cf040e65dd1dff2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7cf040e65dd1dff2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7cf040e65dd1dff2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7cf040e65dd1dff2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7cf040e65dd1dff2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7cf040e65dd1dff2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7cf040e65dd1dff2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7cf040e65dd1dff2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7cf040e65dd1dff2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7cf040e65dd1dff2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7cf040e65dd1dff2)]
    fn rust_7cf040e65dd1dff2(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7cf040e65dd1dff2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7cf040e65dd1dff2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7CF040E65DD1DFF2,
        GROUP_NAME,
        "count_rust_0_2_adr8995_adr910l_7cf040e65dd1dff2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7cf040e65dd1dff2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7cf040e65dd1dff2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7cf040e65dd1dff2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7cf040e65dd1dff2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7cf040e65dd1dff2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7cf040e65dd1dff2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7cf040e65dd1dff2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7cf040e65dd1dff2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7cf040e65dd1dff2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7cf040e65dd1dff2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7cf040e65dd1dff2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7cf040e65dd1dff2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7cf040e65dd1dff2)]
    fn reference_7cf040e65dd1dff2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7cf040e65dd1dff2"
        );
        std::hint::black_box(result)
    }
    fn setup_native_98a2f5af8df678cc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_98A2F5AF8DF678CC,
        GROUP_NAME,
        "count_pcre_0_2_sch_sgh_98a2f5af8df678cc"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_98a2f5af8df678cc)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_98a2f5af8df678cc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_98a2f5af8df678cc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_98a2f5af8df678cc)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_98a2f5af8df678cc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_98a2f5af8df678cc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_98a2f5af8df678cc)]
    #[bench::zero_run(args = (7usize), setup = setup_native_98a2f5af8df678cc)]
    #[bench::space_run(args = (8usize), setup = setup_native_98a2f5af8df678cc)]
    #[bench::newline_run(args = (9usize), setup = setup_native_98a2f5af8df678cc)]
    #[bench::alternating(args = (10usize), setup = setup_native_98a2f5af8df678cc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_98a2f5af8df678cc)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_98a2f5af8df678cc)]
    fn native_98a2f5af8df678cc(input: support::Input) -> usize {
        let result = native_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_98a2f5af8df678cc"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_98a2f5af8df678cc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_98A2F5AF8DF678CC,
        GROUP_NAME,
        "count_rust_0_2_sch_sgh_98a2f5af8df678cc"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_98a2f5af8df678cc)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_98a2f5af8df678cc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_98a2f5af8df678cc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_98a2f5af8df678cc)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_98a2f5af8df678cc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_98a2f5af8df678cc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_98a2f5af8df678cc)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_98a2f5af8df678cc)]
    #[bench::space_run(args = (8usize), setup = setup_rust_98a2f5af8df678cc)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_98a2f5af8df678cc)]
    #[bench::alternating(args = (10usize), setup = setup_rust_98a2f5af8df678cc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_98a2f5af8df678cc)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_98a2f5af8df678cc)]
    fn rust_98a2f5af8df678cc(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_98a2f5af8df678cc"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_98a2f5af8df678cc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_98A2F5AF8DF678CC,
        GROUP_NAME,
        "count_rust_0_2_sch_sgh_98a2f5af8df678cc"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_98a2f5af8df678cc)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_98a2f5af8df678cc)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_98a2f5af8df678cc)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_98a2f5af8df678cc)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_98a2f5af8df678cc)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_98a2f5af8df678cc)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_98a2f5af8df678cc)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_98a2f5af8df678cc)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_98a2f5af8df678cc)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_98a2f5af8df678cc)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_98a2f5af8df678cc)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_98a2f5af8df678cc)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_98a2f5af8df678cc)]
    fn reference_98a2f5af8df678cc(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_98a2f5af8df678cc"
        );
        std::hint::black_box(result)
    }
    fn setup_native_449117e9c17aadee(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_449117E9C17AADEE,
        GROUP_NAME,
        "count_pcre_0_2_sony_a_449117e9c17aadee"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_449117e9c17aadee)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_449117e9c17aadee)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_449117e9c17aadee)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_449117e9c17aadee)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_449117e9c17aadee)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_449117e9c17aadee)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_449117e9c17aadee)]
    #[bench::zero_run(args = (7usize), setup = setup_native_449117e9c17aadee)]
    #[bench::space_run(args = (8usize), setup = setup_native_449117e9c17aadee)]
    #[bench::newline_run(args = (9usize), setup = setup_native_449117e9c17aadee)]
    #[bench::alternating(args = (10usize), setup = setup_native_449117e9c17aadee)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_449117e9c17aadee)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_449117e9c17aadee)]
    fn native_449117e9c17aadee(input: support::Input) -> usize {
        let result = native_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_449117e9c17aadee"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_449117e9c17aadee(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_449117E9C17AADEE,
        GROUP_NAME,
        "count_rust_0_2_sony_a_449117e9c17aadee"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_449117e9c17aadee)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_449117e9c17aadee)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_449117e9c17aadee)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_449117e9c17aadee)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_449117e9c17aadee)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_449117e9c17aadee)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_449117e9c17aadee)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_449117e9c17aadee)]
    #[bench::space_run(args = (8usize), setup = setup_rust_449117e9c17aadee)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_449117e9c17aadee)]
    #[bench::alternating(args = (10usize), setup = setup_rust_449117e9c17aadee)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_449117e9c17aadee)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_449117e9c17aadee)]
    fn rust_449117e9c17aadee(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_449117e9c17aadee"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_449117e9c17aadee(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_449117E9C17AADEE,
        GROUP_NAME,
        "count_rust_0_2_sony_a_449117e9c17aadee"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_449117e9c17aadee)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_449117e9c17aadee)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_449117e9c17aadee)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_449117e9c17aadee)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_449117e9c17aadee)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_449117e9c17aadee)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_449117e9c17aadee)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_449117e9c17aadee)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_449117e9c17aadee)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_449117e9c17aadee)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_449117e9c17aadee)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_449117e9c17aadee)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_449117e9c17aadee)]
    fn reference_449117e9c17aadee(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_449117e9c17aadee"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f832e962d867fe7e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F832E962D867FE7E,
        GROUP_NAME,
        "count_rust_0_2_xcd_28_f832e962d867fe7e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f832e962d867fe7e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f832e962d867fe7e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f832e962d867fe7e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f832e962d867fe7e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f832e962d867fe7e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f832e962d867fe7e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f832e962d867fe7e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f832e962d867fe7e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f832e962d867fe7e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f832e962d867fe7e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f832e962d867fe7e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f832e962d867fe7e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f832e962d867fe7e)]
    fn rust_f832e962d867fe7e(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f832e962d867fe7e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f832e962d867fe7e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F832E962D867FE7E,
        GROUP_NAME,
        "count_rust_0_2_xcd_28_f832e962d867fe7e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f832e962d867fe7e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f832e962d867fe7e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f832e962d867fe7e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f832e962d867fe7e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f832e962d867fe7e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f832e962d867fe7e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f832e962d867fe7e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f832e962d867fe7e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f832e962d867fe7e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f832e962d867fe7e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f832e962d867fe7e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f832e962d867fe7e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f832e962d867fe7e)]
    fn reference_f832e962d867fe7e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f832e962d867fe7e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_575712a3cf637115(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_575712A3CF637115,
        GROUP_NAME,
        "count_rust_0_2_tab_78_575712a3cf637115"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_575712a3cf637115)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_575712a3cf637115)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_575712a3cf637115)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_575712a3cf637115)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_575712a3cf637115)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_575712a3cf637115)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_575712a3cf637115)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_575712a3cf637115)]
    #[bench::space_run(args = (8usize), setup = setup_rust_575712a3cf637115)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_575712a3cf637115)]
    #[bench::alternating(args = (10usize), setup = setup_rust_575712a3cf637115)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_575712a3cf637115)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_575712a3cf637115)]
    fn rust_575712a3cf637115(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_575712a3cf637115"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_575712a3cf637115(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_575712A3CF637115,
        GROUP_NAME,
        "count_rust_0_2_tab_78_575712a3cf637115"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_575712a3cf637115)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_575712a3cf637115)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_575712a3cf637115)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_575712a3cf637115)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_575712a3cf637115)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_575712a3cf637115)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_575712a3cf637115)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_575712a3cf637115)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_575712a3cf637115)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_575712a3cf637115)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_575712a3cf637115)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_575712a3cf637115)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_575712a3cf637115)]
    fn reference_575712a3cf637115(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_575712a3cf637115"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_fa7758297a18828d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_FA7758297A18828D,
        GROUP_NAME,
        "count_rust_0_2_pad_100_fa7758297a18828d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_fa7758297a18828d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_fa7758297a18828d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_fa7758297a18828d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_fa7758297a18828d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_fa7758297a18828d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_fa7758297a18828d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_fa7758297a18828d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_fa7758297a18828d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_fa7758297a18828d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_fa7758297a18828d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_fa7758297a18828d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_fa7758297a18828d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_fa7758297a18828d)]
    fn rust_fa7758297a18828d(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_fa7758297a18828d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_fa7758297a18828d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FA7758297A18828D,
        GROUP_NAME,
        "count_rust_0_2_pad_100_fa7758297a18828d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_fa7758297a18828d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_fa7758297a18828d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_fa7758297a18828d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_fa7758297a18828d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_fa7758297a18828d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_fa7758297a18828d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_fa7758297a18828d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_fa7758297a18828d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_fa7758297a18828d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_fa7758297a18828d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_fa7758297a18828d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_fa7758297a18828d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_fa7758297a18828d)]
    fn reference_fa7758297a18828d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_fa7758297a18828d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a88851acdc46fb91(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A88851ACDC46FB91,
        GROUP_NAME,
        "count_rust_0_2_select_7_a88851acdc46fb91"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a88851acdc46fb91)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a88851acdc46fb91)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a88851acdc46fb91)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a88851acdc46fb91)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a88851acdc46fb91)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a88851acdc46fb91)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a88851acdc46fb91)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a88851acdc46fb91)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a88851acdc46fb91)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a88851acdc46fb91)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a88851acdc46fb91)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a88851acdc46fb91)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a88851acdc46fb91)]
    fn rust_a88851acdc46fb91(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a88851acdc46fb91"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a88851acdc46fb91(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A88851ACDC46FB91,
        GROUP_NAME,
        "count_rust_0_2_select_7_a88851acdc46fb91"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a88851acdc46fb91)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a88851acdc46fb91)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a88851acdc46fb91)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a88851acdc46fb91)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a88851acdc46fb91)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a88851acdc46fb91)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a88851acdc46fb91)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a88851acdc46fb91)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a88851acdc46fb91)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a88851acdc46fb91)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a88851acdc46fb91)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a88851acdc46fb91)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a88851acdc46fb91)]
    fn reference_a88851acdc46fb91(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a88851acdc46fb91"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_46a5bc91eeb83e7b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_46A5BC91EEB83E7B,
        GROUP_NAME,
        "count_rust_0_2_pedi_plus_46a5bc91eeb83e7b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_46a5bc91eeb83e7b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_46a5bc91eeb83e7b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_46a5bc91eeb83e7b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_46a5bc91eeb83e7b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_46a5bc91eeb83e7b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_46a5bc91eeb83e7b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_46a5bc91eeb83e7b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_46a5bc91eeb83e7b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_46a5bc91eeb83e7b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_46a5bc91eeb83e7b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_46a5bc91eeb83e7b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_46a5bc91eeb83e7b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_46a5bc91eeb83e7b)]
    fn rust_46a5bc91eeb83e7b(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_46a5bc91eeb83e7b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_46a5bc91eeb83e7b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_46A5BC91EEB83E7B,
        GROUP_NAME,
        "count_rust_0_2_pedi_plus_46a5bc91eeb83e7b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_46a5bc91eeb83e7b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_46a5bc91eeb83e7b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_46a5bc91eeb83e7b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_46a5bc91eeb83e7b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_46a5bc91eeb83e7b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_46a5bc91eeb83e7b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_46a5bc91eeb83e7b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_46a5bc91eeb83e7b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_46a5bc91eeb83e7b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_46a5bc91eeb83e7b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_46a5bc91eeb83e7b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_46a5bc91eeb83e7b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_46a5bc91eeb83e7b)]
    fn reference_46a5bc91eeb83e7b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_46a5bc91eeb83e7b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a558f84be800646b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A558F84BE800646B,
        GROUP_NAME,
        "count_rust_0_2_mix_build_a558f84be800646b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a558f84be800646b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a558f84be800646b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a558f84be800646b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a558f84be800646b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a558f84be800646b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a558f84be800646b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a558f84be800646b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a558f84be800646b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a558f84be800646b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a558f84be800646b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a558f84be800646b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a558f84be800646b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a558f84be800646b)]
    fn rust_a558f84be800646b(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a558f84be800646b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a558f84be800646b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A558F84BE800646B,
        GROUP_NAME,
        "count_rust_0_2_mix_build_a558f84be800646b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a558f84be800646b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a558f84be800646b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a558f84be800646b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a558f84be800646b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a558f84be800646b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a558f84be800646b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a558f84be800646b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a558f84be800646b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a558f84be800646b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a558f84be800646b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a558f84be800646b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a558f84be800646b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a558f84be800646b)]
    fn reference_a558f84be800646b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a558f84be800646b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_01a1e3ffc6f7e761(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_01A1E3FFC6F7E761,
        GROUP_NAME,
        "count_rust_0_2_is12f_build_01a1e3ffc6f7e761"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_01a1e3ffc6f7e761)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_01a1e3ffc6f7e761)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_01a1e3ffc6f7e761)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_01a1e3ffc6f7e761)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_01a1e3ffc6f7e761)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_01a1e3ffc6f7e761)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_01a1e3ffc6f7e761)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_01a1e3ffc6f7e761)]
    #[bench::space_run(args = (8usize), setup = setup_rust_01a1e3ffc6f7e761)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_01a1e3ffc6f7e761)]
    #[bench::alternating(args = (10usize), setup = setup_rust_01a1e3ffc6f7e761)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_01a1e3ffc6f7e761)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_01a1e3ffc6f7e761)]
    fn rust_01a1e3ffc6f7e761(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_01a1e3ffc6f7e761"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_01a1e3ffc6f7e761(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_01A1E3FFC6F7E761,
        GROUP_NAME,
        "count_rust_0_2_is12f_build_01a1e3ffc6f7e761"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_01a1e3ffc6f7e761)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_01a1e3ffc6f7e761)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_01a1e3ffc6f7e761)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_01a1e3ffc6f7e761)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_01a1e3ffc6f7e761)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_01a1e3ffc6f7e761)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_01a1e3ffc6f7e761)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_01a1e3ffc6f7e761)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_01a1e3ffc6f7e761)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_01a1e3ffc6f7e761)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_01a1e3ffc6f7e761)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_01a1e3ffc6f7e761)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_01a1e3ffc6f7e761)]
    fn reference_01a1e3ffc6f7e761(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_01a1e3ffc6f7e761"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1a239b9830a6bab0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1A239B9830A6BAB0,
        GROUP_NAME,
        "count_rust_0_2_is11pt_build_1a239b9830a6bab0"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1a239b9830a6bab0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1a239b9830a6bab0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1a239b9830a6bab0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1a239b9830a6bab0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1a239b9830a6bab0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1a239b9830a6bab0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1a239b9830a6bab0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1a239b9830a6bab0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1a239b9830a6bab0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1a239b9830a6bab0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1a239b9830a6bab0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1a239b9830a6bab0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1a239b9830a6bab0)]
    fn rust_1a239b9830a6bab0(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1a239b9830a6bab0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1a239b9830a6bab0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1A239B9830A6BAB0,
        GROUP_NAME,
        "count_rust_0_2_is11pt_build_1a239b9830a6bab0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1a239b9830a6bab0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1a239b9830a6bab0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1a239b9830a6bab0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1a239b9830a6bab0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1a239b9830a6bab0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1a239b9830a6bab0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1a239b9830a6bab0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1a239b9830a6bab0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1a239b9830a6bab0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1a239b9830a6bab0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1a239b9830a6bab0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1a239b9830a6bab0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1a239b9830a6bab0)]
    fn reference_1a239b9830a6bab0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1a239b9830a6bab0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1cc15a978a3912f2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1CC15A978A3912F2,
        GROUP_NAME,
        "count_rust_0_2_is12s_build_1cc15a978a3912f2"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1cc15a978a3912f2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1cc15a978a3912f2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1cc15a978a3912f2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1cc15a978a3912f2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1cc15a978a3912f2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1cc15a978a3912f2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1cc15a978a3912f2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1cc15a978a3912f2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1cc15a978a3912f2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1cc15a978a3912f2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1cc15a978a3912f2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1cc15a978a3912f2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1cc15a978a3912f2)]
    fn rust_1cc15a978a3912f2(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1cc15a978a3912f2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1cc15a978a3912f2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1CC15A978A3912F2,
        GROUP_NAME,
        "count_rust_0_2_is12s_build_1cc15a978a3912f2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1cc15a978a3912f2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1cc15a978a3912f2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1cc15a978a3912f2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1cc15a978a3912f2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1cc15a978a3912f2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1cc15a978a3912f2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1cc15a978a3912f2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1cc15a978a3912f2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1cc15a978a3912f2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1cc15a978a3912f2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1cc15a978a3912f2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1cc15a978a3912f2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1cc15a978a3912f2)]
    fn reference_1cc15a978a3912f2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1cc15a978a3912f2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_20b9567f540ba132(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_20B9567F540BA132,
        GROUP_NAME,
        "count_rust_0_2_t_hub2_20b9567f540ba132"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_20b9567f540ba132)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_20b9567f540ba132)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_20b9567f540ba132)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_20b9567f540ba132)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_20b9567f540ba132)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_20b9567f540ba132)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_20b9567f540ba132)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_20b9567f540ba132)]
    #[bench::space_run(args = (8usize), setup = setup_rust_20b9567f540ba132)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_20b9567f540ba132)]
    #[bench::alternating(args = (10usize), setup = setup_rust_20b9567f540ba132)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_20b9567f540ba132)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_20b9567f540ba132)]
    fn rust_20b9567f540ba132(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_20b9567f540ba132"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_20b9567f540ba132(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_20B9567F540BA132,
        GROUP_NAME,
        "count_rust_0_2_t_hub2_20b9567f540ba132"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_20b9567f540ba132)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_20b9567f540ba132)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_20b9567f540ba132)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_20b9567f540ba132)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_20b9567f540ba132)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_20b9567f540ba132)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_20b9567f540ba132)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_20b9567f540ba132)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_20b9567f540ba132)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_20b9567f540ba132)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_20b9567f540ba132)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_20b9567f540ba132)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_20b9567f540ba132)]
    fn reference_20b9567f540ba132(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_20b9567f540ba132"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_269ef7aebf6af28b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_269EF7AEBF6AF28B,
        GROUP_NAME,
        "count_rust_0_2_m702pro_build_269ef7aebf6af28b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_269ef7aebf6af28b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_269ef7aebf6af28b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_269ef7aebf6af28b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_269ef7aebf6af28b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_269ef7aebf6af28b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_269ef7aebf6af28b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_269ef7aebf6af28b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_269ef7aebf6af28b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_269ef7aebf6af28b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_269ef7aebf6af28b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_269ef7aebf6af28b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_269ef7aebf6af28b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_269ef7aebf6af28b)]
    fn rust_269ef7aebf6af28b(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_269ef7aebf6af28b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_269ef7aebf6af28b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_269EF7AEBF6AF28B,
        GROUP_NAME,
        "count_rust_0_2_m702pro_build_269ef7aebf6af28b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_269ef7aebf6af28b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_269ef7aebf6af28b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_269ef7aebf6af28b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_269ef7aebf6af28b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_269ef7aebf6af28b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_269ef7aebf6af28b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_269ef7aebf6af28b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_269ef7aebf6af28b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_269ef7aebf6af28b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_269ef7aebf6af28b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_269ef7aebf6af28b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_269ef7aebf6af28b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_269ef7aebf6af28b)]
    fn reference_269ef7aebf6af28b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_269ef7aebf6af28b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_341db9e07debefe6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_341DB9E07DEBEFE6,
        GROUP_NAME,
        "count_rust_0_2_garminfone_build_341db9e07debefe6"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_341db9e07debefe6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_341db9e07debefe6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_341db9e07debefe6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_341db9e07debefe6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_341db9e07debefe6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_341db9e07debefe6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_341db9e07debefe6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_341db9e07debefe6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_341db9e07debefe6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_341db9e07debefe6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_341db9e07debefe6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_341db9e07debefe6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_341db9e07debefe6)]
    fn rust_341db9e07debefe6(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_341db9e07debefe6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_341db9e07debefe6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_341DB9E07DEBEFE6,
        GROUP_NAME,
        "count_rust_0_2_garminfone_build_341db9e07debefe6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_341db9e07debefe6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_341db9e07debefe6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_341db9e07debefe6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_341db9e07debefe6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_341db9e07debefe6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_341db9e07debefe6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_341db9e07debefe6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_341db9e07debefe6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_341db9e07debefe6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_341db9e07debefe6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_341db9e07debefe6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_341db9e07debefe6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_341db9e07debefe6)]
    fn reference_341db9e07debefe6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_341db9e07debefe6"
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
                criterion::BenchmarkId::new(NATIVE_AC212FC42ADB8317.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ac212fc42adb8317(regime);
                    bencher.iter(|| native_ac212fc42adb8317(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_AC212FC42ADB8317.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ac212fc42adb8317(regime);
                    bencher.iter(|| rust_ac212fc42adb8317(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_AC212FC42ADB8317.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ac212fc42adb8317(regime);
                    bencher.iter(|| reference_ac212fc42adb8317(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C32209EE9904E558.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c32209ee9904e558(regime);
                    bencher.iter(|| rust_c32209ee9904e558(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C32209EE9904E558.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c32209ee9904e558(regime);
                    bencher.iter(|| reference_c32209ee9904e558(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_EC743C46D9AF1F57.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ec743c46d9af1f57(regime);
                    bencher.iter(|| native_ec743c46d9af1f57(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_EC743C46D9AF1F57.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ec743c46d9af1f57(regime);
                    bencher.iter(|| rust_ec743c46d9af1f57(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_EC743C46D9AF1F57.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ec743c46d9af1f57(regime);
                    bencher.iter(|| reference_ec743c46d9af1f57(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_EF32DC30EA82344E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ef32dc30ea82344e(regime);
                    bencher.iter(|| rust_ef32dc30ea82344e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_EF32DC30EA82344E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ef32dc30ea82344e(regime);
                    bencher.iter(|| reference_ef32dc30ea82344e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_79F12E15164F1025.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_79f12e15164f1025(regime);
                    bencher.iter(|| rust_79f12e15164f1025(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_79F12E15164F1025.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_79f12e15164f1025(regime);
                    bencher.iter(|| reference_79f12e15164f1025(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_0E43215AB269FF46.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_0e43215ab269ff46(regime);
                    bencher.iter(|| native_0e43215ab269ff46(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0E43215AB269FF46.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0e43215ab269ff46(regime);
                    bencher.iter(|| rust_0e43215ab269ff46(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0E43215AB269FF46.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0e43215ab269ff46(regime);
                    bencher.iter(|| reference_0e43215ab269ff46(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9833E4C00741CC1B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9833e4c00741cc1b(regime);
                    bencher.iter(|| rust_9833e4c00741cc1b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9833E4C00741CC1B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9833e4c00741cc1b(regime);
                    bencher.iter(|| reference_9833e4c00741cc1b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B5F0C40EA530E961.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b5f0c40ea530e961(regime);
                    bencher.iter(|| rust_b5f0c40ea530e961(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B5F0C40EA530E961.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b5f0c40ea530e961(regime);
                    bencher.iter(|| reference_b5f0c40ea530e961(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D13F901E0AA21EB7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d13f901e0aa21eb7(regime);
                    bencher.iter(|| rust_d13f901e0aa21eb7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D13F901E0AA21EB7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d13f901e0aa21eb7(regime);
                    bencher.iter(|| reference_d13f901e0aa21eb7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_58FA737E6D625C8C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_58fa737e6d625c8c(regime);
                    bencher.iter(|| rust_58fa737e6d625c8c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_58FA737E6D625C8C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_58fa737e6d625c8c(regime);
                    bencher.iter(|| reference_58fa737e6d625c8c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_67887C184192F768.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_67887c184192f768(regime);
                    bencher.iter(|| rust_67887c184192f768(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_67887C184192F768.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_67887c184192f768(regime);
                    bencher.iter(|| reference_67887c184192f768(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_3754FD2B7C901DA6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_3754fd2b7c901da6(regime);
                    bencher.iter(|| native_3754fd2b7c901da6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3754FD2B7C901DA6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3754fd2b7c901da6(regime);
                    bencher.iter(|| rust_3754fd2b7c901da6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3754FD2B7C901DA6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3754fd2b7c901da6(regime);
                    bencher.iter(|| reference_3754fd2b7c901da6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8B386B025A300D36.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8b386b025a300d36(regime);
                    bencher.iter(|| rust_8b386b025a300d36(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8B386B025A300D36.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8b386b025a300d36(regime);
                    bencher.iter(|| reference_8b386b025a300d36(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_FF254F8A8F0CCD5F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ff254f8a8f0ccd5f(regime);
                    bencher.iter(|| native_ff254f8a8f0ccd5f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FF254F8A8F0CCD5F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ff254f8a8f0ccd5f(regime);
                    bencher.iter(|| rust_ff254f8a8f0ccd5f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FF254F8A8F0CCD5F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ff254f8a8f0ccd5f(regime);
                    bencher.iter(|| reference_ff254f8a8f0ccd5f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F94C0A89BA2948D4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f94c0a89ba2948d4(regime);
                    bencher.iter(|| native_f94c0a89ba2948d4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F94C0A89BA2948D4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f94c0a89ba2948d4(regime);
                    bencher.iter(|| rust_f94c0a89ba2948d4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F94C0A89BA2948D4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f94c0a89ba2948d4(regime);
                    bencher.iter(|| reference_f94c0a89ba2948d4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_032990EA37F41B5B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_032990ea37f41b5b(regime);
                    bencher.iter(|| native_032990ea37f41b5b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_032990EA37F41B5B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_032990ea37f41b5b(regime);
                    bencher.iter(|| rust_032990ea37f41b5b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_032990EA37F41B5B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_032990ea37f41b5b(regime);
                    bencher.iter(|| reference_032990ea37f41b5b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_78D706AAFE285899.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_78d706aafe285899(regime);
                    bencher.iter(|| native_78d706aafe285899(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_78D706AAFE285899.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_78d706aafe285899(regime);
                    bencher.iter(|| rust_78d706aafe285899(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_78D706AAFE285899.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_78d706aafe285899(regime);
                    bencher.iter(|| reference_78d706aafe285899(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_7CF040E65DD1DFF2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_7cf040e65dd1dff2(regime);
                    bencher.iter(|| native_7cf040e65dd1dff2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7CF040E65DD1DFF2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7cf040e65dd1dff2(regime);
                    bencher.iter(|| rust_7cf040e65dd1dff2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7CF040E65DD1DFF2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7cf040e65dd1dff2(regime);
                    bencher.iter(|| reference_7cf040e65dd1dff2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_98A2F5AF8DF678CC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_98a2f5af8df678cc(regime);
                    bencher.iter(|| native_98a2f5af8df678cc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_98A2F5AF8DF678CC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_98a2f5af8df678cc(regime);
                    bencher.iter(|| rust_98a2f5af8df678cc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_98A2F5AF8DF678CC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_98a2f5af8df678cc(regime);
                    bencher.iter(|| reference_98a2f5af8df678cc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_449117E9C17AADEE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_449117e9c17aadee(regime);
                    bencher.iter(|| native_449117e9c17aadee(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_449117E9C17AADEE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_449117e9c17aadee(regime);
                    bencher.iter(|| rust_449117e9c17aadee(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_449117E9C17AADEE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_449117e9c17aadee(regime);
                    bencher.iter(|| reference_449117e9c17aadee(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F832E962D867FE7E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f832e962d867fe7e(regime);
                    bencher.iter(|| rust_f832e962d867fe7e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F832E962D867FE7E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f832e962d867fe7e(regime);
                    bencher.iter(|| reference_f832e962d867fe7e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_575712A3CF637115.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_575712a3cf637115(regime);
                    bencher.iter(|| rust_575712a3cf637115(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_575712A3CF637115.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_575712a3cf637115(regime);
                    bencher.iter(|| reference_575712a3cf637115(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FA7758297A18828D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_fa7758297a18828d(regime);
                    bencher.iter(|| rust_fa7758297a18828d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FA7758297A18828D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_fa7758297a18828d(regime);
                    bencher.iter(|| reference_fa7758297a18828d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A88851ACDC46FB91.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a88851acdc46fb91(regime);
                    bencher.iter(|| rust_a88851acdc46fb91(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A88851ACDC46FB91.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a88851acdc46fb91(regime);
                    bencher.iter(|| reference_a88851acdc46fb91(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_46A5BC91EEB83E7B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_46a5bc91eeb83e7b(regime);
                    bencher.iter(|| rust_46a5bc91eeb83e7b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_46A5BC91EEB83E7B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_46a5bc91eeb83e7b(regime);
                    bencher.iter(|| reference_46a5bc91eeb83e7b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A558F84BE800646B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a558f84be800646b(regime);
                    bencher.iter(|| rust_a558f84be800646b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A558F84BE800646B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a558f84be800646b(regime);
                    bencher.iter(|| reference_a558f84be800646b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_01A1E3FFC6F7E761.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_01a1e3ffc6f7e761(regime);
                    bencher.iter(|| rust_01a1e3ffc6f7e761(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_01A1E3FFC6F7E761.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_01a1e3ffc6f7e761(regime);
                    bencher.iter(|| reference_01a1e3ffc6f7e761(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1A239B9830A6BAB0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1a239b9830a6bab0(regime);
                    bencher.iter(|| rust_1a239b9830a6bab0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1A239B9830A6BAB0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1a239b9830a6bab0(regime);
                    bencher.iter(|| reference_1a239b9830a6bab0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1CC15A978A3912F2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1cc15a978a3912f2(regime);
                    bencher.iter(|| rust_1cc15a978a3912f2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1CC15A978A3912F2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1cc15a978a3912f2(regime);
                    bencher.iter(|| reference_1cc15a978a3912f2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_20B9567F540BA132.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_20b9567f540ba132(regime);
                    bencher.iter(|| rust_20b9567f540ba132(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_20B9567F540BA132.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_20b9567f540ba132(regime);
                    bencher.iter(|| reference_20b9567f540ba132(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_269EF7AEBF6AF28B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_269ef7aebf6af28b(regime);
                    bencher.iter(|| rust_269ef7aebf6af28b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_269EF7AEBF6AF28B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_269ef7aebf6af28b(regime);
                    bencher.iter(|| reference_269ef7aebf6af28b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_341DB9E07DEBEFE6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_341db9e07debefe6(regime);
                    bencher.iter(|| rust_341db9e07debefe6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_341DB9E07DEBEFE6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_341db9e07debefe6(regime);
                    bencher.iter(|| reference_341db9e07debefe6(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_AC212FC42ADB8317 , RUST_AC212FC42ADB8317 , REFERENCE_AC212FC42ADB8317 , RUST_C32209EE9904E558 , REFERENCE_C32209EE9904E558 , NATIVE_EC743C46D9AF1F57 , RUST_EC743C46D9AF1F57 , REFERENCE_EC743C46D9AF1F57 , RUST_EF32DC30EA82344E , REFERENCE_EF32DC30EA82344E , RUST_79F12E15164F1025 , REFERENCE_79F12E15164F1025 , NATIVE_0E43215AB269FF46 , RUST_0E43215AB269FF46 , REFERENCE_0E43215AB269FF46 , RUST_9833E4C00741CC1B , REFERENCE_9833E4C00741CC1B , RUST_B5F0C40EA530E961 , REFERENCE_B5F0C40EA530E961 , RUST_D13F901E0AA21EB7 , REFERENCE_D13F901E0AA21EB7 , RUST_58FA737E6D625C8C , REFERENCE_58FA737E6D625C8C , RUST_67887C184192F768 , REFERENCE_67887C184192F768 , NATIVE_3754FD2B7C901DA6 , RUST_3754FD2B7C901DA6 , REFERENCE_3754FD2B7C901DA6 , RUST_8B386B025A300D36 , REFERENCE_8B386B025A300D36 , NATIVE_FF254F8A8F0CCD5F , RUST_FF254F8A8F0CCD5F , REFERENCE_FF254F8A8F0CCD5F , NATIVE_F94C0A89BA2948D4 , RUST_F94C0A89BA2948D4 , REFERENCE_F94C0A89BA2948D4 , NATIVE_032990EA37F41B5B , RUST_032990EA37F41B5B , REFERENCE_032990EA37F41B5B , NATIVE_78D706AAFE285899 , RUST_78D706AAFE285899 , REFERENCE_78D706AAFE285899 , NATIVE_7CF040E65DD1DFF2 , RUST_7CF040E65DD1DFF2 , REFERENCE_7CF040E65DD1DFF2 , NATIVE_98A2F5AF8DF678CC , RUST_98A2F5AF8DF678CC , REFERENCE_98A2F5AF8DF678CC , NATIVE_449117E9C17AADEE , RUST_449117E9C17AADEE , REFERENCE_449117E9C17AADEE , RUST_F832E962D867FE7E , REFERENCE_F832E962D867FE7E , RUST_575712A3CF637115 , REFERENCE_575712A3CF637115 , RUST_FA7758297A18828D , REFERENCE_FA7758297A18828D , RUST_A88851ACDC46FB91 , REFERENCE_A88851ACDC46FB91 , RUST_46A5BC91EEB83E7B , REFERENCE_46A5BC91EEB83E7B , RUST_A558F84BE800646B , REFERENCE_A558F84BE800646B , RUST_01A1E3FFC6F7E761 , REFERENCE_01A1E3FFC6F7E761 , RUST_1A239B9830A6BAB0 , REFERENCE_1A239B9830A6BAB0 , RUST_1CC15A978A3912F2 , REFERENCE_1CC15A978A3912F2 , RUST_20B9567F540BA132 , REFERENCE_20B9567F540BA132 , RUST_269EF7AEBF6AF28B , REFERENCE_269EF7AEBF6AF28B , RUST_341DB9E07DEBEFE6 , REFERENCE_341DB9E07DEBEFE6] , } , } ,);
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
