//! Count workloads for related pcre expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_pcre_alternation_unicode_020";
regexity::regex!(
    Native0,
    "; {0,2}(?:WIKO[ \\-]|)(CINK\\+?|BARRY|BLOOM|DARKFULL|DARKMOON|DARKNIGHT|DARKSIDE|FIZZ|HIGHWAY|IGGY|OZZY|RAINBOW|STAIRWAY|SUBLIM|WAX|CINK [^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
    dialect = Pcre
);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(
    Rust0,
    "; {0,2}(?:WIKO[ \\-]|)(CINK\\+?|BARRY|BLOOM|DARKFULL|DARKMOON|DARKNIGHT|DARKSIDE|FIZZ|HIGHWAY|IGGY|OZZY|RAINBOW|STAIRWAY|SUBLIM|WAX|CINK [^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
    dialect = Rust
);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(
    Native1,
    "; {0,2}(?:Intex[ _]|)(AQUA|Aqua)([ _\\.\\-])([^;/]{1,100}?) {0,2}(?:Build|;)",
    dialect = Pcre
);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(
    Rust1,
    "; {0,2}(?:Intex[ _]|)(AQUA|Aqua)([ _\\.\\-])([^;/]{1,100}?) {0,2}(?:Build|;)",
    dialect = Rust
);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(
    Native2,
    "; {0,2}(?:LAVA[ _]|)IRIS[ _\\-]?([^/;\\)]+) {0,2}(?:;|\\)|Build)",
    dialect = Pcre
);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(
    Rust2,
    "; {0,2}(?:LAVA[ _]|)IRIS[ _\\-]?([^/;\\)]+) {0,2}(?:;|\\)|Build)",
    dialect = Rust
);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(
    Native3,
    "; {0,2}(?:alcatel[ _]|)(?:(?:one[ _]?touch[ _])|ot[ \\-])([^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
    dialect = Pcre
);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(
    Rust3,
    "; {0,2}(?:alcatel[ _]|)(?:(?:one[ _]?touch[ _])|ot[ \\-])([^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
    dialect = Rust
);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(
    Native4,
    "; {0,2}(?:(?:ZOPO|Zopo)[ _]([^;/]{1,100}?)|(ZP ?(?:\\d{2}[^;/]{1,100}|C2))|(C[2379]))(?: Build|\\) AppleWebKit)",
    dialect = Pcre
);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(
    Rust4,
    "; {0,2}(?:(?:ZOPO|Zopo)[ _]([^;/]{1,100}?)|(ZP ?(?:\\d{2}[^;/]{1,100}|C2))|(C[2379]))(?: Build|\\) AppleWebKit)",
    dialect = Rust
);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(
    Native5,
    "; {0,2}(?:Positivo |)((?:YPY|Ypy)[^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
    dialect = Pcre
);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(
    Rust5,
    "; {0,2}(?:Positivo |)((?:YPY|Ypy)[^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
    dialect = Rust
);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(
    Native6,
    "; {0,2}(?:Prestigio |)((?:PAP|PMP)\\d[^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
    dialect = Pcre
);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(
    Rust6,
    "; {0,2}(?:Prestigio |)((?:PAP|PMP)\\d[^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
    dialect = Rust
);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(
    Native7,
    "; {0,2}(?:ASSISTANT |)(AP)-?([1789]\\d{2}[A-Z]{0,2}|80104)(?: Build|\\) AppleWebKit)",
    dialect = Pcre
);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(
    Rust7,
    "; {0,2}(?:ASSISTANT |)(AP)-?([1789]\\d{2}[A-Z]{0,2}|80104)(?: Build|\\) AppleWebKit)",
    dialect = Rust
);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(
    Native8,
    "; {0,2}(?:MD_|)LIFETAB[ _]([^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
    dialect = Pcre
);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(
    Rust8,
    "; {0,2}(?:MD_|)LIFETAB[ _]([^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
    dialect = Rust
);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(
    Native9,
    "; {0,2}(?:LNV-|)(?:=?[Ll]enovo[ _\\-]?|LENOVO[ _])(.{1,200}?)(?:Build|[;/\\)])",
    dialect = Pcre
);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(
    Rust9,
    "; {0,2}(?:LNV-|)(?:=?[Ll]enovo[ _\\-]?|LENOVO[ _])(.{1,200}?)(?:Build|[;/\\)])",
    dialect = Rust
);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(
    Native10,
    "; {0,2}(?:meizu_|MEIZU )(.{1,200}?) {0,2}(?:Build|[;\\)])",
    dialect = Pcre
);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(
    Rust10,
    "; {0,2}(?:meizu_|MEIZU )(.{1,200}?) {0,2}(?:Build|[;\\)])",
    dialect = Rust
);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(
    Native11,
    "; {0,2}(?:Ideos |IDEOS )([^;/]{1,50}\\s{0,5}|\\s{0,5})Build",
    dialect = Pcre
);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(
    Rust11,
    "; {0,2}(?:Ideos |IDEOS )([^;/]{1,50}\\s{0,5}|\\s{0,5})Build",
    dialect = Rust
);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(
    Native12,
    "; {0,2}(?:INTEX|Intex)(?:[_ ]([^\\ _;/]+))(?:[_ ]([^\\ _;/]+)|) {0,2}(?:Build|;)",
    dialect = Pcre
);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(
    Rust12,
    "; {0,2}(?:INTEX|Intex)(?:[_ ]([^\\ _;/]+))(?:[_ ]([^\\ _;/]+)|) {0,2}(?:Build|;)",
    dialect = Rust
);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(
    Native13,
    "; {0,2}(?:Philips|PHILIPS)[ _]([^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
    dialect = Pcre
);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(
    Rust13,
    "; {0,2}(?:Philips|PHILIPS)[ _]([^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
    dialect = Rust
);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(
    Native14,
    "; {0,2}(?:AMOI|Amoi)[ _]([^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
    dialect = Pcre
);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(
    Rust14,
    "; {0,2}(?:AMOI|Amoi)[ _]([^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
    dialect = Rust
);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(
    Native15,
    "; {0,2}(?:Dell|DELL)[ _](Aero|Venue|Thunder|Mini.{0,200}?|Streak[ _]Pro)(?: Build|\\) AppleWebKit)",
    dialect = Pcre
);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(
    Rust15,
    "; {0,2}(?:Dell|DELL)[ _](Aero|Venue|Thunder|Mini.{0,200}?|Streak[ _]Pro)(?: Build|\\) AppleWebKit)",
    dialect = Rust
);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(
    Native16,
    "; {0,2}(?:ARCHOS|Archos) ?(GAMEPAD.{0,200}?)(?: Build|\\) AppleWebKit)",
    dialect = Pcre
);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(
    Rust16,
    "; {0,2}(?:ARCHOS|Archos) ?(GAMEPAD.{0,200}?)(?: Build|\\) AppleWebKit)",
    dialect = Rust
);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(
    Native17,
    "; {0,2}(?:ARNOVA|Arnova) ?([^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
    dialect = Pcre
);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(
    Rust17,
    "; {0,2}(?:ARNOVA|Arnova) ?([^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
    dialect = Rust
);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(
    Native18,
    "; {0,2}(?:Woxter|Wxt) ([^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
    dialect = Pcre
);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(
    Rust18,
    "; {0,2}(?:Woxter|Wxt) ([^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
    dialect = Rust
);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(
    Native19,
    "; {0,2}(?:Malata|MALATA) ([^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
    dialect = Pcre
);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(
    Rust19,
    "; {0,2}(?:Malata|MALATA) ([^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
    dialect = Rust
);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(
    Native20,
    "; {0,2}(?:SKYTEX|SX)-([^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
    dialect = Pcre
);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(
    Rust20,
    "; {0,2}(?:SKYTEX|SX)-([^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
    dialect = Rust
);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(
    Native21,
    "; {0,2}(?:Cat|CAT) ([^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
    dialect = Pcre
);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(
    Rust21,
    "; {0,2}(?:Cat|CAT) ([^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
    dialect = Rust
);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(
    Native22,
    "; {0,2}(?:ZXY-ZTE_|ZTE\\-U |ZTE[\\- _]|ZTE-C[_ ])([^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
    dialect = Pcre
);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(
    Rust22,
    "; {0,2}(?:ZXY-ZTE_|ZTE\\-U |ZTE[\\- _]|ZTE-C[_ ])([^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
    dialect = Rust
);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(
    Native23,
    "; {0,2}(?:Xenta |Luna |)(TAB[234][0-9]{2}|TAB0[78]-\\d{3}|TAB0?9-\\d{3}|TAB1[03]-\\d{3}|SMP\\d{2}-\\d{3})(?: Build|\\) AppleWebKit)",
    dialect = Pcre
);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(
    Rust23,
    "; {0,2}(?:Xenta |Luna |)(TAB[234][0-9]{2}|TAB0[78]-\\d{3}|TAB0?9-\\d{3}|TAB1[03]-\\d{3}|SMP\\d{2}-\\d{3})(?: Build|\\) AppleWebKit)",
    dialect = Rust
);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(
    Native24,
    "; {0,2}(?:Odys\\-|ODYS\\-|ODYS )([^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
    dialect = Pcre
);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(
    Rust24,
    "; {0,2}(?:Odys\\-|ODYS\\-|ODYS )([^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
    dialect = Rust
);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(
    Native25,
    "; {0,2}(?:Skate|SKATE|ZTE-SKATE)([^;/]*)(?: Build|\\) AppleWebKit)",
    dialect = Pcre
);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(
    Rust25,
    "; {0,2}(?:Skate|SKATE|ZTE-SKATE)([^;/]*)(?: Build|\\) AppleWebKit)",
    dialect = Rust
);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(
    Native26,
    "; {0,2}(?:Blade|BLADE|ZTE-BLADE)([^;/]*)(?: Build|\\) AppleWebKit)",
    dialect = Pcre
);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(
    Rust26,
    "; {0,2}(?:Blade|BLADE|ZTE-BLADE)([^;/]*)(?: Build|\\) AppleWebKit)",
    dialect = Rust
);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(
    Native27,
    "--EXPECT(?:F|REGEX)?--\\s*(?:Parse|Fatal) error",
    dialect = Pcre
);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(
    Rust27,
    "--EXPECT(?:F|REGEX)?--\\s*(?:Parse|Fatal) error",
    dialect = Rust
);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(Native28, "Android\\s(1|2\\.[01])", dialect = Pcre);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(Rust28, "Android\\s(1|2\\.[01])", dialect = Rust);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(
    Native29,
    "login\\s(in|at):\\s(%s\\s)?%s:%s\\n",
    dialect = Pcre
);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(
    Rust29,
    "login\\s(in|at):\\s(%s\\s)?%s:%s\\n",
    dialect = Rust
);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(
    Native30,
    "\\\\\\\\.\\\\pipe\\\\(VBoxTrayIPC|VBoxMiniRdDN)",
    dialect = Pcre
);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(
    Rust30,
    "\\\\\\\\.\\\\pipe\\\\(VBoxTrayIPC|VBoxMiniRdDN)",
    dialect = Rust
);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(
    Native31,
    "com.esri.(earth).phone/(\\d+)\\.(\\d+)(?:\\.(\\d+)|)",
    dialect = Pcre
);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(
    Rust31,
    "com.esri.(earth).phone/(\\d+)\\.(\\d+)(?:\\.(\\d+)|)",
    dialect = Rust
);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 3856usize,
        id: "475176892653fdc0",
        pattern: "; {0,2}(?:WIKO[ \\-]|)(CINK\\+?|BARRY|BLOOM|DARKFULL|DARKMOON|DARKNIGHT|DARKSIDE|FIZZ|HIGHWAY|IGGY|OZZY|RAINBOW|STAIRWAY|SUBLIM|WAX|CINK [^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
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
        index: 3840usize,
        id: "cd309970c1628e9e",
        pattern: "; {0,2}(?:Intex[ _]|)(AQUA|Aqua)([ _\\.\\-])([^;/]{1,100}?) {0,2}(?:Build|;)",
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
        index: 3841usize,
        id: "ca07e76290767a16",
        pattern: "; {0,2}(?:LAVA[ _]|)IRIS[ _\\-]?([^/;\\)]+) {0,2}(?:;|\\)|Build)",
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
        index: 3862usize,
        id: "effe46f70861cd36",
        pattern: "; {0,2}(?:alcatel[ _]|)(?:(?:one[ _]?touch[ _])|ot[ \\-])([^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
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
        index: 3815usize,
        id: "080d7472550ad9a0",
        pattern: "; {0,2}(?:(?:ZOPO|Zopo)[ _]([^;/]{1,100}?)|(ZP ?(?:\\d{2}[^;/]{1,100}|C2))|(C[2379]))(?: Build|\\) AppleWebKit)",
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
        index: 3851usize,
        id: "5a655513f4e05870",
        pattern: "; {0,2}(?:Positivo |)((?:YPY|Ypy)[^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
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
        index: 3852usize,
        id: "91cd2c535650e7d9",
        pattern: "; {0,2}(?:Prestigio |)((?:PAP|PMP)\\d[^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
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
        index: 3822usize,
        id: "f89a91e4f56de692",
        pattern: "; {0,2}(?:ASSISTANT |)(AP)-?([1789]\\d{2}[A-Z]{0,2}|80104)(?: Build|\\) AppleWebKit)",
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
        index: 3843usize,
        id: "23670f3152e9a3b3",
        pattern: "; {0,2}(?:MD_|)LIFETAB[ _]([^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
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
        index: 3842usize,
        id: "a1cceb4ec3b04c39",
        pattern: "; {0,2}(?:LNV-|)(?:=?[Ll]enovo[ _\\-]?|LENOVO[ _])(.{1,200}?)(?:Build|[;/\\)])",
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
        index: 3864usize,
        id: "1f4e79492b19f64e",
        pattern: "; {0,2}(?:meizu_|MEIZU )(.{1,200}?) {0,2}(?:Build|[;\\)])",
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
        index: 3839usize,
        id: "76251e4ad79e69df",
        pattern: "; {0,2}(?:Ideos |IDEOS )([^;/]{1,50}\\s{0,5}|\\s{0,5})Build",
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
        index: 3836usize,
        id: "fc3a92f03aa942db",
        pattern: "; {0,2}(?:INTEX|Intex)(?:[_ ]([^\\ _;/]+))(?:[_ ]([^\\ _;/]+)|) {0,2}(?:Build|;)",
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
        index: 3848usize,
        id: "18d959a0bb60712e",
        pattern: "; {0,2}(?:Philips|PHILIPS)[ _]([^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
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
        index: 3819usize,
        id: "3895e26ca6783eee",
        pattern: "; {0,2}(?:AMOI|Amoi)[ _]([^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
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
        index: 3831usize,
        id: "2c967fc57cbcfe81",
        pattern: "; {0,2}(?:Dell|DELL)[ _](Aero|Venue|Thunder|Mini.{0,200}?|Streak[ _]Pro)(?: Build|\\) AppleWebKit)",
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
        index: 3820usize,
        id: "532e3e44a9bd1009",
        pattern: "; {0,2}(?:ARCHOS|Archos) ?(GAMEPAD.{0,200}?)(?: Build|\\) AppleWebKit)",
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
        index: 3821usize,
        id: "98a8825847c42596",
        pattern: "; {0,2}(?:ARNOVA|Arnova) ?([^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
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
        index: 3858usize,
        id: "04691e3cf88590ab",
        pattern: "; {0,2}(?:Woxter|Wxt) ([^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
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
        index: 3845usize,
        id: "890a4514fa7e11e1",
        pattern: "; {0,2}(?:Malata|MALATA) ([^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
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
        index: 3853usize,
        id: "b042074187e4b803",
        pattern: "; {0,2}(?:SKYTEX|SX)-([^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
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
        index: 3829usize,
        id: "d9607cb6b249d761",
        pattern: "; {0,2}(?:Cat|CAT) ([^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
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
        index: 3860usize,
        id: "3d5cd1f8765f55b9",
        pattern: "; {0,2}(?:ZXY-ZTE_|ZTE\\-U |ZTE[\\- _]|ZTE-C[_ ])([^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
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
        index: 3859usize,
        id: "d74f23549e9baefc",
        pattern: "; {0,2}(?:Xenta |Luna |)(TAB[234][0-9]{2}|TAB0[78]-\\d{3}|TAB0?9-\\d{3}|TAB1[03]-\\d{3}|SMP\\d{2}-\\d{3})(?: Build|\\) AppleWebKit)",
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
        index: 3847usize,
        id: "dced3de174f8219a",
        pattern: "; {0,2}(?:Odys\\-|ODYS\\-|ODYS )([^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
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
        index: 3854usize,
        id: "223fdd66e02bc00e",
        pattern: "; {0,2}(?:Skate|SKATE|ZTE-SKATE)([^;/]*)(?: Build|\\) AppleWebKit)",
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
        index: 3825usize,
        id: "b7d96d521376c24e",
        pattern: "; {0,2}(?:Blade|BLADE|ZTE-BLADE)([^;/]*)(?: Build|\\) AppleWebKit)",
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
        index: 3336usize,
        id: "11c38cfe29a41e0a",
        pattern: "--EXPECT(?:F|REGEX)?--\\s*(?:Parse|Fatal) error",
        engine: "PHP PCRE2",
        url: "https://github.com/nikic/PHP-Parser/blob/1aa08bf07171e5237490f05e9db648f50abfce0a/test_old/run.php",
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
        index: 4620usize,
        id: "0f9ef617a498033a",
        pattern: "Android\\s(1|2\\.[01])",
        engine: "PHP PCRE2",
        url: "https://github.com/bcit-ci/CodeIgniter/blob/3658d731eaabe6117298a105ffb5b9dd59e190ce/system/helpers/download_helper.php",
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
        index: 13530usize,
        id: "c4b81c446b72842e",
        pattern: "login\\s(in|at):\\s(%s\\s)?%s:%s\\n",
        engine: "YARA regex",
        url: "https://github.com/Neo23x0/signature-base/blob/e737ebd96c27a52ee99485d4d3e02e9c256d1d3a/yara/apt_triton_mal_sshdoor.yar",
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
        index: 7531usize,
        id: "1c1fc044bd7feb79",
        pattern: "\\\\\\\\.\\\\pipe\\\\(VBoxTrayIPC|VBoxMiniRdDN)",
        engine: "YARA regex",
        url: "https://github.com/Yara-Rules/rules/blob/0f93570194a80d2f2032869055808b0ddcdfb360/utils/suspicious_strings.yar",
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
        index: 13154usize,
        id: "8830e78a99f6c907",
        pattern: "com.esri.(earth).phone/(\\d+)\\.(\\d+)(?:\\.(\\d+)|)",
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
    fn setup_native_475176892653fdc0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_475176892653FDC0,
        GROUP_NAME,
        "count_pcre_0_2_wiko_cink_475176892653fdc0"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_475176892653fdc0)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_475176892653fdc0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_475176892653fdc0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_475176892653fdc0)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_475176892653fdc0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_475176892653fdc0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_475176892653fdc0)]
    #[bench::zero_run(args = (7usize), setup = setup_native_475176892653fdc0)]
    #[bench::space_run(args = (8usize), setup = setup_native_475176892653fdc0)]
    #[bench::newline_run(args = (9usize), setup = setup_native_475176892653fdc0)]
    #[bench::alternating(args = (10usize), setup = setup_native_475176892653fdc0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_475176892653fdc0)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_475176892653fdc0)]
    fn native_475176892653fdc0(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_475176892653fdc0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_475176892653fdc0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_475176892653FDC0,
        GROUP_NAME,
        "count_rust_0_2_wiko_cink_475176892653fdc0"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_475176892653fdc0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_475176892653fdc0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_475176892653fdc0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_475176892653fdc0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_475176892653fdc0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_475176892653fdc0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_475176892653fdc0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_475176892653fdc0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_475176892653fdc0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_475176892653fdc0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_475176892653fdc0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_475176892653fdc0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_475176892653fdc0)]
    fn rust_475176892653fdc0(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_475176892653fdc0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_475176892653fdc0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_475176892653FDC0,
        GROUP_NAME,
        "count_rust_0_2_wiko_cink_475176892653fdc0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_475176892653fdc0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_475176892653fdc0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_475176892653fdc0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_475176892653fdc0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_475176892653fdc0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_475176892653fdc0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_475176892653fdc0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_475176892653fdc0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_475176892653fdc0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_475176892653fdc0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_475176892653fdc0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_475176892653fdc0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_475176892653fdc0)]
    fn reference_475176892653fdc0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_475176892653fdc0"
        );
        std::hint::black_box(result)
    }
    fn setup_native_cd309970c1628e9e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_CD309970C1628E9E,
        GROUP_NAME,
        "count_pcre_0_2_intex_aqua_cd309970c1628e9e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_cd309970c1628e9e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_cd309970c1628e9e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_cd309970c1628e9e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_cd309970c1628e9e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_cd309970c1628e9e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_cd309970c1628e9e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_cd309970c1628e9e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_cd309970c1628e9e)]
    #[bench::space_run(args = (8usize), setup = setup_native_cd309970c1628e9e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_cd309970c1628e9e)]
    #[bench::alternating(args = (10usize), setup = setup_native_cd309970c1628e9e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_cd309970c1628e9e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_cd309970c1628e9e)]
    fn native_cd309970c1628e9e(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_cd309970c1628e9e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_cd309970c1628e9e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_CD309970C1628E9E,
        GROUP_NAME,
        "count_rust_0_2_intex_aqua_cd309970c1628e9e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_cd309970c1628e9e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_cd309970c1628e9e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_cd309970c1628e9e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_cd309970c1628e9e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_cd309970c1628e9e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_cd309970c1628e9e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_cd309970c1628e9e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_cd309970c1628e9e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_cd309970c1628e9e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_cd309970c1628e9e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_cd309970c1628e9e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_cd309970c1628e9e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_cd309970c1628e9e)]
    fn rust_cd309970c1628e9e(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_cd309970c1628e9e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_cd309970c1628e9e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CD309970C1628E9E,
        GROUP_NAME,
        "count_rust_0_2_intex_aqua_cd309970c1628e9e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_cd309970c1628e9e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_cd309970c1628e9e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_cd309970c1628e9e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_cd309970c1628e9e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_cd309970c1628e9e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_cd309970c1628e9e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_cd309970c1628e9e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_cd309970c1628e9e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_cd309970c1628e9e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_cd309970c1628e9e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_cd309970c1628e9e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_cd309970c1628e9e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_cd309970c1628e9e)]
    fn reference_cd309970c1628e9e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_cd309970c1628e9e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ca07e76290767a16(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_CA07E76290767A16,
        GROUP_NAME,
        "count_pcre_0_2_lava_iris_ca07e76290767a16"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ca07e76290767a16)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ca07e76290767a16)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ca07e76290767a16)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ca07e76290767a16)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ca07e76290767a16)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ca07e76290767a16)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ca07e76290767a16)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ca07e76290767a16)]
    #[bench::space_run(args = (8usize), setup = setup_native_ca07e76290767a16)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ca07e76290767a16)]
    #[bench::alternating(args = (10usize), setup = setup_native_ca07e76290767a16)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ca07e76290767a16)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ca07e76290767a16)]
    fn native_ca07e76290767a16(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ca07e76290767a16"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ca07e76290767a16(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_CA07E76290767A16,
        GROUP_NAME,
        "count_rust_0_2_lava_iris_ca07e76290767a16"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ca07e76290767a16)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ca07e76290767a16)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ca07e76290767a16)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ca07e76290767a16)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ca07e76290767a16)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ca07e76290767a16)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ca07e76290767a16)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ca07e76290767a16)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ca07e76290767a16)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ca07e76290767a16)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ca07e76290767a16)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ca07e76290767a16)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ca07e76290767a16)]
    fn rust_ca07e76290767a16(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ca07e76290767a16"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ca07e76290767a16(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CA07E76290767A16,
        GROUP_NAME,
        "count_rust_0_2_lava_iris_ca07e76290767a16"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ca07e76290767a16)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ca07e76290767a16)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ca07e76290767a16)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ca07e76290767a16)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ca07e76290767a16)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ca07e76290767a16)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ca07e76290767a16)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ca07e76290767a16)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ca07e76290767a16)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ca07e76290767a16)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ca07e76290767a16)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ca07e76290767a16)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ca07e76290767a16)]
    fn reference_ca07e76290767a16(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ca07e76290767a16"
        );
        std::hint::black_box(result)
    }
    fn setup_native_effe46f70861cd36(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_EFFE46F70861CD36,
        GROUP_NAME,
        "count_pcre_0_2_alcatel_one_effe46f70861cd36"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_effe46f70861cd36)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_effe46f70861cd36)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_effe46f70861cd36)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_effe46f70861cd36)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_effe46f70861cd36)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_effe46f70861cd36)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_effe46f70861cd36)]
    #[bench::zero_run(args = (7usize), setup = setup_native_effe46f70861cd36)]
    #[bench::space_run(args = (8usize), setup = setup_native_effe46f70861cd36)]
    #[bench::newline_run(args = (9usize), setup = setup_native_effe46f70861cd36)]
    #[bench::alternating(args = (10usize), setup = setup_native_effe46f70861cd36)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_effe46f70861cd36)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_effe46f70861cd36)]
    fn native_effe46f70861cd36(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_effe46f70861cd36"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_effe46f70861cd36(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_EFFE46F70861CD36,
        GROUP_NAME,
        "count_rust_0_2_alcatel_one_effe46f70861cd36"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_effe46f70861cd36)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_effe46f70861cd36)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_effe46f70861cd36)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_effe46f70861cd36)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_effe46f70861cd36)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_effe46f70861cd36)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_effe46f70861cd36)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_effe46f70861cd36)]
    #[bench::space_run(args = (8usize), setup = setup_rust_effe46f70861cd36)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_effe46f70861cd36)]
    #[bench::alternating(args = (10usize), setup = setup_rust_effe46f70861cd36)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_effe46f70861cd36)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_effe46f70861cd36)]
    fn rust_effe46f70861cd36(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_effe46f70861cd36"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_effe46f70861cd36(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_EFFE46F70861CD36,
        GROUP_NAME,
        "count_rust_0_2_alcatel_one_effe46f70861cd36"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_effe46f70861cd36)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_effe46f70861cd36)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_effe46f70861cd36)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_effe46f70861cd36)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_effe46f70861cd36)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_effe46f70861cd36)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_effe46f70861cd36)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_effe46f70861cd36)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_effe46f70861cd36)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_effe46f70861cd36)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_effe46f70861cd36)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_effe46f70861cd36)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_effe46f70861cd36)]
    fn reference_effe46f70861cd36(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_effe46f70861cd36"
        );
        std::hint::black_box(result)
    }
    fn setup_native_080d7472550ad9a0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_080D7472550AD9A0,
        GROUP_NAME,
        "count_pcre_0_2_zopo_zopo_080d7472550ad9a0"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_080d7472550ad9a0)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_080d7472550ad9a0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_080d7472550ad9a0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_080d7472550ad9a0)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_080d7472550ad9a0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_080d7472550ad9a0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_080d7472550ad9a0)]
    #[bench::zero_run(args = (7usize), setup = setup_native_080d7472550ad9a0)]
    #[bench::space_run(args = (8usize), setup = setup_native_080d7472550ad9a0)]
    #[bench::newline_run(args = (9usize), setup = setup_native_080d7472550ad9a0)]
    #[bench::alternating(args = (10usize), setup = setup_native_080d7472550ad9a0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_080d7472550ad9a0)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_080d7472550ad9a0)]
    fn native_080d7472550ad9a0(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_080d7472550ad9a0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_080d7472550ad9a0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_080D7472550AD9A0,
        GROUP_NAME,
        "count_rust_0_2_zopo_zopo_080d7472550ad9a0"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_080d7472550ad9a0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_080d7472550ad9a0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_080d7472550ad9a0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_080d7472550ad9a0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_080d7472550ad9a0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_080d7472550ad9a0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_080d7472550ad9a0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_080d7472550ad9a0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_080d7472550ad9a0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_080d7472550ad9a0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_080d7472550ad9a0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_080d7472550ad9a0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_080d7472550ad9a0)]
    fn rust_080d7472550ad9a0(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_080d7472550ad9a0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_080d7472550ad9a0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_080D7472550AD9A0,
        GROUP_NAME,
        "count_rust_0_2_zopo_zopo_080d7472550ad9a0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_080d7472550ad9a0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_080d7472550ad9a0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_080d7472550ad9a0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_080d7472550ad9a0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_080d7472550ad9a0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_080d7472550ad9a0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_080d7472550ad9a0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_080d7472550ad9a0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_080d7472550ad9a0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_080d7472550ad9a0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_080d7472550ad9a0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_080d7472550ad9a0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_080d7472550ad9a0)]
    fn reference_080d7472550ad9a0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_080d7472550ad9a0"
        );
        std::hint::black_box(result)
    }
    fn setup_native_5a655513f4e05870(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_5A655513F4E05870,
        GROUP_NAME,
        "count_pcre_0_2_positivo_ypy_5a655513f4e05870"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_5a655513f4e05870)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_5a655513f4e05870)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_5a655513f4e05870)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_5a655513f4e05870)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_5a655513f4e05870)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_5a655513f4e05870)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_5a655513f4e05870)]
    #[bench::zero_run(args = (7usize), setup = setup_native_5a655513f4e05870)]
    #[bench::space_run(args = (8usize), setup = setup_native_5a655513f4e05870)]
    #[bench::newline_run(args = (9usize), setup = setup_native_5a655513f4e05870)]
    #[bench::alternating(args = (10usize), setup = setup_native_5a655513f4e05870)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_5a655513f4e05870)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_5a655513f4e05870)]
    fn native_5a655513f4e05870(input: support::Input) -> usize {
        let result = native_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_5a655513f4e05870"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5a655513f4e05870(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5A655513F4E05870,
        GROUP_NAME,
        "count_rust_0_2_positivo_ypy_5a655513f4e05870"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5a655513f4e05870)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5a655513f4e05870)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5a655513f4e05870)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5a655513f4e05870)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5a655513f4e05870)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5a655513f4e05870)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5a655513f4e05870)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5a655513f4e05870)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5a655513f4e05870)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5a655513f4e05870)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5a655513f4e05870)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5a655513f4e05870)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5a655513f4e05870)]
    fn rust_5a655513f4e05870(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5a655513f4e05870"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5a655513f4e05870(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5A655513F4E05870,
        GROUP_NAME,
        "count_rust_0_2_positivo_ypy_5a655513f4e05870"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5a655513f4e05870)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5a655513f4e05870)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5a655513f4e05870)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5a655513f4e05870)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5a655513f4e05870)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5a655513f4e05870)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5a655513f4e05870)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5a655513f4e05870)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5a655513f4e05870)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5a655513f4e05870)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5a655513f4e05870)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5a655513f4e05870)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5a655513f4e05870)]
    fn reference_5a655513f4e05870(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5a655513f4e05870"
        );
        std::hint::black_box(result)
    }
    fn setup_native_91cd2c535650e7d9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_91CD2C535650E7D9,
        GROUP_NAME,
        "count_pcre_0_2_prestigio_pap_91cd2c535650e7d9"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_91cd2c535650e7d9)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_91cd2c535650e7d9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_91cd2c535650e7d9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_91cd2c535650e7d9)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_91cd2c535650e7d9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_91cd2c535650e7d9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_91cd2c535650e7d9)]
    #[bench::zero_run(args = (7usize), setup = setup_native_91cd2c535650e7d9)]
    #[bench::space_run(args = (8usize), setup = setup_native_91cd2c535650e7d9)]
    #[bench::newline_run(args = (9usize), setup = setup_native_91cd2c535650e7d9)]
    #[bench::alternating(args = (10usize), setup = setup_native_91cd2c535650e7d9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_91cd2c535650e7d9)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_91cd2c535650e7d9)]
    fn native_91cd2c535650e7d9(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_91cd2c535650e7d9"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_91cd2c535650e7d9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_91CD2C535650E7D9,
        GROUP_NAME,
        "count_rust_0_2_prestigio_pap_91cd2c535650e7d9"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_91cd2c535650e7d9)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_91cd2c535650e7d9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_91cd2c535650e7d9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_91cd2c535650e7d9)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_91cd2c535650e7d9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_91cd2c535650e7d9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_91cd2c535650e7d9)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_91cd2c535650e7d9)]
    #[bench::space_run(args = (8usize), setup = setup_rust_91cd2c535650e7d9)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_91cd2c535650e7d9)]
    #[bench::alternating(args = (10usize), setup = setup_rust_91cd2c535650e7d9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_91cd2c535650e7d9)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_91cd2c535650e7d9)]
    fn rust_91cd2c535650e7d9(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_91cd2c535650e7d9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_91cd2c535650e7d9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_91CD2C535650E7D9,
        GROUP_NAME,
        "count_rust_0_2_prestigio_pap_91cd2c535650e7d9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_91cd2c535650e7d9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_91cd2c535650e7d9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_91cd2c535650e7d9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_91cd2c535650e7d9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_91cd2c535650e7d9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_91cd2c535650e7d9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_91cd2c535650e7d9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_91cd2c535650e7d9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_91cd2c535650e7d9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_91cd2c535650e7d9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_91cd2c535650e7d9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_91cd2c535650e7d9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_91cd2c535650e7d9)]
    fn reference_91cd2c535650e7d9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_91cd2c535650e7d9"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f89a91e4f56de692(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F89A91E4F56DE692,
        GROUP_NAME,
        "count_pcre_0_2_assistant_ap_f89a91e4f56de692"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f89a91e4f56de692)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f89a91e4f56de692)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f89a91e4f56de692)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f89a91e4f56de692)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f89a91e4f56de692)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f89a91e4f56de692)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f89a91e4f56de692)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f89a91e4f56de692)]
    #[bench::space_run(args = (8usize), setup = setup_native_f89a91e4f56de692)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f89a91e4f56de692)]
    #[bench::alternating(args = (10usize), setup = setup_native_f89a91e4f56de692)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f89a91e4f56de692)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f89a91e4f56de692)]
    fn native_f89a91e4f56de692(input: support::Input) -> usize {
        let result = native_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f89a91e4f56de692"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f89a91e4f56de692(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F89A91E4F56DE692,
        GROUP_NAME,
        "count_rust_0_2_assistant_ap_f89a91e4f56de692"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f89a91e4f56de692)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f89a91e4f56de692)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f89a91e4f56de692)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f89a91e4f56de692)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f89a91e4f56de692)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f89a91e4f56de692)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f89a91e4f56de692)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f89a91e4f56de692)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f89a91e4f56de692)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f89a91e4f56de692)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f89a91e4f56de692)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f89a91e4f56de692)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f89a91e4f56de692)]
    fn rust_f89a91e4f56de692(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f89a91e4f56de692"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f89a91e4f56de692(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F89A91E4F56DE692,
        GROUP_NAME,
        "count_rust_0_2_assistant_ap_f89a91e4f56de692"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f89a91e4f56de692)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f89a91e4f56de692)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f89a91e4f56de692)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f89a91e4f56de692)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f89a91e4f56de692)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f89a91e4f56de692)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f89a91e4f56de692)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f89a91e4f56de692)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f89a91e4f56de692)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f89a91e4f56de692)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f89a91e4f56de692)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f89a91e4f56de692)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f89a91e4f56de692)]
    fn reference_f89a91e4f56de692(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f89a91e4f56de692"
        );
        std::hint::black_box(result)
    }
    fn setup_native_23670f3152e9a3b3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_23670F3152E9A3B3,
        GROUP_NAME,
        "count_pcre_0_2_md_lifetab_23670f3152e9a3b3"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_23670f3152e9a3b3)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_23670f3152e9a3b3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_23670f3152e9a3b3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_23670f3152e9a3b3)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_23670f3152e9a3b3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_23670f3152e9a3b3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_23670f3152e9a3b3)]
    #[bench::zero_run(args = (7usize), setup = setup_native_23670f3152e9a3b3)]
    #[bench::space_run(args = (8usize), setup = setup_native_23670f3152e9a3b3)]
    #[bench::newline_run(args = (9usize), setup = setup_native_23670f3152e9a3b3)]
    #[bench::alternating(args = (10usize), setup = setup_native_23670f3152e9a3b3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_23670f3152e9a3b3)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_23670f3152e9a3b3)]
    fn native_23670f3152e9a3b3(input: support::Input) -> usize {
        let result = native_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_23670f3152e9a3b3"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_23670f3152e9a3b3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_23670F3152E9A3B3,
        GROUP_NAME,
        "count_rust_0_2_md_lifetab_23670f3152e9a3b3"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_23670f3152e9a3b3)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_23670f3152e9a3b3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_23670f3152e9a3b3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_23670f3152e9a3b3)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_23670f3152e9a3b3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_23670f3152e9a3b3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_23670f3152e9a3b3)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_23670f3152e9a3b3)]
    #[bench::space_run(args = (8usize), setup = setup_rust_23670f3152e9a3b3)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_23670f3152e9a3b3)]
    #[bench::alternating(args = (10usize), setup = setup_rust_23670f3152e9a3b3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_23670f3152e9a3b3)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_23670f3152e9a3b3)]
    fn rust_23670f3152e9a3b3(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_23670f3152e9a3b3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_23670f3152e9a3b3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_23670F3152E9A3B3,
        GROUP_NAME,
        "count_rust_0_2_md_lifetab_23670f3152e9a3b3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_23670f3152e9a3b3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_23670f3152e9a3b3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_23670f3152e9a3b3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_23670f3152e9a3b3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_23670f3152e9a3b3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_23670f3152e9a3b3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_23670f3152e9a3b3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_23670f3152e9a3b3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_23670f3152e9a3b3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_23670f3152e9a3b3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_23670f3152e9a3b3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_23670f3152e9a3b3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_23670f3152e9a3b3)]
    fn reference_23670f3152e9a3b3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_23670f3152e9a3b3"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a1cceb4ec3b04c39(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A1CCEB4EC3B04C39,
        GROUP_NAME,
        "count_pcre_0_2_lnv_ll_a1cceb4ec3b04c39"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a1cceb4ec3b04c39)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a1cceb4ec3b04c39)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a1cceb4ec3b04c39)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a1cceb4ec3b04c39)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a1cceb4ec3b04c39)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a1cceb4ec3b04c39)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a1cceb4ec3b04c39)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a1cceb4ec3b04c39)]
    #[bench::space_run(args = (8usize), setup = setup_native_a1cceb4ec3b04c39)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a1cceb4ec3b04c39)]
    #[bench::alternating(args = (10usize), setup = setup_native_a1cceb4ec3b04c39)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a1cceb4ec3b04c39)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a1cceb4ec3b04c39)]
    fn native_a1cceb4ec3b04c39(input: support::Input) -> usize {
        let result = native_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a1cceb4ec3b04c39"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a1cceb4ec3b04c39(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A1CCEB4EC3B04C39,
        GROUP_NAME,
        "count_rust_0_2_lnv_ll_a1cceb4ec3b04c39"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a1cceb4ec3b04c39)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a1cceb4ec3b04c39)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a1cceb4ec3b04c39)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a1cceb4ec3b04c39)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a1cceb4ec3b04c39)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a1cceb4ec3b04c39)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a1cceb4ec3b04c39)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a1cceb4ec3b04c39)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a1cceb4ec3b04c39)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a1cceb4ec3b04c39)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a1cceb4ec3b04c39)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a1cceb4ec3b04c39)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a1cceb4ec3b04c39)]
    fn rust_a1cceb4ec3b04c39(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a1cceb4ec3b04c39"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a1cceb4ec3b04c39(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A1CCEB4EC3B04C39,
        GROUP_NAME,
        "count_rust_0_2_lnv_ll_a1cceb4ec3b04c39"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a1cceb4ec3b04c39)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a1cceb4ec3b04c39)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a1cceb4ec3b04c39)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a1cceb4ec3b04c39)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a1cceb4ec3b04c39)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a1cceb4ec3b04c39)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a1cceb4ec3b04c39)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a1cceb4ec3b04c39)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a1cceb4ec3b04c39)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a1cceb4ec3b04c39)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a1cceb4ec3b04c39)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a1cceb4ec3b04c39)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a1cceb4ec3b04c39)]
    fn reference_a1cceb4ec3b04c39(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a1cceb4ec3b04c39"
        );
        std::hint::black_box(result)
    }
    fn setup_native_1f4e79492b19f64e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_1F4E79492B19F64E,
        GROUP_NAME,
        "count_pcre_0_2_meizu_meizu_1f4e79492b19f64e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_1f4e79492b19f64e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_1f4e79492b19f64e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_1f4e79492b19f64e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_1f4e79492b19f64e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_1f4e79492b19f64e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_1f4e79492b19f64e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_1f4e79492b19f64e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_1f4e79492b19f64e)]
    #[bench::space_run(args = (8usize), setup = setup_native_1f4e79492b19f64e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_1f4e79492b19f64e)]
    #[bench::alternating(args = (10usize), setup = setup_native_1f4e79492b19f64e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_1f4e79492b19f64e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_1f4e79492b19f64e)]
    fn native_1f4e79492b19f64e(input: support::Input) -> usize {
        let result = native_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_1f4e79492b19f64e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1f4e79492b19f64e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1F4E79492B19F64E,
        GROUP_NAME,
        "count_rust_0_2_meizu_meizu_1f4e79492b19f64e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1f4e79492b19f64e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1f4e79492b19f64e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1f4e79492b19f64e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1f4e79492b19f64e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1f4e79492b19f64e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1f4e79492b19f64e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1f4e79492b19f64e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1f4e79492b19f64e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1f4e79492b19f64e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1f4e79492b19f64e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1f4e79492b19f64e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1f4e79492b19f64e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1f4e79492b19f64e)]
    fn rust_1f4e79492b19f64e(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1f4e79492b19f64e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1f4e79492b19f64e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1F4E79492B19F64E,
        GROUP_NAME,
        "count_rust_0_2_meizu_meizu_1f4e79492b19f64e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1f4e79492b19f64e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1f4e79492b19f64e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1f4e79492b19f64e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1f4e79492b19f64e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1f4e79492b19f64e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1f4e79492b19f64e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1f4e79492b19f64e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1f4e79492b19f64e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1f4e79492b19f64e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1f4e79492b19f64e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1f4e79492b19f64e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1f4e79492b19f64e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1f4e79492b19f64e)]
    fn reference_1f4e79492b19f64e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1f4e79492b19f64e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_76251e4ad79e69df(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_76251E4AD79E69DF,
        GROUP_NAME,
        "count_pcre_0_2_ideos_ideos_76251e4ad79e69df"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_76251e4ad79e69df)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_76251e4ad79e69df)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_76251e4ad79e69df)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_76251e4ad79e69df)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_76251e4ad79e69df)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_76251e4ad79e69df)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_76251e4ad79e69df)]
    #[bench::zero_run(args = (7usize), setup = setup_native_76251e4ad79e69df)]
    #[bench::space_run(args = (8usize), setup = setup_native_76251e4ad79e69df)]
    #[bench::newline_run(args = (9usize), setup = setup_native_76251e4ad79e69df)]
    #[bench::alternating(args = (10usize), setup = setup_native_76251e4ad79e69df)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_76251e4ad79e69df)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_76251e4ad79e69df)]
    fn native_76251e4ad79e69df(input: support::Input) -> usize {
        let result = native_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_76251e4ad79e69df"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_76251e4ad79e69df(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_76251E4AD79E69DF,
        GROUP_NAME,
        "count_rust_0_2_ideos_ideos_76251e4ad79e69df"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_76251e4ad79e69df)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_76251e4ad79e69df)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_76251e4ad79e69df)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_76251e4ad79e69df)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_76251e4ad79e69df)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_76251e4ad79e69df)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_76251e4ad79e69df)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_76251e4ad79e69df)]
    #[bench::space_run(args = (8usize), setup = setup_rust_76251e4ad79e69df)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_76251e4ad79e69df)]
    #[bench::alternating(args = (10usize), setup = setup_rust_76251e4ad79e69df)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_76251e4ad79e69df)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_76251e4ad79e69df)]
    fn rust_76251e4ad79e69df(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_76251e4ad79e69df"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_76251e4ad79e69df(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_76251E4AD79E69DF,
        GROUP_NAME,
        "count_rust_0_2_ideos_ideos_76251e4ad79e69df"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_76251e4ad79e69df)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_76251e4ad79e69df)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_76251e4ad79e69df)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_76251e4ad79e69df)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_76251e4ad79e69df)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_76251e4ad79e69df)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_76251e4ad79e69df)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_76251e4ad79e69df)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_76251e4ad79e69df)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_76251e4ad79e69df)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_76251e4ad79e69df)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_76251e4ad79e69df)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_76251e4ad79e69df)]
    fn reference_76251e4ad79e69df(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_76251e4ad79e69df"
        );
        std::hint::black_box(result)
    }
    fn setup_native_fc3a92f03aa942db(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_FC3A92F03AA942DB,
        GROUP_NAME,
        "count_pcre_0_2_intex_intex_fc3a92f03aa942db"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_fc3a92f03aa942db)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_fc3a92f03aa942db)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_fc3a92f03aa942db)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_fc3a92f03aa942db)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_fc3a92f03aa942db)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_fc3a92f03aa942db)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_fc3a92f03aa942db)]
    #[bench::zero_run(args = (7usize), setup = setup_native_fc3a92f03aa942db)]
    #[bench::space_run(args = (8usize), setup = setup_native_fc3a92f03aa942db)]
    #[bench::newline_run(args = (9usize), setup = setup_native_fc3a92f03aa942db)]
    #[bench::alternating(args = (10usize), setup = setup_native_fc3a92f03aa942db)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_fc3a92f03aa942db)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_fc3a92f03aa942db)]
    fn native_fc3a92f03aa942db(input: support::Input) -> usize {
        let result = native_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_fc3a92f03aa942db"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_fc3a92f03aa942db(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_FC3A92F03AA942DB,
        GROUP_NAME,
        "count_rust_0_2_intex_intex_fc3a92f03aa942db"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_fc3a92f03aa942db)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_fc3a92f03aa942db)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_fc3a92f03aa942db)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_fc3a92f03aa942db)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_fc3a92f03aa942db)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_fc3a92f03aa942db)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_fc3a92f03aa942db)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_fc3a92f03aa942db)]
    #[bench::space_run(args = (8usize), setup = setup_rust_fc3a92f03aa942db)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_fc3a92f03aa942db)]
    #[bench::alternating(args = (10usize), setup = setup_rust_fc3a92f03aa942db)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_fc3a92f03aa942db)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_fc3a92f03aa942db)]
    fn rust_fc3a92f03aa942db(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_fc3a92f03aa942db"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_fc3a92f03aa942db(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FC3A92F03AA942DB,
        GROUP_NAME,
        "count_rust_0_2_intex_intex_fc3a92f03aa942db"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_fc3a92f03aa942db)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_fc3a92f03aa942db)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_fc3a92f03aa942db)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_fc3a92f03aa942db)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_fc3a92f03aa942db)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_fc3a92f03aa942db)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_fc3a92f03aa942db)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_fc3a92f03aa942db)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_fc3a92f03aa942db)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_fc3a92f03aa942db)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_fc3a92f03aa942db)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_fc3a92f03aa942db)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_fc3a92f03aa942db)]
    fn reference_fc3a92f03aa942db(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_fc3a92f03aa942db"
        );
        std::hint::black_box(result)
    }
    fn setup_native_18d959a0bb60712e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_18D959A0BB60712E,
        GROUP_NAME,
        "count_pcre_0_2_philips_philips_18d959a0bb60712e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_18d959a0bb60712e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_18d959a0bb60712e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_18d959a0bb60712e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_18d959a0bb60712e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_18d959a0bb60712e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_18d959a0bb60712e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_18d959a0bb60712e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_18d959a0bb60712e)]
    #[bench::space_run(args = (8usize), setup = setup_native_18d959a0bb60712e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_18d959a0bb60712e)]
    #[bench::alternating(args = (10usize), setup = setup_native_18d959a0bb60712e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_18d959a0bb60712e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_18d959a0bb60712e)]
    fn native_18d959a0bb60712e(input: support::Input) -> usize {
        let result = native_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_18d959a0bb60712e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_18d959a0bb60712e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_18D959A0BB60712E,
        GROUP_NAME,
        "count_rust_0_2_philips_philips_18d959a0bb60712e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_18d959a0bb60712e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_18d959a0bb60712e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_18d959a0bb60712e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_18d959a0bb60712e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_18d959a0bb60712e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_18d959a0bb60712e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_18d959a0bb60712e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_18d959a0bb60712e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_18d959a0bb60712e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_18d959a0bb60712e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_18d959a0bb60712e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_18d959a0bb60712e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_18d959a0bb60712e)]
    fn rust_18d959a0bb60712e(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_18d959a0bb60712e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_18d959a0bb60712e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_18D959A0BB60712E,
        GROUP_NAME,
        "count_rust_0_2_philips_philips_18d959a0bb60712e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_18d959a0bb60712e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_18d959a0bb60712e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_18d959a0bb60712e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_18d959a0bb60712e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_18d959a0bb60712e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_18d959a0bb60712e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_18d959a0bb60712e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_18d959a0bb60712e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_18d959a0bb60712e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_18d959a0bb60712e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_18d959a0bb60712e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_18d959a0bb60712e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_18d959a0bb60712e)]
    fn reference_18d959a0bb60712e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_18d959a0bb60712e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_3895e26ca6783eee(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_3895E26CA6783EEE,
        GROUP_NAME,
        "count_pcre_0_2_amoi_amoi_3895e26ca6783eee"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_3895e26ca6783eee)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_3895e26ca6783eee)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_3895e26ca6783eee)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_3895e26ca6783eee)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_3895e26ca6783eee)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_3895e26ca6783eee)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_3895e26ca6783eee)]
    #[bench::zero_run(args = (7usize), setup = setup_native_3895e26ca6783eee)]
    #[bench::space_run(args = (8usize), setup = setup_native_3895e26ca6783eee)]
    #[bench::newline_run(args = (9usize), setup = setup_native_3895e26ca6783eee)]
    #[bench::alternating(args = (10usize), setup = setup_native_3895e26ca6783eee)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_3895e26ca6783eee)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_3895e26ca6783eee)]
    fn native_3895e26ca6783eee(input: support::Input) -> usize {
        let result = native_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_3895e26ca6783eee"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3895e26ca6783eee(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3895E26CA6783EEE,
        GROUP_NAME,
        "count_rust_0_2_amoi_amoi_3895e26ca6783eee"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3895e26ca6783eee)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3895e26ca6783eee)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3895e26ca6783eee)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3895e26ca6783eee)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3895e26ca6783eee)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3895e26ca6783eee)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3895e26ca6783eee)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3895e26ca6783eee)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3895e26ca6783eee)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3895e26ca6783eee)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3895e26ca6783eee)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3895e26ca6783eee)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3895e26ca6783eee)]
    fn rust_3895e26ca6783eee(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3895e26ca6783eee"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3895e26ca6783eee(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3895E26CA6783EEE,
        GROUP_NAME,
        "count_rust_0_2_amoi_amoi_3895e26ca6783eee"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3895e26ca6783eee)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3895e26ca6783eee)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3895e26ca6783eee)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3895e26ca6783eee)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3895e26ca6783eee)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3895e26ca6783eee)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3895e26ca6783eee)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3895e26ca6783eee)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3895e26ca6783eee)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3895e26ca6783eee)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3895e26ca6783eee)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3895e26ca6783eee)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3895e26ca6783eee)]
    fn reference_3895e26ca6783eee(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3895e26ca6783eee"
        );
        std::hint::black_box(result)
    }
    fn setup_native_2c967fc57cbcfe81(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_2C967FC57CBCFE81,
        GROUP_NAME,
        "count_pcre_0_2_dell_dell_2c967fc57cbcfe81"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_2c967fc57cbcfe81)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_2c967fc57cbcfe81)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_2c967fc57cbcfe81)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_2c967fc57cbcfe81)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_2c967fc57cbcfe81)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_2c967fc57cbcfe81)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_2c967fc57cbcfe81)]
    #[bench::zero_run(args = (7usize), setup = setup_native_2c967fc57cbcfe81)]
    #[bench::space_run(args = (8usize), setup = setup_native_2c967fc57cbcfe81)]
    #[bench::newline_run(args = (9usize), setup = setup_native_2c967fc57cbcfe81)]
    #[bench::alternating(args = (10usize), setup = setup_native_2c967fc57cbcfe81)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_2c967fc57cbcfe81)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_2c967fc57cbcfe81)]
    fn native_2c967fc57cbcfe81(input: support::Input) -> usize {
        let result = native_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_2c967fc57cbcfe81"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2c967fc57cbcfe81(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2C967FC57CBCFE81,
        GROUP_NAME,
        "count_rust_0_2_dell_dell_2c967fc57cbcfe81"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2c967fc57cbcfe81)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2c967fc57cbcfe81)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2c967fc57cbcfe81)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2c967fc57cbcfe81)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2c967fc57cbcfe81)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2c967fc57cbcfe81)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2c967fc57cbcfe81)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2c967fc57cbcfe81)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2c967fc57cbcfe81)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2c967fc57cbcfe81)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2c967fc57cbcfe81)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2c967fc57cbcfe81)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2c967fc57cbcfe81)]
    fn rust_2c967fc57cbcfe81(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2c967fc57cbcfe81"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2c967fc57cbcfe81(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2C967FC57CBCFE81,
        GROUP_NAME,
        "count_rust_0_2_dell_dell_2c967fc57cbcfe81"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2c967fc57cbcfe81)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2c967fc57cbcfe81)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2c967fc57cbcfe81)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2c967fc57cbcfe81)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2c967fc57cbcfe81)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2c967fc57cbcfe81)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2c967fc57cbcfe81)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2c967fc57cbcfe81)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2c967fc57cbcfe81)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2c967fc57cbcfe81)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2c967fc57cbcfe81)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2c967fc57cbcfe81)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2c967fc57cbcfe81)]
    fn reference_2c967fc57cbcfe81(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2c967fc57cbcfe81"
        );
        std::hint::black_box(result)
    }
    fn setup_native_532e3e44a9bd1009(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_532E3E44A9BD1009,
        GROUP_NAME,
        "count_pcre_0_2_archos_archos_532e3e44a9bd1009"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_532e3e44a9bd1009)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_532e3e44a9bd1009)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_532e3e44a9bd1009)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_532e3e44a9bd1009)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_532e3e44a9bd1009)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_532e3e44a9bd1009)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_532e3e44a9bd1009)]
    #[bench::zero_run(args = (7usize), setup = setup_native_532e3e44a9bd1009)]
    #[bench::space_run(args = (8usize), setup = setup_native_532e3e44a9bd1009)]
    #[bench::newline_run(args = (9usize), setup = setup_native_532e3e44a9bd1009)]
    #[bench::alternating(args = (10usize), setup = setup_native_532e3e44a9bd1009)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_532e3e44a9bd1009)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_532e3e44a9bd1009)]
    fn native_532e3e44a9bd1009(input: support::Input) -> usize {
        let result = native_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_532e3e44a9bd1009"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_532e3e44a9bd1009(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_532E3E44A9BD1009,
        GROUP_NAME,
        "count_rust_0_2_archos_archos_532e3e44a9bd1009"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_532e3e44a9bd1009)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_532e3e44a9bd1009)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_532e3e44a9bd1009)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_532e3e44a9bd1009)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_532e3e44a9bd1009)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_532e3e44a9bd1009)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_532e3e44a9bd1009)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_532e3e44a9bd1009)]
    #[bench::space_run(args = (8usize), setup = setup_rust_532e3e44a9bd1009)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_532e3e44a9bd1009)]
    #[bench::alternating(args = (10usize), setup = setup_rust_532e3e44a9bd1009)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_532e3e44a9bd1009)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_532e3e44a9bd1009)]
    fn rust_532e3e44a9bd1009(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_532e3e44a9bd1009"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_532e3e44a9bd1009(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_532E3E44A9BD1009,
        GROUP_NAME,
        "count_rust_0_2_archos_archos_532e3e44a9bd1009"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_532e3e44a9bd1009)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_532e3e44a9bd1009)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_532e3e44a9bd1009)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_532e3e44a9bd1009)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_532e3e44a9bd1009)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_532e3e44a9bd1009)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_532e3e44a9bd1009)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_532e3e44a9bd1009)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_532e3e44a9bd1009)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_532e3e44a9bd1009)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_532e3e44a9bd1009)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_532e3e44a9bd1009)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_532e3e44a9bd1009)]
    fn reference_532e3e44a9bd1009(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_532e3e44a9bd1009"
        );
        std::hint::black_box(result)
    }
    fn setup_native_98a8825847c42596(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_98A8825847C42596,
        GROUP_NAME,
        "count_pcre_0_2_arnova_arnova_98a8825847c42596"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_98a8825847c42596)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_98a8825847c42596)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_98a8825847c42596)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_98a8825847c42596)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_98a8825847c42596)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_98a8825847c42596)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_98a8825847c42596)]
    #[bench::zero_run(args = (7usize), setup = setup_native_98a8825847c42596)]
    #[bench::space_run(args = (8usize), setup = setup_native_98a8825847c42596)]
    #[bench::newline_run(args = (9usize), setup = setup_native_98a8825847c42596)]
    #[bench::alternating(args = (10usize), setup = setup_native_98a8825847c42596)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_98a8825847c42596)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_98a8825847c42596)]
    fn native_98a8825847c42596(input: support::Input) -> usize {
        let result = native_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_98a8825847c42596"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_98a8825847c42596(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_98A8825847C42596,
        GROUP_NAME,
        "count_rust_0_2_arnova_arnova_98a8825847c42596"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_98a8825847c42596)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_98a8825847c42596)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_98a8825847c42596)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_98a8825847c42596)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_98a8825847c42596)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_98a8825847c42596)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_98a8825847c42596)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_98a8825847c42596)]
    #[bench::space_run(args = (8usize), setup = setup_rust_98a8825847c42596)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_98a8825847c42596)]
    #[bench::alternating(args = (10usize), setup = setup_rust_98a8825847c42596)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_98a8825847c42596)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_98a8825847c42596)]
    fn rust_98a8825847c42596(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_98a8825847c42596"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_98a8825847c42596(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_98A8825847C42596,
        GROUP_NAME,
        "count_rust_0_2_arnova_arnova_98a8825847c42596"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_98a8825847c42596)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_98a8825847c42596)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_98a8825847c42596)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_98a8825847c42596)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_98a8825847c42596)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_98a8825847c42596)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_98a8825847c42596)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_98a8825847c42596)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_98a8825847c42596)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_98a8825847c42596)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_98a8825847c42596)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_98a8825847c42596)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_98a8825847c42596)]
    fn reference_98a8825847c42596(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_98a8825847c42596"
        );
        std::hint::black_box(result)
    }
    fn setup_native_04691e3cf88590ab(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_04691E3CF88590AB,
        GROUP_NAME,
        "count_pcre_0_2_woxter_wxt_04691e3cf88590ab"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_04691e3cf88590ab)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_04691e3cf88590ab)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_04691e3cf88590ab)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_04691e3cf88590ab)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_04691e3cf88590ab)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_04691e3cf88590ab)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_04691e3cf88590ab)]
    #[bench::zero_run(args = (7usize), setup = setup_native_04691e3cf88590ab)]
    #[bench::space_run(args = (8usize), setup = setup_native_04691e3cf88590ab)]
    #[bench::newline_run(args = (9usize), setup = setup_native_04691e3cf88590ab)]
    #[bench::alternating(args = (10usize), setup = setup_native_04691e3cf88590ab)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_04691e3cf88590ab)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_04691e3cf88590ab)]
    fn native_04691e3cf88590ab(input: support::Input) -> usize {
        let result = native_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_04691e3cf88590ab"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_04691e3cf88590ab(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_04691E3CF88590AB,
        GROUP_NAME,
        "count_rust_0_2_woxter_wxt_04691e3cf88590ab"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_04691e3cf88590ab)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_04691e3cf88590ab)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_04691e3cf88590ab)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_04691e3cf88590ab)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_04691e3cf88590ab)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_04691e3cf88590ab)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_04691e3cf88590ab)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_04691e3cf88590ab)]
    #[bench::space_run(args = (8usize), setup = setup_rust_04691e3cf88590ab)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_04691e3cf88590ab)]
    #[bench::alternating(args = (10usize), setup = setup_rust_04691e3cf88590ab)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_04691e3cf88590ab)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_04691e3cf88590ab)]
    fn rust_04691e3cf88590ab(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_04691e3cf88590ab"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_04691e3cf88590ab(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_04691E3CF88590AB,
        GROUP_NAME,
        "count_rust_0_2_woxter_wxt_04691e3cf88590ab"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_04691e3cf88590ab)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_04691e3cf88590ab)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_04691e3cf88590ab)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_04691e3cf88590ab)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_04691e3cf88590ab)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_04691e3cf88590ab)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_04691e3cf88590ab)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_04691e3cf88590ab)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_04691e3cf88590ab)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_04691e3cf88590ab)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_04691e3cf88590ab)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_04691e3cf88590ab)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_04691e3cf88590ab)]
    fn reference_04691e3cf88590ab(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_04691e3cf88590ab"
        );
        std::hint::black_box(result)
    }
    fn setup_native_890a4514fa7e11e1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_890A4514FA7E11E1,
        GROUP_NAME,
        "count_pcre_0_2_malata_malata_890a4514fa7e11e1"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_890a4514fa7e11e1)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_890a4514fa7e11e1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_890a4514fa7e11e1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_890a4514fa7e11e1)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_890a4514fa7e11e1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_890a4514fa7e11e1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_890a4514fa7e11e1)]
    #[bench::zero_run(args = (7usize), setup = setup_native_890a4514fa7e11e1)]
    #[bench::space_run(args = (8usize), setup = setup_native_890a4514fa7e11e1)]
    #[bench::newline_run(args = (9usize), setup = setup_native_890a4514fa7e11e1)]
    #[bench::alternating(args = (10usize), setup = setup_native_890a4514fa7e11e1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_890a4514fa7e11e1)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_890a4514fa7e11e1)]
    fn native_890a4514fa7e11e1(input: support::Input) -> usize {
        let result = native_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_890a4514fa7e11e1"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_890a4514fa7e11e1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_890A4514FA7E11E1,
        GROUP_NAME,
        "count_rust_0_2_malata_malata_890a4514fa7e11e1"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_890a4514fa7e11e1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_890a4514fa7e11e1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_890a4514fa7e11e1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_890a4514fa7e11e1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_890a4514fa7e11e1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_890a4514fa7e11e1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_890a4514fa7e11e1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_890a4514fa7e11e1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_890a4514fa7e11e1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_890a4514fa7e11e1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_890a4514fa7e11e1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_890a4514fa7e11e1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_890a4514fa7e11e1)]
    fn rust_890a4514fa7e11e1(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_890a4514fa7e11e1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_890a4514fa7e11e1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_890A4514FA7E11E1,
        GROUP_NAME,
        "count_rust_0_2_malata_malata_890a4514fa7e11e1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_890a4514fa7e11e1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_890a4514fa7e11e1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_890a4514fa7e11e1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_890a4514fa7e11e1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_890a4514fa7e11e1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_890a4514fa7e11e1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_890a4514fa7e11e1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_890a4514fa7e11e1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_890a4514fa7e11e1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_890a4514fa7e11e1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_890a4514fa7e11e1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_890a4514fa7e11e1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_890a4514fa7e11e1)]
    fn reference_890a4514fa7e11e1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_890a4514fa7e11e1"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b042074187e4b803(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B042074187E4B803,
        GROUP_NAME,
        "count_pcre_0_2_skytex_sx_b042074187e4b803"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b042074187e4b803)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b042074187e4b803)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b042074187e4b803)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b042074187e4b803)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b042074187e4b803)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b042074187e4b803)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b042074187e4b803)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b042074187e4b803)]
    #[bench::space_run(args = (8usize), setup = setup_native_b042074187e4b803)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b042074187e4b803)]
    #[bench::alternating(args = (10usize), setup = setup_native_b042074187e4b803)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b042074187e4b803)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b042074187e4b803)]
    fn native_b042074187e4b803(input: support::Input) -> usize {
        let result = native_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b042074187e4b803"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b042074187e4b803(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B042074187E4B803,
        GROUP_NAME,
        "count_rust_0_2_skytex_sx_b042074187e4b803"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b042074187e4b803)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b042074187e4b803)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b042074187e4b803)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b042074187e4b803)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b042074187e4b803)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b042074187e4b803)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b042074187e4b803)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b042074187e4b803)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b042074187e4b803)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b042074187e4b803)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b042074187e4b803)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b042074187e4b803)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b042074187e4b803)]
    fn rust_b042074187e4b803(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b042074187e4b803"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b042074187e4b803(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B042074187E4B803,
        GROUP_NAME,
        "count_rust_0_2_skytex_sx_b042074187e4b803"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b042074187e4b803)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b042074187e4b803)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b042074187e4b803)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b042074187e4b803)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b042074187e4b803)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b042074187e4b803)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b042074187e4b803)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b042074187e4b803)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b042074187e4b803)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b042074187e4b803)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b042074187e4b803)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b042074187e4b803)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b042074187e4b803)]
    fn reference_b042074187e4b803(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b042074187e4b803"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d9607cb6b249d761(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D9607CB6B249D761,
        GROUP_NAME,
        "count_pcre_0_2_cat_cat_d9607cb6b249d761"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d9607cb6b249d761)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d9607cb6b249d761)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d9607cb6b249d761)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d9607cb6b249d761)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d9607cb6b249d761)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d9607cb6b249d761)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d9607cb6b249d761)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d9607cb6b249d761)]
    #[bench::space_run(args = (8usize), setup = setup_native_d9607cb6b249d761)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d9607cb6b249d761)]
    #[bench::alternating(args = (10usize), setup = setup_native_d9607cb6b249d761)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d9607cb6b249d761)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d9607cb6b249d761)]
    fn native_d9607cb6b249d761(input: support::Input) -> usize {
        let result = native_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d9607cb6b249d761"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d9607cb6b249d761(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D9607CB6B249D761,
        GROUP_NAME,
        "count_rust_0_2_cat_cat_d9607cb6b249d761"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d9607cb6b249d761)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d9607cb6b249d761)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d9607cb6b249d761)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d9607cb6b249d761)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d9607cb6b249d761)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d9607cb6b249d761)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d9607cb6b249d761)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d9607cb6b249d761)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d9607cb6b249d761)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d9607cb6b249d761)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d9607cb6b249d761)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d9607cb6b249d761)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d9607cb6b249d761)]
    fn rust_d9607cb6b249d761(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d9607cb6b249d761"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d9607cb6b249d761(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D9607CB6B249D761,
        GROUP_NAME,
        "count_rust_0_2_cat_cat_d9607cb6b249d761"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d9607cb6b249d761)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d9607cb6b249d761)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d9607cb6b249d761)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d9607cb6b249d761)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d9607cb6b249d761)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d9607cb6b249d761)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d9607cb6b249d761)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d9607cb6b249d761)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d9607cb6b249d761)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d9607cb6b249d761)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d9607cb6b249d761)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d9607cb6b249d761)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d9607cb6b249d761)]
    fn reference_d9607cb6b249d761(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d9607cb6b249d761"
        );
        std::hint::black_box(result)
    }
    fn setup_native_3d5cd1f8765f55b9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_3D5CD1F8765F55B9,
        GROUP_NAME,
        "count_pcre_0_2_zxy_zte_3d5cd1f8765f55b9"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_3d5cd1f8765f55b9)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_3d5cd1f8765f55b9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_3d5cd1f8765f55b9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_3d5cd1f8765f55b9)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_3d5cd1f8765f55b9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_3d5cd1f8765f55b9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_3d5cd1f8765f55b9)]
    #[bench::zero_run(args = (7usize), setup = setup_native_3d5cd1f8765f55b9)]
    #[bench::space_run(args = (8usize), setup = setup_native_3d5cd1f8765f55b9)]
    #[bench::newline_run(args = (9usize), setup = setup_native_3d5cd1f8765f55b9)]
    #[bench::alternating(args = (10usize), setup = setup_native_3d5cd1f8765f55b9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_3d5cd1f8765f55b9)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_3d5cd1f8765f55b9)]
    fn native_3d5cd1f8765f55b9(input: support::Input) -> usize {
        let result = native_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_3d5cd1f8765f55b9"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3d5cd1f8765f55b9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3D5CD1F8765F55B9,
        GROUP_NAME,
        "count_rust_0_2_zxy_zte_3d5cd1f8765f55b9"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3d5cd1f8765f55b9)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3d5cd1f8765f55b9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3d5cd1f8765f55b9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3d5cd1f8765f55b9)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3d5cd1f8765f55b9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3d5cd1f8765f55b9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3d5cd1f8765f55b9)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3d5cd1f8765f55b9)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3d5cd1f8765f55b9)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3d5cd1f8765f55b9)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3d5cd1f8765f55b9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3d5cd1f8765f55b9)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3d5cd1f8765f55b9)]
    fn rust_3d5cd1f8765f55b9(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3d5cd1f8765f55b9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3d5cd1f8765f55b9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3D5CD1F8765F55B9,
        GROUP_NAME,
        "count_rust_0_2_zxy_zte_3d5cd1f8765f55b9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3d5cd1f8765f55b9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3d5cd1f8765f55b9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3d5cd1f8765f55b9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3d5cd1f8765f55b9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3d5cd1f8765f55b9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3d5cd1f8765f55b9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3d5cd1f8765f55b9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3d5cd1f8765f55b9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3d5cd1f8765f55b9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3d5cd1f8765f55b9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3d5cd1f8765f55b9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3d5cd1f8765f55b9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3d5cd1f8765f55b9)]
    fn reference_3d5cd1f8765f55b9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3d5cd1f8765f55b9"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d74f23549e9baefc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D74F23549E9BAEFC,
        GROUP_NAME,
        "count_pcre_0_2_xenta_luna_d74f23549e9baefc"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d74f23549e9baefc)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d74f23549e9baefc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d74f23549e9baefc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d74f23549e9baefc)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d74f23549e9baefc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d74f23549e9baefc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d74f23549e9baefc)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d74f23549e9baefc)]
    #[bench::space_run(args = (8usize), setup = setup_native_d74f23549e9baefc)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d74f23549e9baefc)]
    #[bench::alternating(args = (10usize), setup = setup_native_d74f23549e9baefc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d74f23549e9baefc)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d74f23549e9baefc)]
    fn native_d74f23549e9baefc(input: support::Input) -> usize {
        let result = native_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d74f23549e9baefc"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d74f23549e9baefc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D74F23549E9BAEFC,
        GROUP_NAME,
        "count_rust_0_2_xenta_luna_d74f23549e9baefc"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d74f23549e9baefc)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d74f23549e9baefc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d74f23549e9baefc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d74f23549e9baefc)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d74f23549e9baefc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d74f23549e9baefc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d74f23549e9baefc)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d74f23549e9baefc)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d74f23549e9baefc)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d74f23549e9baefc)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d74f23549e9baefc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d74f23549e9baefc)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d74f23549e9baefc)]
    fn rust_d74f23549e9baefc(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d74f23549e9baefc"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d74f23549e9baefc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D74F23549E9BAEFC,
        GROUP_NAME,
        "count_rust_0_2_xenta_luna_d74f23549e9baefc"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d74f23549e9baefc)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d74f23549e9baefc)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d74f23549e9baefc)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d74f23549e9baefc)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d74f23549e9baefc)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d74f23549e9baefc)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d74f23549e9baefc)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d74f23549e9baefc)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d74f23549e9baefc)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d74f23549e9baefc)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d74f23549e9baefc)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d74f23549e9baefc)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d74f23549e9baefc)]
    fn reference_d74f23549e9baefc(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d74f23549e9baefc"
        );
        std::hint::black_box(result)
    }
    fn setup_native_dced3de174f8219a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_DCED3DE174F8219A,
        GROUP_NAME,
        "count_pcre_0_2_odys_odys_dced3de174f8219a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_dced3de174f8219a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_dced3de174f8219a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_dced3de174f8219a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_dced3de174f8219a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_dced3de174f8219a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_dced3de174f8219a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_dced3de174f8219a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_dced3de174f8219a)]
    #[bench::space_run(args = (8usize), setup = setup_native_dced3de174f8219a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_dced3de174f8219a)]
    #[bench::alternating(args = (10usize), setup = setup_native_dced3de174f8219a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_dced3de174f8219a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_dced3de174f8219a)]
    fn native_dced3de174f8219a(input: support::Input) -> usize {
        let result = native_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_dced3de174f8219a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_dced3de174f8219a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_DCED3DE174F8219A,
        GROUP_NAME,
        "count_rust_0_2_odys_odys_dced3de174f8219a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_dced3de174f8219a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_dced3de174f8219a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_dced3de174f8219a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_dced3de174f8219a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_dced3de174f8219a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_dced3de174f8219a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_dced3de174f8219a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_dced3de174f8219a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_dced3de174f8219a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_dced3de174f8219a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_dced3de174f8219a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_dced3de174f8219a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_dced3de174f8219a)]
    fn rust_dced3de174f8219a(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_dced3de174f8219a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_dced3de174f8219a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DCED3DE174F8219A,
        GROUP_NAME,
        "count_rust_0_2_odys_odys_dced3de174f8219a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_dced3de174f8219a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_dced3de174f8219a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_dced3de174f8219a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_dced3de174f8219a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_dced3de174f8219a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_dced3de174f8219a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_dced3de174f8219a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_dced3de174f8219a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_dced3de174f8219a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_dced3de174f8219a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_dced3de174f8219a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_dced3de174f8219a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_dced3de174f8219a)]
    fn reference_dced3de174f8219a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_dced3de174f8219a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_223fdd66e02bc00e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_223FDD66E02BC00E,
        GROUP_NAME,
        "count_pcre_0_2_skate_skate_223fdd66e02bc00e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_223fdd66e02bc00e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_223fdd66e02bc00e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_223fdd66e02bc00e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_223fdd66e02bc00e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_223fdd66e02bc00e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_223fdd66e02bc00e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_223fdd66e02bc00e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_223fdd66e02bc00e)]
    #[bench::space_run(args = (8usize), setup = setup_native_223fdd66e02bc00e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_223fdd66e02bc00e)]
    #[bench::alternating(args = (10usize), setup = setup_native_223fdd66e02bc00e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_223fdd66e02bc00e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_223fdd66e02bc00e)]
    fn native_223fdd66e02bc00e(input: support::Input) -> usize {
        let result = native_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_223fdd66e02bc00e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_223fdd66e02bc00e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_223FDD66E02BC00E,
        GROUP_NAME,
        "count_rust_0_2_skate_skate_223fdd66e02bc00e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_223fdd66e02bc00e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_223fdd66e02bc00e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_223fdd66e02bc00e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_223fdd66e02bc00e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_223fdd66e02bc00e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_223fdd66e02bc00e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_223fdd66e02bc00e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_223fdd66e02bc00e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_223fdd66e02bc00e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_223fdd66e02bc00e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_223fdd66e02bc00e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_223fdd66e02bc00e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_223fdd66e02bc00e)]
    fn rust_223fdd66e02bc00e(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_223fdd66e02bc00e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_223fdd66e02bc00e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_223FDD66E02BC00E,
        GROUP_NAME,
        "count_rust_0_2_skate_skate_223fdd66e02bc00e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_223fdd66e02bc00e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_223fdd66e02bc00e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_223fdd66e02bc00e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_223fdd66e02bc00e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_223fdd66e02bc00e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_223fdd66e02bc00e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_223fdd66e02bc00e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_223fdd66e02bc00e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_223fdd66e02bc00e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_223fdd66e02bc00e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_223fdd66e02bc00e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_223fdd66e02bc00e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_223fdd66e02bc00e)]
    fn reference_223fdd66e02bc00e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_223fdd66e02bc00e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b7d96d521376c24e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B7D96D521376C24E,
        GROUP_NAME,
        "count_pcre_0_2_blade_blade_b7d96d521376c24e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b7d96d521376c24e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b7d96d521376c24e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b7d96d521376c24e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b7d96d521376c24e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b7d96d521376c24e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b7d96d521376c24e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b7d96d521376c24e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b7d96d521376c24e)]
    #[bench::space_run(args = (8usize), setup = setup_native_b7d96d521376c24e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b7d96d521376c24e)]
    #[bench::alternating(args = (10usize), setup = setup_native_b7d96d521376c24e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b7d96d521376c24e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b7d96d521376c24e)]
    fn native_b7d96d521376c24e(input: support::Input) -> usize {
        let result = native_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b7d96d521376c24e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b7d96d521376c24e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B7D96D521376C24E,
        GROUP_NAME,
        "count_rust_0_2_blade_blade_b7d96d521376c24e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b7d96d521376c24e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b7d96d521376c24e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b7d96d521376c24e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b7d96d521376c24e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b7d96d521376c24e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b7d96d521376c24e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b7d96d521376c24e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b7d96d521376c24e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b7d96d521376c24e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b7d96d521376c24e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b7d96d521376c24e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b7d96d521376c24e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b7d96d521376c24e)]
    fn rust_b7d96d521376c24e(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b7d96d521376c24e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b7d96d521376c24e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B7D96D521376C24E,
        GROUP_NAME,
        "count_rust_0_2_blade_blade_b7d96d521376c24e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b7d96d521376c24e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b7d96d521376c24e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b7d96d521376c24e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b7d96d521376c24e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b7d96d521376c24e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b7d96d521376c24e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b7d96d521376c24e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b7d96d521376c24e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b7d96d521376c24e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b7d96d521376c24e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b7d96d521376c24e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b7d96d521376c24e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b7d96d521376c24e)]
    fn reference_b7d96d521376c24e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b7d96d521376c24e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_11c38cfe29a41e0a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_11C38CFE29A41E0A,
        GROUP_NAME,
        "count_rust_expect_f_regex_s_11c38cfe29a41e0a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_11c38cfe29a41e0a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_11c38cfe29a41e0a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_11c38cfe29a41e0a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_11c38cfe29a41e0a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_11c38cfe29a41e0a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_11c38cfe29a41e0a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_11c38cfe29a41e0a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_11c38cfe29a41e0a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_11c38cfe29a41e0a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_11c38cfe29a41e0a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_11c38cfe29a41e0a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_11c38cfe29a41e0a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_11c38cfe29a41e0a)]
    fn rust_11c38cfe29a41e0a(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_11c38cfe29a41e0a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_11c38cfe29a41e0a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_11C38CFE29A41E0A,
        GROUP_NAME,
        "count_rust_expect_f_regex_s_11c38cfe29a41e0a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_11c38cfe29a41e0a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_11c38cfe29a41e0a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_11c38cfe29a41e0a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_11c38cfe29a41e0a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_11c38cfe29a41e0a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_11c38cfe29a41e0a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_11c38cfe29a41e0a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_11c38cfe29a41e0a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_11c38cfe29a41e0a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_11c38cfe29a41e0a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_11c38cfe29a41e0a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_11c38cfe29a41e0a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_11c38cfe29a41e0a)]
    fn reference_11c38cfe29a41e0a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_11c38cfe29a41e0a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_0f9ef617a498033a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_0F9EF617A498033A,
        GROUP_NAME,
        "count_pcre_android_s_1_2_0f9ef617a498033a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_0f9ef617a498033a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_0f9ef617a498033a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_0f9ef617a498033a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_0f9ef617a498033a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_0f9ef617a498033a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_0f9ef617a498033a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_0f9ef617a498033a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_0f9ef617a498033a)]
    #[bench::space_run(args = (8usize), setup = setup_native_0f9ef617a498033a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_0f9ef617a498033a)]
    #[bench::alternating(args = (10usize), setup = setup_native_0f9ef617a498033a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_0f9ef617a498033a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_0f9ef617a498033a)]
    fn native_0f9ef617a498033a(input: support::Input) -> usize {
        let result = native_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_0f9ef617a498033a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0f9ef617a498033a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0F9EF617A498033A,
        GROUP_NAME,
        "count_rust_android_s_1_2_0f9ef617a498033a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0f9ef617a498033a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0f9ef617a498033a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0f9ef617a498033a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0f9ef617a498033a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0f9ef617a498033a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0f9ef617a498033a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0f9ef617a498033a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0f9ef617a498033a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0f9ef617a498033a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0f9ef617a498033a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0f9ef617a498033a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0f9ef617a498033a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0f9ef617a498033a)]
    fn rust_0f9ef617a498033a(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0f9ef617a498033a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0f9ef617a498033a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0F9EF617A498033A,
        GROUP_NAME,
        "count_rust_android_s_1_2_0f9ef617a498033a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0f9ef617a498033a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0f9ef617a498033a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0f9ef617a498033a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0f9ef617a498033a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0f9ef617a498033a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0f9ef617a498033a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0f9ef617a498033a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0f9ef617a498033a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0f9ef617a498033a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0f9ef617a498033a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0f9ef617a498033a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0f9ef617a498033a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0f9ef617a498033a)]
    fn reference_0f9ef617a498033a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0f9ef617a498033a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c4b81c446b72842e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_C4B81C446B72842E,
        GROUP_NAME,
        "count_pcre_login_s_in_at_c4b81c446b72842e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_c4b81c446b72842e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c4b81c446b72842e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c4b81c446b72842e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c4b81c446b72842e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c4b81c446b72842e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c4b81c446b72842e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c4b81c446b72842e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c4b81c446b72842e)]
    #[bench::space_run(args = (8usize), setup = setup_native_c4b81c446b72842e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c4b81c446b72842e)]
    #[bench::alternating(args = (10usize), setup = setup_native_c4b81c446b72842e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c4b81c446b72842e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c4b81c446b72842e)]
    fn native_c4b81c446b72842e(input: support::Input) -> usize {
        let result = native_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c4b81c446b72842e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c4b81c446b72842e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C4B81C446B72842E,
        GROUP_NAME,
        "count_rust_login_s_in_at_c4b81c446b72842e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c4b81c446b72842e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c4b81c446b72842e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c4b81c446b72842e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c4b81c446b72842e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c4b81c446b72842e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c4b81c446b72842e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c4b81c446b72842e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c4b81c446b72842e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c4b81c446b72842e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c4b81c446b72842e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c4b81c446b72842e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c4b81c446b72842e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c4b81c446b72842e)]
    fn rust_c4b81c446b72842e(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c4b81c446b72842e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c4b81c446b72842e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C4B81C446B72842E,
        GROUP_NAME,
        "count_rust_login_s_in_at_c4b81c446b72842e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c4b81c446b72842e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c4b81c446b72842e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c4b81c446b72842e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c4b81c446b72842e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c4b81c446b72842e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c4b81c446b72842e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c4b81c446b72842e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c4b81c446b72842e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c4b81c446b72842e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c4b81c446b72842e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c4b81c446b72842e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c4b81c446b72842e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c4b81c446b72842e)]
    fn reference_c4b81c446b72842e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c4b81c446b72842e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_1c1fc044bd7feb79(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_1C1FC044BD7FEB79,
        GROUP_NAME,
        "count_pcre_pipe_vboxtrayipc_vboxminirdd_1c1fc044bd7feb79"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_1c1fc044bd7feb79)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_1c1fc044bd7feb79)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_1c1fc044bd7feb79)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_1c1fc044bd7feb79)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_1c1fc044bd7feb79)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_1c1fc044bd7feb79)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_1c1fc044bd7feb79)]
    #[bench::zero_run(args = (7usize), setup = setup_native_1c1fc044bd7feb79)]
    #[bench::space_run(args = (8usize), setup = setup_native_1c1fc044bd7feb79)]
    #[bench::newline_run(args = (9usize), setup = setup_native_1c1fc044bd7feb79)]
    #[bench::alternating(args = (10usize), setup = setup_native_1c1fc044bd7feb79)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_1c1fc044bd7feb79)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_1c1fc044bd7feb79)]
    fn native_1c1fc044bd7feb79(input: support::Input) -> usize {
        let result = native_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_1c1fc044bd7feb79"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1c1fc044bd7feb79(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1C1FC044BD7FEB79,
        GROUP_NAME,
        "count_rust_pipe_vboxtrayipc_vboxminirdd_1c1fc044bd7feb79"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1c1fc044bd7feb79)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1c1fc044bd7feb79)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1c1fc044bd7feb79)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1c1fc044bd7feb79)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1c1fc044bd7feb79)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1c1fc044bd7feb79)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1c1fc044bd7feb79)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1c1fc044bd7feb79)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1c1fc044bd7feb79)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1c1fc044bd7feb79)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1c1fc044bd7feb79)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1c1fc044bd7feb79)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1c1fc044bd7feb79)]
    fn rust_1c1fc044bd7feb79(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1c1fc044bd7feb79"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1c1fc044bd7feb79(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1C1FC044BD7FEB79,
        GROUP_NAME,
        "count_rust_pipe_vboxtrayipc_vboxminirdd_1c1fc044bd7feb79"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1c1fc044bd7feb79)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1c1fc044bd7feb79)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1c1fc044bd7feb79)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1c1fc044bd7feb79)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1c1fc044bd7feb79)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1c1fc044bd7feb79)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1c1fc044bd7feb79)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1c1fc044bd7feb79)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1c1fc044bd7feb79)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1c1fc044bd7feb79)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1c1fc044bd7feb79)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1c1fc044bd7feb79)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1c1fc044bd7feb79)]
    fn reference_1c1fc044bd7feb79(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1c1fc044bd7feb79"
        );
        std::hint::black_box(result)
    }
    fn setup_native_8830e78a99f6c907(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_8830E78A99F6C907,
        GROUP_NAME,
        "count_pcre_com_esri_earth_phone_8830e78a99f6c907"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_8830e78a99f6c907)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_8830e78a99f6c907)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_8830e78a99f6c907)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_8830e78a99f6c907)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_8830e78a99f6c907)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_8830e78a99f6c907)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_8830e78a99f6c907)]
    #[bench::zero_run(args = (7usize), setup = setup_native_8830e78a99f6c907)]
    #[bench::space_run(args = (8usize), setup = setup_native_8830e78a99f6c907)]
    #[bench::newline_run(args = (9usize), setup = setup_native_8830e78a99f6c907)]
    #[bench::alternating(args = (10usize), setup = setup_native_8830e78a99f6c907)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_8830e78a99f6c907)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_8830e78a99f6c907)]
    fn native_8830e78a99f6c907(input: support::Input) -> usize {
        let result = native_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_8830e78a99f6c907"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8830e78a99f6c907(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8830E78A99F6C907,
        GROUP_NAME,
        "count_rust_com_esri_earth_phone_8830e78a99f6c907"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8830e78a99f6c907)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8830e78a99f6c907)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8830e78a99f6c907)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8830e78a99f6c907)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8830e78a99f6c907)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8830e78a99f6c907)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8830e78a99f6c907)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8830e78a99f6c907)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8830e78a99f6c907)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8830e78a99f6c907)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8830e78a99f6c907)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8830e78a99f6c907)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8830e78a99f6c907)]
    fn rust_8830e78a99f6c907(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8830e78a99f6c907"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8830e78a99f6c907(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8830E78A99F6C907,
        GROUP_NAME,
        "count_rust_com_esri_earth_phone_8830e78a99f6c907"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8830e78a99f6c907)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8830e78a99f6c907)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8830e78a99f6c907)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8830e78a99f6c907)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8830e78a99f6c907)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8830e78a99f6c907)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8830e78a99f6c907)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8830e78a99f6c907)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8830e78a99f6c907)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8830e78a99f6c907)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8830e78a99f6c907)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8830e78a99f6c907)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8830e78a99f6c907)]
    fn reference_8830e78a99f6c907(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8830e78a99f6c907"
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
                criterion::BenchmarkId::new(NATIVE_475176892653FDC0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_475176892653fdc0(regime);
                    bencher.iter(|| native_475176892653fdc0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_475176892653FDC0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_475176892653fdc0(regime);
                    bencher.iter(|| rust_475176892653fdc0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_475176892653FDC0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_475176892653fdc0(regime);
                    bencher.iter(|| reference_475176892653fdc0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_CD309970C1628E9E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_cd309970c1628e9e(regime);
                    bencher.iter(|| native_cd309970c1628e9e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CD309970C1628E9E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_cd309970c1628e9e(regime);
                    bencher.iter(|| rust_cd309970c1628e9e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CD309970C1628E9E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_cd309970c1628e9e(regime);
                    bencher.iter(|| reference_cd309970c1628e9e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_CA07E76290767A16.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ca07e76290767a16(regime);
                    bencher.iter(|| native_ca07e76290767a16(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CA07E76290767A16.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ca07e76290767a16(regime);
                    bencher.iter(|| rust_ca07e76290767a16(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CA07E76290767A16.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ca07e76290767a16(regime);
                    bencher.iter(|| reference_ca07e76290767a16(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_EFFE46F70861CD36.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_effe46f70861cd36(regime);
                    bencher.iter(|| native_effe46f70861cd36(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_EFFE46F70861CD36.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_effe46f70861cd36(regime);
                    bencher.iter(|| rust_effe46f70861cd36(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_EFFE46F70861CD36.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_effe46f70861cd36(regime);
                    bencher.iter(|| reference_effe46f70861cd36(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_080D7472550AD9A0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_080d7472550ad9a0(regime);
                    bencher.iter(|| native_080d7472550ad9a0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_080D7472550AD9A0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_080d7472550ad9a0(regime);
                    bencher.iter(|| rust_080d7472550ad9a0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_080D7472550AD9A0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_080d7472550ad9a0(regime);
                    bencher.iter(|| reference_080d7472550ad9a0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_5A655513F4E05870.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_5a655513f4e05870(regime);
                    bencher.iter(|| native_5a655513f4e05870(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5A655513F4E05870.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5a655513f4e05870(regime);
                    bencher.iter(|| rust_5a655513f4e05870(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5A655513F4E05870.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5a655513f4e05870(regime);
                    bencher.iter(|| reference_5a655513f4e05870(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_91CD2C535650E7D9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_91cd2c535650e7d9(regime);
                    bencher.iter(|| native_91cd2c535650e7d9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_91CD2C535650E7D9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_91cd2c535650e7d9(regime);
                    bencher.iter(|| rust_91cd2c535650e7d9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_91CD2C535650E7D9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_91cd2c535650e7d9(regime);
                    bencher.iter(|| reference_91cd2c535650e7d9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F89A91E4F56DE692.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f89a91e4f56de692(regime);
                    bencher.iter(|| native_f89a91e4f56de692(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F89A91E4F56DE692.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f89a91e4f56de692(regime);
                    bencher.iter(|| rust_f89a91e4f56de692(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F89A91E4F56DE692.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f89a91e4f56de692(regime);
                    bencher.iter(|| reference_f89a91e4f56de692(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_23670F3152E9A3B3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_23670f3152e9a3b3(regime);
                    bencher.iter(|| native_23670f3152e9a3b3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_23670F3152E9A3B3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_23670f3152e9a3b3(regime);
                    bencher.iter(|| rust_23670f3152e9a3b3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_23670F3152E9A3B3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_23670f3152e9a3b3(regime);
                    bencher.iter(|| reference_23670f3152e9a3b3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A1CCEB4EC3B04C39.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a1cceb4ec3b04c39(regime);
                    bencher.iter(|| native_a1cceb4ec3b04c39(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A1CCEB4EC3B04C39.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a1cceb4ec3b04c39(regime);
                    bencher.iter(|| rust_a1cceb4ec3b04c39(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A1CCEB4EC3B04C39.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a1cceb4ec3b04c39(regime);
                    bencher.iter(|| reference_a1cceb4ec3b04c39(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_1F4E79492B19F64E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_1f4e79492b19f64e(regime);
                    bencher.iter(|| native_1f4e79492b19f64e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1F4E79492B19F64E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1f4e79492b19f64e(regime);
                    bencher.iter(|| rust_1f4e79492b19f64e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1F4E79492B19F64E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1f4e79492b19f64e(regime);
                    bencher.iter(|| reference_1f4e79492b19f64e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_76251E4AD79E69DF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_76251e4ad79e69df(regime);
                    bencher.iter(|| native_76251e4ad79e69df(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_76251E4AD79E69DF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_76251e4ad79e69df(regime);
                    bencher.iter(|| rust_76251e4ad79e69df(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_76251E4AD79E69DF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_76251e4ad79e69df(regime);
                    bencher.iter(|| reference_76251e4ad79e69df(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_FC3A92F03AA942DB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_fc3a92f03aa942db(regime);
                    bencher.iter(|| native_fc3a92f03aa942db(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FC3A92F03AA942DB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_fc3a92f03aa942db(regime);
                    bencher.iter(|| rust_fc3a92f03aa942db(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FC3A92F03AA942DB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_fc3a92f03aa942db(regime);
                    bencher.iter(|| reference_fc3a92f03aa942db(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_18D959A0BB60712E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_18d959a0bb60712e(regime);
                    bencher.iter(|| native_18d959a0bb60712e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_18D959A0BB60712E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_18d959a0bb60712e(regime);
                    bencher.iter(|| rust_18d959a0bb60712e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_18D959A0BB60712E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_18d959a0bb60712e(regime);
                    bencher.iter(|| reference_18d959a0bb60712e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_3895E26CA6783EEE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_3895e26ca6783eee(regime);
                    bencher.iter(|| native_3895e26ca6783eee(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3895E26CA6783EEE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3895e26ca6783eee(regime);
                    bencher.iter(|| rust_3895e26ca6783eee(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3895E26CA6783EEE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3895e26ca6783eee(regime);
                    bencher.iter(|| reference_3895e26ca6783eee(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_2C967FC57CBCFE81.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_2c967fc57cbcfe81(regime);
                    bencher.iter(|| native_2c967fc57cbcfe81(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2C967FC57CBCFE81.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2c967fc57cbcfe81(regime);
                    bencher.iter(|| rust_2c967fc57cbcfe81(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2C967FC57CBCFE81.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2c967fc57cbcfe81(regime);
                    bencher.iter(|| reference_2c967fc57cbcfe81(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_532E3E44A9BD1009.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_532e3e44a9bd1009(regime);
                    bencher.iter(|| native_532e3e44a9bd1009(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_532E3E44A9BD1009.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_532e3e44a9bd1009(regime);
                    bencher.iter(|| rust_532e3e44a9bd1009(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_532E3E44A9BD1009.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_532e3e44a9bd1009(regime);
                    bencher.iter(|| reference_532e3e44a9bd1009(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_98A8825847C42596.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_98a8825847c42596(regime);
                    bencher.iter(|| native_98a8825847c42596(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_98A8825847C42596.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_98a8825847c42596(regime);
                    bencher.iter(|| rust_98a8825847c42596(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_98A8825847C42596.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_98a8825847c42596(regime);
                    bencher.iter(|| reference_98a8825847c42596(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_04691E3CF88590AB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_04691e3cf88590ab(regime);
                    bencher.iter(|| native_04691e3cf88590ab(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_04691E3CF88590AB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_04691e3cf88590ab(regime);
                    bencher.iter(|| rust_04691e3cf88590ab(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_04691E3CF88590AB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_04691e3cf88590ab(regime);
                    bencher.iter(|| reference_04691e3cf88590ab(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_890A4514FA7E11E1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_890a4514fa7e11e1(regime);
                    bencher.iter(|| native_890a4514fa7e11e1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_890A4514FA7E11E1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_890a4514fa7e11e1(regime);
                    bencher.iter(|| rust_890a4514fa7e11e1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_890A4514FA7E11E1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_890a4514fa7e11e1(regime);
                    bencher.iter(|| reference_890a4514fa7e11e1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B042074187E4B803.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b042074187e4b803(regime);
                    bencher.iter(|| native_b042074187e4b803(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B042074187E4B803.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b042074187e4b803(regime);
                    bencher.iter(|| rust_b042074187e4b803(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B042074187E4B803.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b042074187e4b803(regime);
                    bencher.iter(|| reference_b042074187e4b803(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D9607CB6B249D761.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d9607cb6b249d761(regime);
                    bencher.iter(|| native_d9607cb6b249d761(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D9607CB6B249D761.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d9607cb6b249d761(regime);
                    bencher.iter(|| rust_d9607cb6b249d761(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D9607CB6B249D761.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d9607cb6b249d761(regime);
                    bencher.iter(|| reference_d9607cb6b249d761(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_3D5CD1F8765F55B9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_3d5cd1f8765f55b9(regime);
                    bencher.iter(|| native_3d5cd1f8765f55b9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3D5CD1F8765F55B9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3d5cd1f8765f55b9(regime);
                    bencher.iter(|| rust_3d5cd1f8765f55b9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3D5CD1F8765F55B9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3d5cd1f8765f55b9(regime);
                    bencher.iter(|| reference_3d5cd1f8765f55b9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D74F23549E9BAEFC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d74f23549e9baefc(regime);
                    bencher.iter(|| native_d74f23549e9baefc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D74F23549E9BAEFC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d74f23549e9baefc(regime);
                    bencher.iter(|| rust_d74f23549e9baefc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D74F23549E9BAEFC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d74f23549e9baefc(regime);
                    bencher.iter(|| reference_d74f23549e9baefc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_DCED3DE174F8219A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_dced3de174f8219a(regime);
                    bencher.iter(|| native_dced3de174f8219a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DCED3DE174F8219A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_dced3de174f8219a(regime);
                    bencher.iter(|| rust_dced3de174f8219a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DCED3DE174F8219A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_dced3de174f8219a(regime);
                    bencher.iter(|| reference_dced3de174f8219a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_223FDD66E02BC00E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_223fdd66e02bc00e(regime);
                    bencher.iter(|| native_223fdd66e02bc00e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_223FDD66E02BC00E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_223fdd66e02bc00e(regime);
                    bencher.iter(|| rust_223fdd66e02bc00e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_223FDD66E02BC00E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_223fdd66e02bc00e(regime);
                    bencher.iter(|| reference_223fdd66e02bc00e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B7D96D521376C24E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b7d96d521376c24e(regime);
                    bencher.iter(|| native_b7d96d521376c24e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B7D96D521376C24E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b7d96d521376c24e(regime);
                    bencher.iter(|| rust_b7d96d521376c24e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B7D96D521376C24E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b7d96d521376c24e(regime);
                    bencher.iter(|| reference_b7d96d521376c24e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_11C38CFE29A41E0A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_11c38cfe29a41e0a(regime);
                    bencher.iter(|| rust_11c38cfe29a41e0a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_11C38CFE29A41E0A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_11c38cfe29a41e0a(regime);
                    bencher.iter(|| reference_11c38cfe29a41e0a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_0F9EF617A498033A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_0f9ef617a498033a(regime);
                    bencher.iter(|| native_0f9ef617a498033a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0F9EF617A498033A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0f9ef617a498033a(regime);
                    bencher.iter(|| rust_0f9ef617a498033a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0F9EF617A498033A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0f9ef617a498033a(regime);
                    bencher.iter(|| reference_0f9ef617a498033a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C4B81C446B72842E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c4b81c446b72842e(regime);
                    bencher.iter(|| native_c4b81c446b72842e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C4B81C446B72842E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c4b81c446b72842e(regime);
                    bencher.iter(|| rust_c4b81c446b72842e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C4B81C446B72842E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c4b81c446b72842e(regime);
                    bencher.iter(|| reference_c4b81c446b72842e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_1C1FC044BD7FEB79.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_1c1fc044bd7feb79(regime);
                    bencher.iter(|| native_1c1fc044bd7feb79(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1C1FC044BD7FEB79.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1c1fc044bd7feb79(regime);
                    bencher.iter(|| rust_1c1fc044bd7feb79(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1C1FC044BD7FEB79.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1c1fc044bd7feb79(regime);
                    bencher.iter(|| reference_1c1fc044bd7feb79(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_8830E78A99F6C907.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_8830e78a99f6c907(regime);
                    bencher.iter(|| native_8830e78a99f6c907(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8830E78A99F6C907.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8830e78a99f6c907(regime);
                    bencher.iter(|| rust_8830e78a99f6c907(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8830E78A99F6C907.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8830e78a99f6c907(regime);
                    bencher.iter(|| reference_8830e78a99f6c907(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_475176892653FDC0 , RUST_475176892653FDC0 , REFERENCE_475176892653FDC0 , NATIVE_CD309970C1628E9E , RUST_CD309970C1628E9E , REFERENCE_CD309970C1628E9E , NATIVE_CA07E76290767A16 , RUST_CA07E76290767A16 , REFERENCE_CA07E76290767A16 , NATIVE_EFFE46F70861CD36 , RUST_EFFE46F70861CD36 , REFERENCE_EFFE46F70861CD36 , NATIVE_080D7472550AD9A0 , RUST_080D7472550AD9A0 , REFERENCE_080D7472550AD9A0 , NATIVE_5A655513F4E05870 , RUST_5A655513F4E05870 , REFERENCE_5A655513F4E05870 , NATIVE_91CD2C535650E7D9 , RUST_91CD2C535650E7D9 , REFERENCE_91CD2C535650E7D9 , NATIVE_F89A91E4F56DE692 , RUST_F89A91E4F56DE692 , REFERENCE_F89A91E4F56DE692 , NATIVE_23670F3152E9A3B3 , RUST_23670F3152E9A3B3 , REFERENCE_23670F3152E9A3B3 , NATIVE_A1CCEB4EC3B04C39 , RUST_A1CCEB4EC3B04C39 , REFERENCE_A1CCEB4EC3B04C39 , NATIVE_1F4E79492B19F64E , RUST_1F4E79492B19F64E , REFERENCE_1F4E79492B19F64E , NATIVE_76251E4AD79E69DF , RUST_76251E4AD79E69DF , REFERENCE_76251E4AD79E69DF , NATIVE_FC3A92F03AA942DB , RUST_FC3A92F03AA942DB , REFERENCE_FC3A92F03AA942DB , NATIVE_18D959A0BB60712E , RUST_18D959A0BB60712E , REFERENCE_18D959A0BB60712E , NATIVE_3895E26CA6783EEE , RUST_3895E26CA6783EEE , REFERENCE_3895E26CA6783EEE , NATIVE_2C967FC57CBCFE81 , RUST_2C967FC57CBCFE81 , REFERENCE_2C967FC57CBCFE81 , NATIVE_532E3E44A9BD1009 , RUST_532E3E44A9BD1009 , REFERENCE_532E3E44A9BD1009 , NATIVE_98A8825847C42596 , RUST_98A8825847C42596 , REFERENCE_98A8825847C42596 , NATIVE_04691E3CF88590AB , RUST_04691E3CF88590AB , REFERENCE_04691E3CF88590AB , NATIVE_890A4514FA7E11E1 , RUST_890A4514FA7E11E1 , REFERENCE_890A4514FA7E11E1 , NATIVE_B042074187E4B803 , RUST_B042074187E4B803 , REFERENCE_B042074187E4B803 , NATIVE_D9607CB6B249D761 , RUST_D9607CB6B249D761 , REFERENCE_D9607CB6B249D761 , NATIVE_3D5CD1F8765F55B9 , RUST_3D5CD1F8765F55B9 , REFERENCE_3D5CD1F8765F55B9 , NATIVE_D74F23549E9BAEFC , RUST_D74F23549E9BAEFC , REFERENCE_D74F23549E9BAEFC , NATIVE_DCED3DE174F8219A , RUST_DCED3DE174F8219A , REFERENCE_DCED3DE174F8219A , NATIVE_223FDD66E02BC00E , RUST_223FDD66E02BC00E , REFERENCE_223FDD66E02BC00E , NATIVE_B7D96D521376C24E , RUST_B7D96D521376C24E , REFERENCE_B7D96D521376C24E , RUST_11C38CFE29A41E0A , REFERENCE_11C38CFE29A41E0A , NATIVE_0F9EF617A498033A , RUST_0F9EF617A498033A , REFERENCE_0F9EF617A498033A , NATIVE_C4B81C446B72842E , RUST_C4B81C446B72842E , REFERENCE_C4B81C446B72842E , NATIVE_1C1FC044BD7FEB79 , RUST_1C1FC044BD7FEB79 , REFERENCE_1C1FC044BD7FEB79 , NATIVE_8830E78A99F6C907 , RUST_8830E78A99F6C907 , REFERENCE_8830E78A99F6C907] , } , } ,);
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
