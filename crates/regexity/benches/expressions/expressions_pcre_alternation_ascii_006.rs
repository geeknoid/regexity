//! Count workloads for related pcre expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_pcre_alternation_ascii_006";
regexity::regex!(
    Native0,
    "; {0,2}(INM8002KP|ADM8000KP_[AB])(?: Build|\\) AppleWebKit)",
    dialect = Pcre
);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(
    Rust0,
    "; {0,2}(INM8002KP|ADM8000KP_[AB])(?: Build|\\) AppleWebKit)",
    dialect = Rust
);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(
    Native1,
    "; {0,2}(3GC101|3GW10[01]|A390) Build/",
    dialect = Pcre
);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(
    Rust1,
    "; {0,2}(3GC101|3GW10[01]|A390) Build/",
    dialect = Rust
);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(
    Native2,
    "; {0,2}(A651|A701B?|A702|A703|A705|A706|A707|A711|A712|A713|A717|A722|A785|A801|A802|A803|A901|A902|A1002|A1003|A1006|A1007|A9701|A9703|Q710|Q80)(?: Build|\\) AppleWebKit)",
    dialect = Pcre
);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(
    Rust2,
    "; {0,2}(A651|A701B?|A702|A703|A705|A706|A707|A711|A712|A713|A717|A722|A785|A801|A802|A803|A901|A902|A1002|A1003|A1006|A1007|A9701|A9703|Q710|Q80)(?: Build|\\) AppleWebKit)",
    dialect = Rust
);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(
    Native3,
    "; {0,2}(Google |)(Nexus [Ss](?: 4G|)) Build/",
    dialect = Pcre
);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(
    Rust3,
    "; {0,2}(Google |)(Nexus [Ss](?: 4G|)) Build/",
    dialect = Rust
);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(
    Native4,
    "; {0,2}(NOOK |)(BNRV200|BNRV200A|BNTV250|BNTV250A|BNTV400|BNTV600|LogicPD Zoom2)(?: Build|\\) AppleWebKit)",
    dialect = Pcre
);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(
    Rust4,
    "; {0,2}(NOOK |)(BNRV200|BNRV200A|BNTV250|BNTV250A|BNTV400|BNTV600|LogicPD Zoom2)(?: Build|\\) AppleWebKit)",
    dialect = Rust
);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(
    Native5,
    "; {0,2}(Orange |Optimus )(Monte Carlo|San Francisco)(?: Build|\\) AppleWebKit)",
    dialect = Pcre
);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(
    Rust5,
    "; {0,2}(Orange |Optimus )(Monte Carlo|San Francisco)(?: Build|\\) AppleWebKit)",
    dialect = Rust
);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(Native6, "; {0,2}(001HT|X06HT) Build", dialect = Pcre);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Rust6, "; {0,2}(001HT|X06HT) Build", dialect = Rust);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(Native7, "; {0,2}(S7|M860) Build", dialect = Pcre);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Rust7, "; {0,2}(S7|M860) Build", dialect = Rust);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(Native8, "; {0,2}(iphone|iPhone5) Build/", dialect = Pcre);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Rust8, "; {0,2}(iphone|iPhone5) Build/", dialect = Rust);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(
    Native9,
    "; {0,2}(Vodafone Smart II|Optimus_Madrid)(?: Build|\\) AppleWebKit)",
    dialect = Pcre
);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(
    Rust9,
    "; {0,2}(Vodafone Smart II|Optimus_Madrid)(?: Build|\\) AppleWebKit)",
    dialect = Rust
);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(
    Native10,
    "; {0,2}(dL1|DL1)(?: Build|\\) AppleWebKit)",
    dialect = Pcre
);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(
    Rust10,
    "; {0,2}(dL1|DL1)(?: Build|\\) AppleWebKit)",
    dialect = Rust
);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(
    Native11,
    "; {0,2}(DE88Plus|MD70)(?: Build|\\) AppleWebKit)",
    dialect = Pcre
);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(
    Rust11,
    "; {0,2}(DE88Plus|MD70)(?: Build|\\) AppleWebKit)",
    dialect = Rust
);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(
    Native12,
    "; {0,2}(FZ-A1B|JT-B1)(?: Build|\\) AppleWebKit)",
    dialect = Pcre
);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(
    Rust12,
    "; {0,2}(FZ-A1B|JT-B1)(?: Build|\\) AppleWebKit)",
    dialect = Rust
);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(
    Native13,
    "; {0,2}(Oyster500|Opal 800)(?: Build|\\) AppleWebKit)",
    dialect = Pcre
);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(
    Rust13,
    "; {0,2}(Oyster500|Opal 800)(?: Build|\\) AppleWebKit)",
    dialect = Rust
);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(
    Native14,
    "; {0,2}(X700|Hold X|MB-6900)(?: Build|\\) AppleWebKit)",
    dialect = Pcre
);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(
    Rust14,
    "; {0,2}(X700|Hold X|MB-6900)(?: Build|\\) AppleWebKit)",
    dialect = Rust
);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(
    Native15,
    "; {0,2}(M532|Q572|FJL21)(?: Build|\\) AppleWebKit)",
    dialect = Pcre
);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(
    Rust15,
    "; {0,2}(M532|Q572|FJL21)(?: Build|\\) AppleWebKit)",
    dialect = Rust
);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(
    Native16,
    "; {0,2}(C771|CAL21|IS11CA)(?: Build|\\) AppleWebKit)",
    dialect = Pcre
);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(
    Rust16,
    "; {0,2}(C771|CAL21|IS11CA)(?: Build|\\) AppleWebKit)",
    dialect = Rust
);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(
    Native17,
    "; {0,2}(G7|M1013|M1015G|M11[CG]?|M-?12[B]?|M15|M19[G]?|M30[ACQ]?|M31[GQ]|M32|M33[GQ]|M36|M37|M38|M701T|M710|M712B|M713|M715G|M716G|M71(?:G|GS|T|)|M72[T]?|M73[T]?|M75[GT]?|M77G|M79T|M7L|M7LN|M81|M810|M81T|M82|M92|M92KS|M92S|M717G|M721|M722G|M723|M725G|M739|M785|M791|M92SK|M93D)(?: Build|\\) AppleWebKit)",
    dialect = Pcre
);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(
    Rust17,
    "; {0,2}(G7|M1013|M1015G|M11[CG]?|M-?12[B]?|M15|M19[G]?|M30[ACQ]?|M31[GQ]|M32|M33[GQ]|M36|M37|M38|M701T|M710|M712B|M713|M715G|M716G|M71(?:G|GS|T|)|M72[T]?|M73[T]?|M75[GT]?|M77G|M79T|M7L|M7LN|M81|M810|M81T|M82|M92|M92KS|M92S|M717G|M721|M722G|M723|M725G|M739|M785|M791|M92SK|M93D)(?: Build|\\) AppleWebKit)",
    dialect = Rust
);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(
    Native18,
    "; {0,2}(A28|A32|A43|A70(?:BHT|CHT|HB|S|X)|A101(?:B|C|IT)|A7EB|A7EB-WK|101G9|80G9)(?: Build|\\) AppleWebKit)",
    dialect = Pcre
);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(
    Rust18,
    "; {0,2}(A28|A32|A43|A70(?:BHT|CHT|HB|S|X)|A101(?:B|C|IT)|A7EB|A7EB-WK|101G9|80G9)(?: Build|\\) AppleWebKit)",
    dialect = Rust
);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(
    Native19,
    "; {0,2}(A2|A5|A8|A900)_?(Classic|)(?: Build|\\) AppleWebKit)",
    dialect = Pcre
);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(
    Rust19,
    "; {0,2}(A2|A5|A8|A900)_?(Classic|)(?: Build|\\) AppleWebKit)",
    dialect = Rust
);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(
    Native20,
    "; {0,2}(003P|101P|101P11C|102P) Build",
    dialect = Pcre
);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(
    Rust20,
    "; {0,2}(003P|101P|101P11C|102P) Build",
    dialect = Rust
);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(
    Native21,
    "; {0,2}(A1_07|A2107A-H|S2005A-H|S1-37AH0) Build",
    dialect = Pcre
);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(
    Rust21,
    "; {0,2}(A1_07|A2107A-H|S2005A-H|S1-37AH0) Build",
    dialect = Rust
);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(
    Native22,
    "; {0,2}(M701|M7|M8|M9)(?: Build|\\) AppleWebKit)",
    dialect = Pcre
);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(
    Rust22,
    "; {0,2}(M701|M7|M8|M9)(?: Build|\\) AppleWebKit)",
    dialect = Rust
);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(
    Native23,
    "; {0,2}(Vox|VOX|Arc|K080)(?: Build|\\) AppleWebKit)",
    dialect = Pcre
);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(
    Rust23,
    "; {0,2}(Vox|VOX|Arc|K080)(?: Build|\\) AppleWebKit)",
    dialect = Rust
);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(
    Native24,
    "; {0,2}(TB07STA|TB10STA|TB07FTA|TB10FTA)(?: Build|\\) AppleWebKit)",
    dialect = Pcre
);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(
    Rust24,
    "; {0,2}(TB07STA|TB10STA|TB07FTA|TB10FTA)(?: Build|\\) AppleWebKit)",
    dialect = Rust
);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(
    Native25,
    "; {0,2}(HY5001|HY6501|X12|X21|I5)(?: Build|\\) AppleWebKit)",
    dialect = Pcre
);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(
    Rust25,
    "; {0,2}(HY5001|HY6501|X12|X21|I5)(?: Build|\\) AppleWebKit)",
    dialect = Rust
);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(
    Native26,
    "; {0,2}(M030|M031|M035|M040|M065|m9)(?: Build|\\) AppleWebKit)",
    dialect = Pcre
);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(
    Rust26,
    "; {0,2}(M030|M031|M035|M040|M065|m9)(?: Build|\\) AppleWebKit)",
    dialect = Rust
);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(
    Native27,
    "; {0,2}(T100|T200|T5|W100|W200|W8s)(?: Build|\\) AppleWebKit)",
    dialect = Pcre
);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(
    Rust27,
    "; {0,2}(T100|T200|T5|W100|W200|W8s)(?: Build|\\) AppleWebKit)",
    dialect = Rust
);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(
    Native28,
    "; {0,2}(D633|D822|D833|T539|T939|V726|W335|W336|W337|W3568|W536|W5510|W626|W632|W6350|W6360|W6500|W732|W736|W737|W7376|W820|W832|W8355|W8500|W8510|W930)(?: Build|\\) AppleWebKit)",
    dialect = Pcre
);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(
    Rust28,
    "; {0,2}(D633|D822|D833|T539|T939|V726|W335|W336|W337|W3568|W536|W5510|W626|W632|W6350|W6360|W6500|W732|W736|W737|W7376|W820|W832|W8355|W8500|W8510|W930)(?: Build|\\) AppleWebKit)",
    dialect = Rust
);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(
    Native29,
    "; {0,2}(M1052|M806|M9000|M9100|M9701|MID100|MID120|MID125|MID130|MID135|MID140|MID701|MID710|MID713|MID727|MID728|MID731|MID732|MID733|MID735|MID736|MID737|MID760|MID800|MID810|MID820|MID830|MID833|MID835|MID860|MID900|MID930|MID933|MID960|MID980)(?: Build|\\) AppleWebKit)",
    dialect = Pcre
);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(
    Rust29,
    "; {0,2}(M1052|M806|M9000|M9100|M9701|MID100|MID120|MID125|MID130|MID135|MID140|MID701|MID710|MID713|MID727|MID728|MID731|MID732|MID733|MID735|MID736|MID737|MID760|MID800|MID810|MID820|MID830|MID833|MID835|MID860|MID900|MID930|MID933|MID960|MID980)(?: Build|\\) AppleWebKit)",
    dialect = Rust
);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(
    Native30,
    "; {0,2}(HD1903|GM1917|IN2025|LE2115|LE2127|HD1907|BE2012|BE2025|BE2026|BE2028|BE2029|DE2117|DE2118|EB2101|GM1900|GM1910|GM1915|HD1905|HD1925|IN2015|IN2017|IN2019|KB2005|KB2007|LE2117|LE2125|BE2015|GM1903|HD1900|HD1901|HD1910|HD1913|IN2010|IN2013|IN2020|LE2111|LE2120|LE2121|LE2123|BE2011|IN2023|KB2003|LE2113|NE2215|DN2101)(?: Build|\\) AppleWebKit)",
    dialect = Pcre
);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(
    Rust30,
    "; {0,2}(HD1903|GM1917|IN2025|LE2115|LE2127|HD1907|BE2012|BE2025|BE2026|BE2028|BE2029|DE2117|DE2118|EB2101|GM1900|GM1910|GM1915|HD1905|HD1925|IN2015|IN2017|IN2019|KB2005|KB2007|LE2117|LE2125|BE2015|GM1903|HD1900|HD1901|HD1910|HD1913|IN2010|IN2013|IN2020|LE2111|LE2120|LE2121|LE2123|BE2011|IN2023|KB2003|LE2113|NE2215|DN2101)(?: Build|\\) AppleWebKit)",
    dialect = Rust
);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(
    Native31,
    "; {0,2}(?:CFW-|Kyros )?(MID[0-9]{4}(?:[ABC]|SR|TV)?)(\\(3G\\)-4G| GB 8K| 3G| 8K| GB)? {0,2}(?:Build|[;\\)])",
    dialect = Pcre
);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(
    Rust31,
    "; {0,2}(?:CFW-|Kyros )?(MID[0-9]{4}(?:[ABC]|SR|TV)?)(\\(3G\\)-4G| GB 8K| 3G| 8K| GB)? {0,2}(?:Build|[;\\)])",
    dialect = Rust
);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 3952usize,
        id: "09570bee77ac1076",
        pattern: "; {0,2}(INM8002KP|ADM8000KP_[AB])(?: Build|\\) AppleWebKit)",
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
        index: 3810usize,
        id: "5f79c69ecee59665",
        pattern: "; {0,2}(3GC101|3GW10[01]|A390) Build/",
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
        index: 3876usize,
        id: "a67210139b20e6cc",
        pattern: "; {0,2}(A651|A701B?|A702|A703|A705|A706|A707|A711|A712|A713|A717|A722|A785|A801|A802|A803|A901|A902|A1002|A1003|A1006|A1007|A9701|A9703|Q710|Q80)(?: Build|\\) AppleWebKit)",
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
        index: 3939usize,
        id: "ce3832d0f7bf76c6",
        pattern: "; {0,2}(Google |)(Nexus [Ss](?: 4G|)) Build/",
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
        index: 4017usize,
        id: "ee43464184f0aa8f",
        pattern: "; {0,2}(NOOK |)(BNRV200|BNRV200A|BNTV250|BNTV250A|BNTV400|BNTV600|LogicPD Zoom2)(?: Build|\\) AppleWebKit)",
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
        index: 4027usize,
        id: "4130693f60694c8a",
        pattern: "; {0,2}(Orange |Optimus )(Monte Carlo|San Francisco)(?: Build|\\) AppleWebKit)",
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
        index: 3805usize,
        id: "866b4117b45943a6",
        pattern: "; {0,2}(001HT|X06HT) Build",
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
        index: 4045usize,
        id: "bea8e89ac00b1fbe",
        pattern: "; {0,2}(S7|M860) Build",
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
        index: 4141usize,
        id: "ffc633f6023b23e7",
        pattern: "; {0,2}(iphone|iPhone5) Build/",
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
        index: 4103usize,
        id: "0fa134a43deba7d6",
        pattern: "; {0,2}(Vodafone Smart II|Optimus_Madrid)(?: Build|\\) AppleWebKit)",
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
        index: 4135usize,
        id: "5a424de0686b1542",
        pattern: "; {0,2}(dL1|DL1)(?: Build|\\) AppleWebKit)",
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
        index: 3912usize,
        id: "8b939d6deeb61e6d",
        pattern: "; {0,2}(DE88Plus|MD70)(?: Build|\\) AppleWebKit)",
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
        index: 3922usize,
        id: "a8446fdc7c3ef7af",
        pattern: "; {0,2}(FZ-A1B|JT-B1)(?: Build|\\) AppleWebKit)",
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
        index: 4028usize,
        id: "f0a67adbc020495d",
        pattern: "; {0,2}(Oyster500|Opal 800)(?: Build|\\) AppleWebKit)",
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
        index: 4107usize,
        id: "39c4949ced9c3dff",
        pattern: "; {0,2}(X700|Hold X|MB-6900)(?: Build|\\) AppleWebKit)",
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
        index: 3991usize,
        id: "92942639207a1bb9",
        pattern: "; {0,2}(M532|Q572|FJL21)(?: Build|\\) AppleWebKit)",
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
        index: 3903usize,
        id: "b9ed7c7b29d75555",
        pattern: "; {0,2}(C771|CAL21|IS11CA)(?: Build|\\) AppleWebKit)",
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
        index: 3928usize,
        id: "ea9d9e3bd9e4a2c2",
        pattern: "; {0,2}(G7|M1013|M1015G|M11[CG]?|M-?12[B]?|M15|M19[G]?|M30[ACQ]?|M31[GQ]|M32|M33[GQ]|M36|M37|M38|M701T|M710|M712B|M713|M715G|M716G|M71(?:G|GS|T|)|M72[T]?|M73[T]?|M75[GT]?|M77G|M79T|M7L|M7LN|M81|M810|M81T|M82|M92|M92KS|M92S|M717G|M721|M722G|M723|M725G|M739|M785|M791|M92SK|M93D)(?: Build|\\) AppleWebKit)",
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
        index: 3871usize,
        id: "c847b9f242b5214b",
        pattern: "; {0,2}(A28|A32|A43|A70(?:BHT|CHT|HB|S|X)|A101(?:B|C|IT)|A7EB|A7EB-WK|101G9|80G9)(?: Build|\\) AppleWebKit)",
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
        index: 3872usize,
        id: "9336bcb602ff8eb3",
        pattern: "; {0,2}(A2|A5|A8|A900)_?(Classic|)(?: Build|\\) AppleWebKit)",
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
        index: 3806usize,
        id: "01e93b93555b7bba",
        pattern: "; {0,2}(003P|101P|101P11C|102P) Build",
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
        index: 3870usize,
        id: "7ce8bf29349ded84",
        pattern: "; {0,2}(A1_07|A2107A-H|S2005A-H|S1-37AH0) Build",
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
        index: 3992usize,
        id: "0d01b134809044d6",
        pattern: "; {0,2}(M701|M7|M8|M9)(?: Build|\\) AppleWebKit)",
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
        index: 4104usize,
        id: "4c2af459178f9a41",
        pattern: "; {0,2}(Vox|VOX|Arc|K080)(?: Build|\\) AppleWebKit)",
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
        index: 4086usize,
        id: "af7a8d7c7bcf3f36",
        pattern: "; {0,2}(TB07STA|TB10STA|TB07FTA|TB10FTA)(?: Build|\\) AppleWebKit)",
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
        index: 3944usize,
        id: "43dab7629ff8c630",
        pattern: "; {0,2}(HY5001|HY6501|X12|X21|I5)(?: Build|\\) AppleWebKit)",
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
        index: 3989usize,
        id: "dfdd88ba6c57b931",
        pattern: "; {0,2}(M030|M031|M035|M040|M065|m9)(?: Build|\\) AppleWebKit)",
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
        index: 4079usize,
        id: "e060e603252457fd",
        pattern: "; {0,2}(T100|T200|T5|W100|W200|W8s)(?: Build|\\) AppleWebKit)",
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
        index: 3911usize,
        id: "80b643661a7a9003",
        pattern: "; {0,2}(D633|D822|D833|T539|T939|V726|W335|W336|W337|W3568|W536|W5510|W626|W632|W6350|W6360|W6500|W732|W736|W737|W7376|W820|W832|W8355|W8500|W8510|W930)(?: Build|\\) AppleWebKit)",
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
        index: 3990usize,
        id: "02b3c0eb6d8bab52",
        pattern: "; {0,2}(M1052|M806|M9000|M9100|M9701|MID100|MID120|MID125|MID130|MID135|MID140|MID701|MID710|MID713|MID727|MID728|MID731|MID732|MID733|MID735|MID736|MID737|MID760|MID800|MID810|MID820|MID830|MID833|MID835|MID860|MID900|MID930|MID933|MID960|MID980)(?: Build|\\) AppleWebKit)",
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
        index: 3940usize,
        id: "ede609fb79f02fee",
        pattern: "; {0,2}(HD1903|GM1917|IN2025|LE2115|LE2127|HD1907|BE2012|BE2025|BE2026|BE2028|BE2029|DE2117|DE2118|EB2101|GM1900|GM1910|GM1915|HD1905|HD1925|IN2015|IN2017|IN2019|KB2005|KB2007|LE2117|LE2125|BE2015|GM1903|HD1900|HD1901|HD1910|HD1913|IN2010|IN2013|IN2020|LE2111|LE2120|LE2121|LE2123|BE2011|IN2023|KB2003|LE2113|NE2215|DN2101)(?: Build|\\) AppleWebKit)",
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
        index: 3826usize,
        id: "59f88b4a1dffd36e",
        pattern: "; {0,2}(?:CFW-|Kyros )?(MID[0-9]{4}(?:[ABC]|SR|TV)?)(\\(3G\\)-4G| GB 8K| 3G| 8K| GB)? {0,2}(?:Build|[;\\)])",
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
    fn setup_rust_09570bee77ac1076(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_09570BEE77AC1076,
        GROUP_NAME,
        "count_rust_0_2_inm8002kp_adm8000kp_09570bee77ac1076"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_09570bee77ac1076)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_09570bee77ac1076)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_09570bee77ac1076)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_09570bee77ac1076)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_09570bee77ac1076)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_09570bee77ac1076)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_09570bee77ac1076)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_09570bee77ac1076)]
    #[bench::space_run(args = (8usize), setup = setup_rust_09570bee77ac1076)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_09570bee77ac1076)]
    #[bench::alternating(args = (10usize), setup = setup_rust_09570bee77ac1076)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_09570bee77ac1076)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_09570bee77ac1076)]
    fn rust_09570bee77ac1076(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_09570bee77ac1076"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_09570bee77ac1076(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_09570BEE77AC1076,
        GROUP_NAME,
        "count_rust_0_2_inm8002kp_adm8000kp_09570bee77ac1076"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_09570bee77ac1076)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_09570bee77ac1076)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_09570bee77ac1076)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_09570bee77ac1076)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_09570bee77ac1076)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_09570bee77ac1076)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_09570bee77ac1076)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_09570bee77ac1076)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_09570bee77ac1076)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_09570bee77ac1076)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_09570bee77ac1076)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_09570bee77ac1076)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_09570bee77ac1076)]
    fn reference_09570bee77ac1076(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_09570bee77ac1076"
        );
        std::hint::black_box(result)
    }
    fn setup_native_5f79c69ecee59665(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_5F79C69ECEE59665,
        GROUP_NAME,
        "count_pcre_0_2_3gc101_3gw10_5f79c69ecee59665"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_5f79c69ecee59665)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_5f79c69ecee59665)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_5f79c69ecee59665)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_5f79c69ecee59665)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_5f79c69ecee59665)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_5f79c69ecee59665)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_5f79c69ecee59665)]
    #[bench::zero_run(args = (7usize), setup = setup_native_5f79c69ecee59665)]
    #[bench::space_run(args = (8usize), setup = setup_native_5f79c69ecee59665)]
    #[bench::newline_run(args = (9usize), setup = setup_native_5f79c69ecee59665)]
    #[bench::alternating(args = (10usize), setup = setup_native_5f79c69ecee59665)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_5f79c69ecee59665)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_5f79c69ecee59665)]
    fn native_5f79c69ecee59665(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_5f79c69ecee59665"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5f79c69ecee59665(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5F79C69ECEE59665,
        GROUP_NAME,
        "count_rust_0_2_3gc101_3gw10_5f79c69ecee59665"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5f79c69ecee59665)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5f79c69ecee59665)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5f79c69ecee59665)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5f79c69ecee59665)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5f79c69ecee59665)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5f79c69ecee59665)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5f79c69ecee59665)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5f79c69ecee59665)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5f79c69ecee59665)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5f79c69ecee59665)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5f79c69ecee59665)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5f79c69ecee59665)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5f79c69ecee59665)]
    fn rust_5f79c69ecee59665(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5f79c69ecee59665"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5f79c69ecee59665(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5F79C69ECEE59665,
        GROUP_NAME,
        "count_rust_0_2_3gc101_3gw10_5f79c69ecee59665"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5f79c69ecee59665)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5f79c69ecee59665)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5f79c69ecee59665)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5f79c69ecee59665)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5f79c69ecee59665)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5f79c69ecee59665)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5f79c69ecee59665)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5f79c69ecee59665)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5f79c69ecee59665)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5f79c69ecee59665)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5f79c69ecee59665)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5f79c69ecee59665)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5f79c69ecee59665)]
    fn reference_5f79c69ecee59665(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5f79c69ecee59665"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a67210139b20e6cc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A67210139B20E6CC,
        GROUP_NAME,
        "count_pcre_0_2_a651_a701b_a67210139b20e6cc"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a67210139b20e6cc)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a67210139b20e6cc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a67210139b20e6cc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a67210139b20e6cc)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a67210139b20e6cc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a67210139b20e6cc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a67210139b20e6cc)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a67210139b20e6cc)]
    #[bench::space_run(args = (8usize), setup = setup_native_a67210139b20e6cc)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a67210139b20e6cc)]
    #[bench::alternating(args = (10usize), setup = setup_native_a67210139b20e6cc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a67210139b20e6cc)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a67210139b20e6cc)]
    fn native_a67210139b20e6cc(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a67210139b20e6cc"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a67210139b20e6cc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A67210139B20E6CC,
        GROUP_NAME,
        "count_rust_0_2_a651_a701b_a67210139b20e6cc"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a67210139b20e6cc)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a67210139b20e6cc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a67210139b20e6cc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a67210139b20e6cc)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a67210139b20e6cc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a67210139b20e6cc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a67210139b20e6cc)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a67210139b20e6cc)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a67210139b20e6cc)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a67210139b20e6cc)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a67210139b20e6cc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a67210139b20e6cc)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a67210139b20e6cc)]
    fn rust_a67210139b20e6cc(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a67210139b20e6cc"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a67210139b20e6cc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A67210139B20E6CC,
        GROUP_NAME,
        "count_rust_0_2_a651_a701b_a67210139b20e6cc"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a67210139b20e6cc)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a67210139b20e6cc)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a67210139b20e6cc)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a67210139b20e6cc)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a67210139b20e6cc)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a67210139b20e6cc)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a67210139b20e6cc)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a67210139b20e6cc)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a67210139b20e6cc)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a67210139b20e6cc)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a67210139b20e6cc)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a67210139b20e6cc)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a67210139b20e6cc)]
    fn reference_a67210139b20e6cc(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a67210139b20e6cc"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ce3832d0f7bf76c6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_CE3832D0F7BF76C6,
        GROUP_NAME,
        "count_pcre_0_2_google_nexus_ce3832d0f7bf76c6"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ce3832d0f7bf76c6)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ce3832d0f7bf76c6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ce3832d0f7bf76c6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ce3832d0f7bf76c6)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ce3832d0f7bf76c6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ce3832d0f7bf76c6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ce3832d0f7bf76c6)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ce3832d0f7bf76c6)]
    #[bench::space_run(args = (8usize), setup = setup_native_ce3832d0f7bf76c6)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ce3832d0f7bf76c6)]
    #[bench::alternating(args = (10usize), setup = setup_native_ce3832d0f7bf76c6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ce3832d0f7bf76c6)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ce3832d0f7bf76c6)]
    fn native_ce3832d0f7bf76c6(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ce3832d0f7bf76c6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ce3832d0f7bf76c6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_CE3832D0F7BF76C6,
        GROUP_NAME,
        "count_rust_0_2_google_nexus_ce3832d0f7bf76c6"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ce3832d0f7bf76c6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ce3832d0f7bf76c6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ce3832d0f7bf76c6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ce3832d0f7bf76c6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ce3832d0f7bf76c6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ce3832d0f7bf76c6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ce3832d0f7bf76c6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ce3832d0f7bf76c6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ce3832d0f7bf76c6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ce3832d0f7bf76c6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ce3832d0f7bf76c6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ce3832d0f7bf76c6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ce3832d0f7bf76c6)]
    fn rust_ce3832d0f7bf76c6(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ce3832d0f7bf76c6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ce3832d0f7bf76c6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CE3832D0F7BF76C6,
        GROUP_NAME,
        "count_rust_0_2_google_nexus_ce3832d0f7bf76c6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ce3832d0f7bf76c6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ce3832d0f7bf76c6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ce3832d0f7bf76c6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ce3832d0f7bf76c6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ce3832d0f7bf76c6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ce3832d0f7bf76c6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ce3832d0f7bf76c6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ce3832d0f7bf76c6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ce3832d0f7bf76c6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ce3832d0f7bf76c6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ce3832d0f7bf76c6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ce3832d0f7bf76c6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ce3832d0f7bf76c6)]
    fn reference_ce3832d0f7bf76c6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ce3832d0f7bf76c6"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ee43464184f0aa8f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_EE43464184F0AA8F,
        GROUP_NAME,
        "count_pcre_0_2_nook_bnrv200_ee43464184f0aa8f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ee43464184f0aa8f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ee43464184f0aa8f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ee43464184f0aa8f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ee43464184f0aa8f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ee43464184f0aa8f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ee43464184f0aa8f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ee43464184f0aa8f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ee43464184f0aa8f)]
    #[bench::space_run(args = (8usize), setup = setup_native_ee43464184f0aa8f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ee43464184f0aa8f)]
    #[bench::alternating(args = (10usize), setup = setup_native_ee43464184f0aa8f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ee43464184f0aa8f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ee43464184f0aa8f)]
    fn native_ee43464184f0aa8f(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ee43464184f0aa8f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ee43464184f0aa8f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_EE43464184F0AA8F,
        GROUP_NAME,
        "count_rust_0_2_nook_bnrv200_ee43464184f0aa8f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ee43464184f0aa8f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ee43464184f0aa8f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ee43464184f0aa8f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ee43464184f0aa8f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ee43464184f0aa8f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ee43464184f0aa8f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ee43464184f0aa8f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ee43464184f0aa8f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ee43464184f0aa8f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ee43464184f0aa8f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ee43464184f0aa8f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ee43464184f0aa8f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ee43464184f0aa8f)]
    fn rust_ee43464184f0aa8f(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ee43464184f0aa8f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ee43464184f0aa8f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_EE43464184F0AA8F,
        GROUP_NAME,
        "count_rust_0_2_nook_bnrv200_ee43464184f0aa8f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ee43464184f0aa8f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ee43464184f0aa8f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ee43464184f0aa8f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ee43464184f0aa8f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ee43464184f0aa8f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ee43464184f0aa8f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ee43464184f0aa8f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ee43464184f0aa8f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ee43464184f0aa8f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ee43464184f0aa8f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ee43464184f0aa8f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ee43464184f0aa8f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ee43464184f0aa8f)]
    fn reference_ee43464184f0aa8f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ee43464184f0aa8f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_4130693f60694c8a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_4130693F60694C8A,
        GROUP_NAME,
        "count_pcre_0_2_orange_optimus_4130693f60694c8a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_4130693f60694c8a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_4130693f60694c8a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_4130693f60694c8a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_4130693f60694c8a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_4130693f60694c8a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_4130693f60694c8a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_4130693f60694c8a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_4130693f60694c8a)]
    #[bench::space_run(args = (8usize), setup = setup_native_4130693f60694c8a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_4130693f60694c8a)]
    #[bench::alternating(args = (10usize), setup = setup_native_4130693f60694c8a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_4130693f60694c8a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_4130693f60694c8a)]
    fn native_4130693f60694c8a(input: support::Input) -> usize {
        let result = native_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_4130693f60694c8a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4130693f60694c8a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4130693F60694C8A,
        GROUP_NAME,
        "count_rust_0_2_orange_optimus_4130693f60694c8a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4130693f60694c8a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4130693f60694c8a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4130693f60694c8a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4130693f60694c8a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4130693f60694c8a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4130693f60694c8a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4130693f60694c8a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4130693f60694c8a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4130693f60694c8a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4130693f60694c8a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4130693f60694c8a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4130693f60694c8a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4130693f60694c8a)]
    fn rust_4130693f60694c8a(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4130693f60694c8a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4130693f60694c8a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4130693F60694C8A,
        GROUP_NAME,
        "count_rust_0_2_orange_optimus_4130693f60694c8a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4130693f60694c8a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4130693f60694c8a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4130693f60694c8a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4130693f60694c8a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4130693f60694c8a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4130693f60694c8a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4130693f60694c8a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4130693f60694c8a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4130693f60694c8a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4130693f60694c8a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4130693f60694c8a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4130693f60694c8a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4130693f60694c8a)]
    fn reference_4130693f60694c8a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4130693f60694c8a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_866b4117b45943a6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_866B4117B45943A6,
        GROUP_NAME,
        "count_rust_0_2_001ht_x06ht_866b4117b45943a6"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_866b4117b45943a6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_866b4117b45943a6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_866b4117b45943a6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_866b4117b45943a6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_866b4117b45943a6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_866b4117b45943a6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_866b4117b45943a6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_866b4117b45943a6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_866b4117b45943a6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_866b4117b45943a6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_866b4117b45943a6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_866b4117b45943a6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_866b4117b45943a6)]
    fn rust_866b4117b45943a6(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_866b4117b45943a6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_866b4117b45943a6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_866B4117B45943A6,
        GROUP_NAME,
        "count_rust_0_2_001ht_x06ht_866b4117b45943a6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_866b4117b45943a6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_866b4117b45943a6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_866b4117b45943a6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_866b4117b45943a6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_866b4117b45943a6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_866b4117b45943a6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_866b4117b45943a6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_866b4117b45943a6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_866b4117b45943a6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_866b4117b45943a6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_866b4117b45943a6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_866b4117b45943a6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_866b4117b45943a6)]
    fn reference_866b4117b45943a6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_866b4117b45943a6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_bea8e89ac00b1fbe(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_BEA8E89AC00B1FBE,
        GROUP_NAME,
        "count_rust_0_2_s7_m860_bea8e89ac00b1fbe"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_bea8e89ac00b1fbe)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_bea8e89ac00b1fbe)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_bea8e89ac00b1fbe)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_bea8e89ac00b1fbe)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_bea8e89ac00b1fbe)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_bea8e89ac00b1fbe)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_bea8e89ac00b1fbe)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_bea8e89ac00b1fbe)]
    #[bench::space_run(args = (8usize), setup = setup_rust_bea8e89ac00b1fbe)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_bea8e89ac00b1fbe)]
    #[bench::alternating(args = (10usize), setup = setup_rust_bea8e89ac00b1fbe)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_bea8e89ac00b1fbe)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_bea8e89ac00b1fbe)]
    fn rust_bea8e89ac00b1fbe(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_bea8e89ac00b1fbe"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_bea8e89ac00b1fbe(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BEA8E89AC00B1FBE,
        GROUP_NAME,
        "count_rust_0_2_s7_m860_bea8e89ac00b1fbe"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_bea8e89ac00b1fbe)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_bea8e89ac00b1fbe)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_bea8e89ac00b1fbe)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_bea8e89ac00b1fbe)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_bea8e89ac00b1fbe)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_bea8e89ac00b1fbe)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_bea8e89ac00b1fbe)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_bea8e89ac00b1fbe)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_bea8e89ac00b1fbe)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_bea8e89ac00b1fbe)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_bea8e89ac00b1fbe)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_bea8e89ac00b1fbe)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_bea8e89ac00b1fbe)]
    fn reference_bea8e89ac00b1fbe(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_bea8e89ac00b1fbe"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ffc633f6023b23e7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_FFC633F6023B23E7,
        GROUP_NAME,
        "count_pcre_0_2_iphone_iphone5_ffc633f6023b23e7"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ffc633f6023b23e7)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ffc633f6023b23e7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ffc633f6023b23e7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ffc633f6023b23e7)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ffc633f6023b23e7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ffc633f6023b23e7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ffc633f6023b23e7)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ffc633f6023b23e7)]
    #[bench::space_run(args = (8usize), setup = setup_native_ffc633f6023b23e7)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ffc633f6023b23e7)]
    #[bench::alternating(args = (10usize), setup = setup_native_ffc633f6023b23e7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ffc633f6023b23e7)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ffc633f6023b23e7)]
    fn native_ffc633f6023b23e7(input: support::Input) -> usize {
        let result = native_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ffc633f6023b23e7"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ffc633f6023b23e7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_FFC633F6023B23E7,
        GROUP_NAME,
        "count_rust_0_2_iphone_iphone5_ffc633f6023b23e7"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ffc633f6023b23e7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ffc633f6023b23e7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ffc633f6023b23e7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ffc633f6023b23e7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ffc633f6023b23e7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ffc633f6023b23e7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ffc633f6023b23e7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ffc633f6023b23e7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ffc633f6023b23e7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ffc633f6023b23e7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ffc633f6023b23e7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ffc633f6023b23e7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ffc633f6023b23e7)]
    fn rust_ffc633f6023b23e7(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ffc633f6023b23e7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ffc633f6023b23e7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FFC633F6023B23E7,
        GROUP_NAME,
        "count_rust_0_2_iphone_iphone5_ffc633f6023b23e7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ffc633f6023b23e7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ffc633f6023b23e7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ffc633f6023b23e7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ffc633f6023b23e7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ffc633f6023b23e7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ffc633f6023b23e7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ffc633f6023b23e7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ffc633f6023b23e7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ffc633f6023b23e7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ffc633f6023b23e7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ffc633f6023b23e7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ffc633f6023b23e7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ffc633f6023b23e7)]
    fn reference_ffc633f6023b23e7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ffc633f6023b23e7"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0fa134a43deba7d6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0FA134A43DEBA7D6,
        GROUP_NAME,
        "count_rust_0_2_vodafone_smart_0fa134a43deba7d6"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0fa134a43deba7d6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0fa134a43deba7d6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0fa134a43deba7d6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0fa134a43deba7d6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0fa134a43deba7d6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0fa134a43deba7d6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0fa134a43deba7d6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0fa134a43deba7d6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0fa134a43deba7d6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0fa134a43deba7d6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0fa134a43deba7d6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0fa134a43deba7d6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0fa134a43deba7d6)]
    fn rust_0fa134a43deba7d6(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0fa134a43deba7d6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0fa134a43deba7d6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0FA134A43DEBA7D6,
        GROUP_NAME,
        "count_rust_0_2_vodafone_smart_0fa134a43deba7d6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0fa134a43deba7d6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0fa134a43deba7d6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0fa134a43deba7d6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0fa134a43deba7d6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0fa134a43deba7d6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0fa134a43deba7d6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0fa134a43deba7d6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0fa134a43deba7d6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0fa134a43deba7d6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0fa134a43deba7d6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0fa134a43deba7d6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0fa134a43deba7d6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0fa134a43deba7d6)]
    fn reference_0fa134a43deba7d6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0fa134a43deba7d6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5a424de0686b1542(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5A424DE0686B1542,
        GROUP_NAME,
        "count_rust_0_2_dl1_dl1_5a424de0686b1542"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5a424de0686b1542)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5a424de0686b1542)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5a424de0686b1542)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5a424de0686b1542)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5a424de0686b1542)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5a424de0686b1542)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5a424de0686b1542)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5a424de0686b1542)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5a424de0686b1542)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5a424de0686b1542)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5a424de0686b1542)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5a424de0686b1542)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5a424de0686b1542)]
    fn rust_5a424de0686b1542(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5a424de0686b1542"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5a424de0686b1542(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5A424DE0686B1542,
        GROUP_NAME,
        "count_rust_0_2_dl1_dl1_5a424de0686b1542"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5a424de0686b1542)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5a424de0686b1542)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5a424de0686b1542)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5a424de0686b1542)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5a424de0686b1542)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5a424de0686b1542)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5a424de0686b1542)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5a424de0686b1542)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5a424de0686b1542)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5a424de0686b1542)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5a424de0686b1542)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5a424de0686b1542)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5a424de0686b1542)]
    fn reference_5a424de0686b1542(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5a424de0686b1542"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8b939d6deeb61e6d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8B939D6DEEB61E6D,
        GROUP_NAME,
        "count_rust_0_2_de88plus_md70_8b939d6deeb61e6d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8b939d6deeb61e6d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8b939d6deeb61e6d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8b939d6deeb61e6d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8b939d6deeb61e6d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8b939d6deeb61e6d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8b939d6deeb61e6d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8b939d6deeb61e6d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8b939d6deeb61e6d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8b939d6deeb61e6d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8b939d6deeb61e6d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8b939d6deeb61e6d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8b939d6deeb61e6d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8b939d6deeb61e6d)]
    fn rust_8b939d6deeb61e6d(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8b939d6deeb61e6d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8b939d6deeb61e6d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8B939D6DEEB61E6D,
        GROUP_NAME,
        "count_rust_0_2_de88plus_md70_8b939d6deeb61e6d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8b939d6deeb61e6d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8b939d6deeb61e6d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8b939d6deeb61e6d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8b939d6deeb61e6d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8b939d6deeb61e6d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8b939d6deeb61e6d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8b939d6deeb61e6d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8b939d6deeb61e6d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8b939d6deeb61e6d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8b939d6deeb61e6d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8b939d6deeb61e6d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8b939d6deeb61e6d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8b939d6deeb61e6d)]
    fn reference_8b939d6deeb61e6d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8b939d6deeb61e6d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a8446fdc7c3ef7af(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A8446FDC7C3EF7AF,
        GROUP_NAME,
        "count_rust_0_2_fz_a1b_a8446fdc7c3ef7af"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a8446fdc7c3ef7af)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a8446fdc7c3ef7af)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a8446fdc7c3ef7af)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a8446fdc7c3ef7af)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a8446fdc7c3ef7af)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a8446fdc7c3ef7af)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a8446fdc7c3ef7af)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a8446fdc7c3ef7af)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a8446fdc7c3ef7af)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a8446fdc7c3ef7af)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a8446fdc7c3ef7af)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a8446fdc7c3ef7af)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a8446fdc7c3ef7af)]
    fn rust_a8446fdc7c3ef7af(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a8446fdc7c3ef7af"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a8446fdc7c3ef7af(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A8446FDC7C3EF7AF,
        GROUP_NAME,
        "count_rust_0_2_fz_a1b_a8446fdc7c3ef7af"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a8446fdc7c3ef7af)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a8446fdc7c3ef7af)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a8446fdc7c3ef7af)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a8446fdc7c3ef7af)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a8446fdc7c3ef7af)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a8446fdc7c3ef7af)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a8446fdc7c3ef7af)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a8446fdc7c3ef7af)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a8446fdc7c3ef7af)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a8446fdc7c3ef7af)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a8446fdc7c3ef7af)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a8446fdc7c3ef7af)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a8446fdc7c3ef7af)]
    fn reference_a8446fdc7c3ef7af(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a8446fdc7c3ef7af"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f0a67adbc020495d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F0A67ADBC020495D,
        GROUP_NAME,
        "count_pcre_0_2_oyster500_opal_f0a67adbc020495d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f0a67adbc020495d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f0a67adbc020495d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f0a67adbc020495d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f0a67adbc020495d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f0a67adbc020495d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f0a67adbc020495d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f0a67adbc020495d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f0a67adbc020495d)]
    #[bench::space_run(args = (8usize), setup = setup_native_f0a67adbc020495d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f0a67adbc020495d)]
    #[bench::alternating(args = (10usize), setup = setup_native_f0a67adbc020495d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f0a67adbc020495d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f0a67adbc020495d)]
    fn native_f0a67adbc020495d(input: support::Input) -> usize {
        let result = native_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f0a67adbc020495d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f0a67adbc020495d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F0A67ADBC020495D,
        GROUP_NAME,
        "count_rust_0_2_oyster500_opal_f0a67adbc020495d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f0a67adbc020495d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f0a67adbc020495d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f0a67adbc020495d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f0a67adbc020495d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f0a67adbc020495d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f0a67adbc020495d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f0a67adbc020495d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f0a67adbc020495d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f0a67adbc020495d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f0a67adbc020495d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f0a67adbc020495d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f0a67adbc020495d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f0a67adbc020495d)]
    fn rust_f0a67adbc020495d(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f0a67adbc020495d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f0a67adbc020495d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F0A67ADBC020495D,
        GROUP_NAME,
        "count_rust_0_2_oyster500_opal_f0a67adbc020495d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f0a67adbc020495d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f0a67adbc020495d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f0a67adbc020495d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f0a67adbc020495d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f0a67adbc020495d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f0a67adbc020495d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f0a67adbc020495d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f0a67adbc020495d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f0a67adbc020495d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f0a67adbc020495d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f0a67adbc020495d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f0a67adbc020495d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f0a67adbc020495d)]
    fn reference_f0a67adbc020495d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f0a67adbc020495d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_39c4949ced9c3dff(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_39C4949CED9C3DFF,
        GROUP_NAME,
        "count_rust_0_2_x700_hold_39c4949ced9c3dff"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_39c4949ced9c3dff)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_39c4949ced9c3dff)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_39c4949ced9c3dff)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_39c4949ced9c3dff)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_39c4949ced9c3dff)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_39c4949ced9c3dff)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_39c4949ced9c3dff)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_39c4949ced9c3dff)]
    #[bench::space_run(args = (8usize), setup = setup_rust_39c4949ced9c3dff)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_39c4949ced9c3dff)]
    #[bench::alternating(args = (10usize), setup = setup_rust_39c4949ced9c3dff)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_39c4949ced9c3dff)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_39c4949ced9c3dff)]
    fn rust_39c4949ced9c3dff(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_39c4949ced9c3dff"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_39c4949ced9c3dff(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_39C4949CED9C3DFF,
        GROUP_NAME,
        "count_rust_0_2_x700_hold_39c4949ced9c3dff"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_39c4949ced9c3dff)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_39c4949ced9c3dff)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_39c4949ced9c3dff)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_39c4949ced9c3dff)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_39c4949ced9c3dff)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_39c4949ced9c3dff)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_39c4949ced9c3dff)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_39c4949ced9c3dff)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_39c4949ced9c3dff)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_39c4949ced9c3dff)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_39c4949ced9c3dff)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_39c4949ced9c3dff)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_39c4949ced9c3dff)]
    fn reference_39c4949ced9c3dff(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_39c4949ced9c3dff"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_92942639207a1bb9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_92942639207A1BB9,
        GROUP_NAME,
        "count_rust_0_2_m532_q572_92942639207a1bb9"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_92942639207a1bb9)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_92942639207a1bb9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_92942639207a1bb9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_92942639207a1bb9)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_92942639207a1bb9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_92942639207a1bb9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_92942639207a1bb9)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_92942639207a1bb9)]
    #[bench::space_run(args = (8usize), setup = setup_rust_92942639207a1bb9)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_92942639207a1bb9)]
    #[bench::alternating(args = (10usize), setup = setup_rust_92942639207a1bb9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_92942639207a1bb9)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_92942639207a1bb9)]
    fn rust_92942639207a1bb9(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_92942639207a1bb9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_92942639207a1bb9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_92942639207A1BB9,
        GROUP_NAME,
        "count_rust_0_2_m532_q572_92942639207a1bb9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_92942639207a1bb9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_92942639207a1bb9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_92942639207a1bb9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_92942639207a1bb9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_92942639207a1bb9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_92942639207a1bb9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_92942639207a1bb9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_92942639207a1bb9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_92942639207a1bb9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_92942639207a1bb9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_92942639207a1bb9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_92942639207a1bb9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_92942639207a1bb9)]
    fn reference_92942639207a1bb9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_92942639207a1bb9"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b9ed7c7b29d75555(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B9ED7C7B29D75555,
        GROUP_NAME,
        "count_pcre_0_2_c771_cal21_b9ed7c7b29d75555"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b9ed7c7b29d75555)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b9ed7c7b29d75555)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b9ed7c7b29d75555)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b9ed7c7b29d75555)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b9ed7c7b29d75555)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b9ed7c7b29d75555)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b9ed7c7b29d75555)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b9ed7c7b29d75555)]
    #[bench::space_run(args = (8usize), setup = setup_native_b9ed7c7b29d75555)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b9ed7c7b29d75555)]
    #[bench::alternating(args = (10usize), setup = setup_native_b9ed7c7b29d75555)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b9ed7c7b29d75555)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b9ed7c7b29d75555)]
    fn native_b9ed7c7b29d75555(input: support::Input) -> usize {
        let result = native_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b9ed7c7b29d75555"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b9ed7c7b29d75555(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B9ED7C7B29D75555,
        GROUP_NAME,
        "count_rust_0_2_c771_cal21_b9ed7c7b29d75555"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b9ed7c7b29d75555)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b9ed7c7b29d75555)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b9ed7c7b29d75555)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b9ed7c7b29d75555)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b9ed7c7b29d75555)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b9ed7c7b29d75555)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b9ed7c7b29d75555)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b9ed7c7b29d75555)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b9ed7c7b29d75555)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b9ed7c7b29d75555)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b9ed7c7b29d75555)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b9ed7c7b29d75555)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b9ed7c7b29d75555)]
    fn rust_b9ed7c7b29d75555(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b9ed7c7b29d75555"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b9ed7c7b29d75555(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B9ED7C7B29D75555,
        GROUP_NAME,
        "count_rust_0_2_c771_cal21_b9ed7c7b29d75555"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b9ed7c7b29d75555)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b9ed7c7b29d75555)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b9ed7c7b29d75555)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b9ed7c7b29d75555)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b9ed7c7b29d75555)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b9ed7c7b29d75555)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b9ed7c7b29d75555)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b9ed7c7b29d75555)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b9ed7c7b29d75555)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b9ed7c7b29d75555)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b9ed7c7b29d75555)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b9ed7c7b29d75555)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b9ed7c7b29d75555)]
    fn reference_b9ed7c7b29d75555(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b9ed7c7b29d75555"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ea9d9e3bd9e4a2c2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_EA9D9E3BD9E4A2C2,
        GROUP_NAME,
        "count_pcre_0_2_g7_m1013_ea9d9e3bd9e4a2c2"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ea9d9e3bd9e4a2c2)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ea9d9e3bd9e4a2c2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ea9d9e3bd9e4a2c2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ea9d9e3bd9e4a2c2)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ea9d9e3bd9e4a2c2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ea9d9e3bd9e4a2c2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ea9d9e3bd9e4a2c2)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ea9d9e3bd9e4a2c2)]
    #[bench::space_run(args = (8usize), setup = setup_native_ea9d9e3bd9e4a2c2)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ea9d9e3bd9e4a2c2)]
    #[bench::alternating(args = (10usize), setup = setup_native_ea9d9e3bd9e4a2c2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ea9d9e3bd9e4a2c2)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ea9d9e3bd9e4a2c2)]
    fn native_ea9d9e3bd9e4a2c2(input: support::Input) -> usize {
        let result = native_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ea9d9e3bd9e4a2c2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ea9d9e3bd9e4a2c2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_EA9D9E3BD9E4A2C2,
        GROUP_NAME,
        "count_rust_0_2_g7_m1013_ea9d9e3bd9e4a2c2"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ea9d9e3bd9e4a2c2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ea9d9e3bd9e4a2c2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ea9d9e3bd9e4a2c2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ea9d9e3bd9e4a2c2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ea9d9e3bd9e4a2c2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ea9d9e3bd9e4a2c2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ea9d9e3bd9e4a2c2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ea9d9e3bd9e4a2c2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ea9d9e3bd9e4a2c2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ea9d9e3bd9e4a2c2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ea9d9e3bd9e4a2c2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ea9d9e3bd9e4a2c2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ea9d9e3bd9e4a2c2)]
    fn rust_ea9d9e3bd9e4a2c2(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ea9d9e3bd9e4a2c2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ea9d9e3bd9e4a2c2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_EA9D9E3BD9E4A2C2,
        GROUP_NAME,
        "count_rust_0_2_g7_m1013_ea9d9e3bd9e4a2c2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ea9d9e3bd9e4a2c2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ea9d9e3bd9e4a2c2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ea9d9e3bd9e4a2c2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ea9d9e3bd9e4a2c2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ea9d9e3bd9e4a2c2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ea9d9e3bd9e4a2c2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ea9d9e3bd9e4a2c2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ea9d9e3bd9e4a2c2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ea9d9e3bd9e4a2c2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ea9d9e3bd9e4a2c2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ea9d9e3bd9e4a2c2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ea9d9e3bd9e4a2c2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ea9d9e3bd9e4a2c2)]
    fn reference_ea9d9e3bd9e4a2c2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ea9d9e3bd9e4a2c2"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c847b9f242b5214b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_C847B9F242B5214B,
        GROUP_NAME,
        "count_pcre_0_2_a28_a32_c847b9f242b5214b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_c847b9f242b5214b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c847b9f242b5214b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c847b9f242b5214b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c847b9f242b5214b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c847b9f242b5214b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c847b9f242b5214b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c847b9f242b5214b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c847b9f242b5214b)]
    #[bench::space_run(args = (8usize), setup = setup_native_c847b9f242b5214b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c847b9f242b5214b)]
    #[bench::alternating(args = (10usize), setup = setup_native_c847b9f242b5214b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c847b9f242b5214b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c847b9f242b5214b)]
    fn native_c847b9f242b5214b(input: support::Input) -> usize {
        let result = native_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c847b9f242b5214b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c847b9f242b5214b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C847B9F242B5214B,
        GROUP_NAME,
        "count_rust_0_2_a28_a32_c847b9f242b5214b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c847b9f242b5214b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c847b9f242b5214b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c847b9f242b5214b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c847b9f242b5214b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c847b9f242b5214b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c847b9f242b5214b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c847b9f242b5214b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c847b9f242b5214b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c847b9f242b5214b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c847b9f242b5214b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c847b9f242b5214b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c847b9f242b5214b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c847b9f242b5214b)]
    fn rust_c847b9f242b5214b(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c847b9f242b5214b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c847b9f242b5214b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C847B9F242B5214B,
        GROUP_NAME,
        "count_rust_0_2_a28_a32_c847b9f242b5214b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c847b9f242b5214b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c847b9f242b5214b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c847b9f242b5214b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c847b9f242b5214b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c847b9f242b5214b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c847b9f242b5214b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c847b9f242b5214b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c847b9f242b5214b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c847b9f242b5214b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c847b9f242b5214b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c847b9f242b5214b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c847b9f242b5214b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c847b9f242b5214b)]
    fn reference_c847b9f242b5214b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c847b9f242b5214b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_9336bcb602ff8eb3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_9336BCB602FF8EB3,
        GROUP_NAME,
        "count_pcre_0_2_a2_a5_9336bcb602ff8eb3"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_9336bcb602ff8eb3)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_9336bcb602ff8eb3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_9336bcb602ff8eb3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_9336bcb602ff8eb3)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_9336bcb602ff8eb3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_9336bcb602ff8eb3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_9336bcb602ff8eb3)]
    #[bench::zero_run(args = (7usize), setup = setup_native_9336bcb602ff8eb3)]
    #[bench::space_run(args = (8usize), setup = setup_native_9336bcb602ff8eb3)]
    #[bench::newline_run(args = (9usize), setup = setup_native_9336bcb602ff8eb3)]
    #[bench::alternating(args = (10usize), setup = setup_native_9336bcb602ff8eb3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_9336bcb602ff8eb3)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_9336bcb602ff8eb3)]
    fn native_9336bcb602ff8eb3(input: support::Input) -> usize {
        let result = native_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_9336bcb602ff8eb3"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9336bcb602ff8eb3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9336BCB602FF8EB3,
        GROUP_NAME,
        "count_rust_0_2_a2_a5_9336bcb602ff8eb3"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9336bcb602ff8eb3)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9336bcb602ff8eb3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9336bcb602ff8eb3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9336bcb602ff8eb3)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9336bcb602ff8eb3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9336bcb602ff8eb3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9336bcb602ff8eb3)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9336bcb602ff8eb3)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9336bcb602ff8eb3)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9336bcb602ff8eb3)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9336bcb602ff8eb3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9336bcb602ff8eb3)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9336bcb602ff8eb3)]
    fn rust_9336bcb602ff8eb3(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9336bcb602ff8eb3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9336bcb602ff8eb3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9336BCB602FF8EB3,
        GROUP_NAME,
        "count_rust_0_2_a2_a5_9336bcb602ff8eb3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9336bcb602ff8eb3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9336bcb602ff8eb3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9336bcb602ff8eb3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9336bcb602ff8eb3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9336bcb602ff8eb3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9336bcb602ff8eb3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9336bcb602ff8eb3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9336bcb602ff8eb3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9336bcb602ff8eb3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9336bcb602ff8eb3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9336bcb602ff8eb3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9336bcb602ff8eb3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9336bcb602ff8eb3)]
    fn reference_9336bcb602ff8eb3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9336bcb602ff8eb3"
        );
        std::hint::black_box(result)
    }
    fn setup_native_01e93b93555b7bba(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_01E93B93555B7BBA,
        GROUP_NAME,
        "count_pcre_0_2_003p_101p_01e93b93555b7bba"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_01e93b93555b7bba)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_01e93b93555b7bba)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_01e93b93555b7bba)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_01e93b93555b7bba)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_01e93b93555b7bba)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_01e93b93555b7bba)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_01e93b93555b7bba)]
    #[bench::zero_run(args = (7usize), setup = setup_native_01e93b93555b7bba)]
    #[bench::space_run(args = (8usize), setup = setup_native_01e93b93555b7bba)]
    #[bench::newline_run(args = (9usize), setup = setup_native_01e93b93555b7bba)]
    #[bench::alternating(args = (10usize), setup = setup_native_01e93b93555b7bba)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_01e93b93555b7bba)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_01e93b93555b7bba)]
    fn native_01e93b93555b7bba(input: support::Input) -> usize {
        let result = native_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_01e93b93555b7bba"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_01e93b93555b7bba(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_01E93B93555B7BBA,
        GROUP_NAME,
        "count_rust_0_2_003p_101p_01e93b93555b7bba"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_01e93b93555b7bba)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_01e93b93555b7bba)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_01e93b93555b7bba)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_01e93b93555b7bba)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_01e93b93555b7bba)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_01e93b93555b7bba)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_01e93b93555b7bba)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_01e93b93555b7bba)]
    #[bench::space_run(args = (8usize), setup = setup_rust_01e93b93555b7bba)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_01e93b93555b7bba)]
    #[bench::alternating(args = (10usize), setup = setup_rust_01e93b93555b7bba)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_01e93b93555b7bba)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_01e93b93555b7bba)]
    fn rust_01e93b93555b7bba(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_01e93b93555b7bba"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_01e93b93555b7bba(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_01E93B93555B7BBA,
        GROUP_NAME,
        "count_rust_0_2_003p_101p_01e93b93555b7bba"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_01e93b93555b7bba)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_01e93b93555b7bba)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_01e93b93555b7bba)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_01e93b93555b7bba)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_01e93b93555b7bba)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_01e93b93555b7bba)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_01e93b93555b7bba)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_01e93b93555b7bba)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_01e93b93555b7bba)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_01e93b93555b7bba)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_01e93b93555b7bba)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_01e93b93555b7bba)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_01e93b93555b7bba)]
    fn reference_01e93b93555b7bba(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_01e93b93555b7bba"
        );
        std::hint::black_box(result)
    }
    fn setup_native_7ce8bf29349ded84(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_7CE8BF29349DED84,
        GROUP_NAME,
        "count_pcre_0_2_a1_07_7ce8bf29349ded84"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_7ce8bf29349ded84)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_7ce8bf29349ded84)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_7ce8bf29349ded84)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_7ce8bf29349ded84)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_7ce8bf29349ded84)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_7ce8bf29349ded84)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_7ce8bf29349ded84)]
    #[bench::zero_run(args = (7usize), setup = setup_native_7ce8bf29349ded84)]
    #[bench::space_run(args = (8usize), setup = setup_native_7ce8bf29349ded84)]
    #[bench::newline_run(args = (9usize), setup = setup_native_7ce8bf29349ded84)]
    #[bench::alternating(args = (10usize), setup = setup_native_7ce8bf29349ded84)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_7ce8bf29349ded84)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_7ce8bf29349ded84)]
    fn native_7ce8bf29349ded84(input: support::Input) -> usize {
        let result = native_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_7ce8bf29349ded84"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7ce8bf29349ded84(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7CE8BF29349DED84,
        GROUP_NAME,
        "count_rust_0_2_a1_07_7ce8bf29349ded84"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7ce8bf29349ded84)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7ce8bf29349ded84)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7ce8bf29349ded84)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7ce8bf29349ded84)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7ce8bf29349ded84)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7ce8bf29349ded84)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7ce8bf29349ded84)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7ce8bf29349ded84)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7ce8bf29349ded84)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7ce8bf29349ded84)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7ce8bf29349ded84)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7ce8bf29349ded84)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7ce8bf29349ded84)]
    fn rust_7ce8bf29349ded84(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7ce8bf29349ded84"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7ce8bf29349ded84(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7CE8BF29349DED84,
        GROUP_NAME,
        "count_rust_0_2_a1_07_7ce8bf29349ded84"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7ce8bf29349ded84)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7ce8bf29349ded84)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7ce8bf29349ded84)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7ce8bf29349ded84)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7ce8bf29349ded84)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7ce8bf29349ded84)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7ce8bf29349ded84)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7ce8bf29349ded84)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7ce8bf29349ded84)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7ce8bf29349ded84)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7ce8bf29349ded84)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7ce8bf29349ded84)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7ce8bf29349ded84)]
    fn reference_7ce8bf29349ded84(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7ce8bf29349ded84"
        );
        std::hint::black_box(result)
    }
    fn setup_native_0d01b134809044d6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_0D01B134809044D6,
        GROUP_NAME,
        "count_pcre_0_2_m701_m7_0d01b134809044d6"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_0d01b134809044d6)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_0d01b134809044d6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_0d01b134809044d6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_0d01b134809044d6)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_0d01b134809044d6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_0d01b134809044d6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_0d01b134809044d6)]
    #[bench::zero_run(args = (7usize), setup = setup_native_0d01b134809044d6)]
    #[bench::space_run(args = (8usize), setup = setup_native_0d01b134809044d6)]
    #[bench::newline_run(args = (9usize), setup = setup_native_0d01b134809044d6)]
    #[bench::alternating(args = (10usize), setup = setup_native_0d01b134809044d6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_0d01b134809044d6)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_0d01b134809044d6)]
    fn native_0d01b134809044d6(input: support::Input) -> usize {
        let result = native_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_0d01b134809044d6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0d01b134809044d6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0D01B134809044D6,
        GROUP_NAME,
        "count_rust_0_2_m701_m7_0d01b134809044d6"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0d01b134809044d6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0d01b134809044d6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0d01b134809044d6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0d01b134809044d6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0d01b134809044d6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0d01b134809044d6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0d01b134809044d6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0d01b134809044d6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0d01b134809044d6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0d01b134809044d6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0d01b134809044d6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0d01b134809044d6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0d01b134809044d6)]
    fn rust_0d01b134809044d6(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0d01b134809044d6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0d01b134809044d6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0D01B134809044D6,
        GROUP_NAME,
        "count_rust_0_2_m701_m7_0d01b134809044d6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0d01b134809044d6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0d01b134809044d6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0d01b134809044d6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0d01b134809044d6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0d01b134809044d6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0d01b134809044d6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0d01b134809044d6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0d01b134809044d6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0d01b134809044d6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0d01b134809044d6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0d01b134809044d6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0d01b134809044d6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0d01b134809044d6)]
    fn reference_0d01b134809044d6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0d01b134809044d6"
        );
        std::hint::black_box(result)
    }
    fn setup_native_4c2af459178f9a41(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_4C2AF459178F9A41,
        GROUP_NAME,
        "count_pcre_0_2_vox_vox_4c2af459178f9a41"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_4c2af459178f9a41)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_4c2af459178f9a41)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_4c2af459178f9a41)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_4c2af459178f9a41)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_4c2af459178f9a41)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_4c2af459178f9a41)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_4c2af459178f9a41)]
    #[bench::zero_run(args = (7usize), setup = setup_native_4c2af459178f9a41)]
    #[bench::space_run(args = (8usize), setup = setup_native_4c2af459178f9a41)]
    #[bench::newline_run(args = (9usize), setup = setup_native_4c2af459178f9a41)]
    #[bench::alternating(args = (10usize), setup = setup_native_4c2af459178f9a41)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_4c2af459178f9a41)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_4c2af459178f9a41)]
    fn native_4c2af459178f9a41(input: support::Input) -> usize {
        let result = native_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_4c2af459178f9a41"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4c2af459178f9a41(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4C2AF459178F9A41,
        GROUP_NAME,
        "count_rust_0_2_vox_vox_4c2af459178f9a41"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4c2af459178f9a41)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4c2af459178f9a41)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4c2af459178f9a41)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4c2af459178f9a41)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4c2af459178f9a41)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4c2af459178f9a41)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4c2af459178f9a41)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4c2af459178f9a41)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4c2af459178f9a41)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4c2af459178f9a41)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4c2af459178f9a41)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4c2af459178f9a41)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4c2af459178f9a41)]
    fn rust_4c2af459178f9a41(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4c2af459178f9a41"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4c2af459178f9a41(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4C2AF459178F9A41,
        GROUP_NAME,
        "count_rust_0_2_vox_vox_4c2af459178f9a41"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4c2af459178f9a41)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4c2af459178f9a41)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4c2af459178f9a41)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4c2af459178f9a41)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4c2af459178f9a41)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4c2af459178f9a41)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4c2af459178f9a41)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4c2af459178f9a41)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4c2af459178f9a41)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4c2af459178f9a41)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4c2af459178f9a41)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4c2af459178f9a41)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4c2af459178f9a41)]
    fn reference_4c2af459178f9a41(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4c2af459178f9a41"
        );
        std::hint::black_box(result)
    }
    fn setup_native_af7a8d7c7bcf3f36(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_AF7A8D7C7BCF3F36,
        GROUP_NAME,
        "count_pcre_0_2_tb07sta_tb10sta_af7a8d7c7bcf3f36"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_af7a8d7c7bcf3f36)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_af7a8d7c7bcf3f36)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_af7a8d7c7bcf3f36)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_af7a8d7c7bcf3f36)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_af7a8d7c7bcf3f36)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_af7a8d7c7bcf3f36)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_af7a8d7c7bcf3f36)]
    #[bench::zero_run(args = (7usize), setup = setup_native_af7a8d7c7bcf3f36)]
    #[bench::space_run(args = (8usize), setup = setup_native_af7a8d7c7bcf3f36)]
    #[bench::newline_run(args = (9usize), setup = setup_native_af7a8d7c7bcf3f36)]
    #[bench::alternating(args = (10usize), setup = setup_native_af7a8d7c7bcf3f36)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_af7a8d7c7bcf3f36)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_af7a8d7c7bcf3f36)]
    fn native_af7a8d7c7bcf3f36(input: support::Input) -> usize {
        let result = native_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_af7a8d7c7bcf3f36"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_af7a8d7c7bcf3f36(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_AF7A8D7C7BCF3F36,
        GROUP_NAME,
        "count_rust_0_2_tb07sta_tb10sta_af7a8d7c7bcf3f36"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_af7a8d7c7bcf3f36)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_af7a8d7c7bcf3f36)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_af7a8d7c7bcf3f36)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_af7a8d7c7bcf3f36)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_af7a8d7c7bcf3f36)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_af7a8d7c7bcf3f36)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_af7a8d7c7bcf3f36)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_af7a8d7c7bcf3f36)]
    #[bench::space_run(args = (8usize), setup = setup_rust_af7a8d7c7bcf3f36)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_af7a8d7c7bcf3f36)]
    #[bench::alternating(args = (10usize), setup = setup_rust_af7a8d7c7bcf3f36)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_af7a8d7c7bcf3f36)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_af7a8d7c7bcf3f36)]
    fn rust_af7a8d7c7bcf3f36(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_af7a8d7c7bcf3f36"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_af7a8d7c7bcf3f36(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_AF7A8D7C7BCF3F36,
        GROUP_NAME,
        "count_rust_0_2_tb07sta_tb10sta_af7a8d7c7bcf3f36"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_af7a8d7c7bcf3f36)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_af7a8d7c7bcf3f36)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_af7a8d7c7bcf3f36)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_af7a8d7c7bcf3f36)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_af7a8d7c7bcf3f36)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_af7a8d7c7bcf3f36)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_af7a8d7c7bcf3f36)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_af7a8d7c7bcf3f36)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_af7a8d7c7bcf3f36)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_af7a8d7c7bcf3f36)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_af7a8d7c7bcf3f36)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_af7a8d7c7bcf3f36)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_af7a8d7c7bcf3f36)]
    fn reference_af7a8d7c7bcf3f36(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_af7a8d7c7bcf3f36"
        );
        std::hint::black_box(result)
    }
    fn setup_native_43dab7629ff8c630(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_43DAB7629FF8C630,
        GROUP_NAME,
        "count_pcre_0_2_hy5001_hy6501_43dab7629ff8c630"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_43dab7629ff8c630)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_43dab7629ff8c630)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_43dab7629ff8c630)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_43dab7629ff8c630)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_43dab7629ff8c630)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_43dab7629ff8c630)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_43dab7629ff8c630)]
    #[bench::zero_run(args = (7usize), setup = setup_native_43dab7629ff8c630)]
    #[bench::space_run(args = (8usize), setup = setup_native_43dab7629ff8c630)]
    #[bench::newline_run(args = (9usize), setup = setup_native_43dab7629ff8c630)]
    #[bench::alternating(args = (10usize), setup = setup_native_43dab7629ff8c630)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_43dab7629ff8c630)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_43dab7629ff8c630)]
    fn native_43dab7629ff8c630(input: support::Input) -> usize {
        let result = native_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_43dab7629ff8c630"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_43dab7629ff8c630(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_43DAB7629FF8C630,
        GROUP_NAME,
        "count_rust_0_2_hy5001_hy6501_43dab7629ff8c630"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_43dab7629ff8c630)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_43dab7629ff8c630)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_43dab7629ff8c630)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_43dab7629ff8c630)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_43dab7629ff8c630)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_43dab7629ff8c630)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_43dab7629ff8c630)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_43dab7629ff8c630)]
    #[bench::space_run(args = (8usize), setup = setup_rust_43dab7629ff8c630)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_43dab7629ff8c630)]
    #[bench::alternating(args = (10usize), setup = setup_rust_43dab7629ff8c630)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_43dab7629ff8c630)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_43dab7629ff8c630)]
    fn rust_43dab7629ff8c630(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_43dab7629ff8c630"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_43dab7629ff8c630(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_43DAB7629FF8C630,
        GROUP_NAME,
        "count_rust_0_2_hy5001_hy6501_43dab7629ff8c630"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_43dab7629ff8c630)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_43dab7629ff8c630)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_43dab7629ff8c630)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_43dab7629ff8c630)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_43dab7629ff8c630)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_43dab7629ff8c630)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_43dab7629ff8c630)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_43dab7629ff8c630)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_43dab7629ff8c630)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_43dab7629ff8c630)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_43dab7629ff8c630)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_43dab7629ff8c630)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_43dab7629ff8c630)]
    fn reference_43dab7629ff8c630(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_43dab7629ff8c630"
        );
        std::hint::black_box(result)
    }
    fn setup_native_dfdd88ba6c57b931(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_DFDD88BA6C57B931,
        GROUP_NAME,
        "count_pcre_0_2_m030_m031_dfdd88ba6c57b931"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_dfdd88ba6c57b931)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_dfdd88ba6c57b931)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_dfdd88ba6c57b931)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_dfdd88ba6c57b931)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_dfdd88ba6c57b931)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_dfdd88ba6c57b931)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_dfdd88ba6c57b931)]
    #[bench::zero_run(args = (7usize), setup = setup_native_dfdd88ba6c57b931)]
    #[bench::space_run(args = (8usize), setup = setup_native_dfdd88ba6c57b931)]
    #[bench::newline_run(args = (9usize), setup = setup_native_dfdd88ba6c57b931)]
    #[bench::alternating(args = (10usize), setup = setup_native_dfdd88ba6c57b931)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_dfdd88ba6c57b931)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_dfdd88ba6c57b931)]
    fn native_dfdd88ba6c57b931(input: support::Input) -> usize {
        let result = native_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_dfdd88ba6c57b931"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_dfdd88ba6c57b931(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_DFDD88BA6C57B931,
        GROUP_NAME,
        "count_rust_0_2_m030_m031_dfdd88ba6c57b931"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_dfdd88ba6c57b931)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_dfdd88ba6c57b931)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_dfdd88ba6c57b931)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_dfdd88ba6c57b931)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_dfdd88ba6c57b931)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_dfdd88ba6c57b931)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_dfdd88ba6c57b931)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_dfdd88ba6c57b931)]
    #[bench::space_run(args = (8usize), setup = setup_rust_dfdd88ba6c57b931)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_dfdd88ba6c57b931)]
    #[bench::alternating(args = (10usize), setup = setup_rust_dfdd88ba6c57b931)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_dfdd88ba6c57b931)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_dfdd88ba6c57b931)]
    fn rust_dfdd88ba6c57b931(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_dfdd88ba6c57b931"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_dfdd88ba6c57b931(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DFDD88BA6C57B931,
        GROUP_NAME,
        "count_rust_0_2_m030_m031_dfdd88ba6c57b931"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_dfdd88ba6c57b931)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_dfdd88ba6c57b931)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_dfdd88ba6c57b931)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_dfdd88ba6c57b931)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_dfdd88ba6c57b931)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_dfdd88ba6c57b931)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_dfdd88ba6c57b931)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_dfdd88ba6c57b931)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_dfdd88ba6c57b931)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_dfdd88ba6c57b931)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_dfdd88ba6c57b931)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_dfdd88ba6c57b931)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_dfdd88ba6c57b931)]
    fn reference_dfdd88ba6c57b931(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_dfdd88ba6c57b931"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e060e603252457fd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E060E603252457FD,
        GROUP_NAME,
        "count_pcre_0_2_t100_t200_e060e603252457fd"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e060e603252457fd)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e060e603252457fd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e060e603252457fd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e060e603252457fd)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e060e603252457fd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e060e603252457fd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e060e603252457fd)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e060e603252457fd)]
    #[bench::space_run(args = (8usize), setup = setup_native_e060e603252457fd)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e060e603252457fd)]
    #[bench::alternating(args = (10usize), setup = setup_native_e060e603252457fd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e060e603252457fd)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e060e603252457fd)]
    fn native_e060e603252457fd(input: support::Input) -> usize {
        let result = native_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e060e603252457fd"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e060e603252457fd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E060E603252457FD,
        GROUP_NAME,
        "count_rust_0_2_t100_t200_e060e603252457fd"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e060e603252457fd)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e060e603252457fd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e060e603252457fd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e060e603252457fd)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e060e603252457fd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e060e603252457fd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e060e603252457fd)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e060e603252457fd)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e060e603252457fd)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e060e603252457fd)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e060e603252457fd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e060e603252457fd)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e060e603252457fd)]
    fn rust_e060e603252457fd(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e060e603252457fd"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e060e603252457fd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E060E603252457FD,
        GROUP_NAME,
        "count_rust_0_2_t100_t200_e060e603252457fd"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e060e603252457fd)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e060e603252457fd)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e060e603252457fd)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e060e603252457fd)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e060e603252457fd)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e060e603252457fd)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e060e603252457fd)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e060e603252457fd)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e060e603252457fd)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e060e603252457fd)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e060e603252457fd)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e060e603252457fd)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e060e603252457fd)]
    fn reference_e060e603252457fd(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e060e603252457fd"
        );
        std::hint::black_box(result)
    }
    fn setup_native_80b643661a7a9003(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_80B643661A7A9003,
        GROUP_NAME,
        "count_pcre_0_2_d633_d822_80b643661a7a9003"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_80b643661a7a9003)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_80b643661a7a9003)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_80b643661a7a9003)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_80b643661a7a9003)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_80b643661a7a9003)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_80b643661a7a9003)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_80b643661a7a9003)]
    #[bench::zero_run(args = (7usize), setup = setup_native_80b643661a7a9003)]
    #[bench::space_run(args = (8usize), setup = setup_native_80b643661a7a9003)]
    #[bench::newline_run(args = (9usize), setup = setup_native_80b643661a7a9003)]
    #[bench::alternating(args = (10usize), setup = setup_native_80b643661a7a9003)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_80b643661a7a9003)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_80b643661a7a9003)]
    fn native_80b643661a7a9003(input: support::Input) -> usize {
        let result = native_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_80b643661a7a9003"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_80b643661a7a9003(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_80B643661A7A9003,
        GROUP_NAME,
        "count_rust_0_2_d633_d822_80b643661a7a9003"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_80b643661a7a9003)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_80b643661a7a9003)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_80b643661a7a9003)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_80b643661a7a9003)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_80b643661a7a9003)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_80b643661a7a9003)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_80b643661a7a9003)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_80b643661a7a9003)]
    #[bench::space_run(args = (8usize), setup = setup_rust_80b643661a7a9003)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_80b643661a7a9003)]
    #[bench::alternating(args = (10usize), setup = setup_rust_80b643661a7a9003)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_80b643661a7a9003)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_80b643661a7a9003)]
    fn rust_80b643661a7a9003(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_80b643661a7a9003"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_80b643661a7a9003(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_80B643661A7A9003,
        GROUP_NAME,
        "count_rust_0_2_d633_d822_80b643661a7a9003"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_80b643661a7a9003)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_80b643661a7a9003)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_80b643661a7a9003)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_80b643661a7a9003)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_80b643661a7a9003)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_80b643661a7a9003)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_80b643661a7a9003)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_80b643661a7a9003)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_80b643661a7a9003)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_80b643661a7a9003)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_80b643661a7a9003)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_80b643661a7a9003)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_80b643661a7a9003)]
    fn reference_80b643661a7a9003(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_80b643661a7a9003"
        );
        std::hint::black_box(result)
    }
    fn setup_native_02b3c0eb6d8bab52(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_02B3C0EB6D8BAB52,
        GROUP_NAME,
        "count_pcre_0_2_m1052_m806_02b3c0eb6d8bab52"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_02b3c0eb6d8bab52)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_02b3c0eb6d8bab52)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_02b3c0eb6d8bab52)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_02b3c0eb6d8bab52)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_02b3c0eb6d8bab52)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_02b3c0eb6d8bab52)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_02b3c0eb6d8bab52)]
    #[bench::zero_run(args = (7usize), setup = setup_native_02b3c0eb6d8bab52)]
    #[bench::space_run(args = (8usize), setup = setup_native_02b3c0eb6d8bab52)]
    #[bench::newline_run(args = (9usize), setup = setup_native_02b3c0eb6d8bab52)]
    #[bench::alternating(args = (10usize), setup = setup_native_02b3c0eb6d8bab52)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_02b3c0eb6d8bab52)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_02b3c0eb6d8bab52)]
    fn native_02b3c0eb6d8bab52(input: support::Input) -> usize {
        let result = native_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_02b3c0eb6d8bab52"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_02b3c0eb6d8bab52(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_02B3C0EB6D8BAB52,
        GROUP_NAME,
        "count_rust_0_2_m1052_m806_02b3c0eb6d8bab52"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_02b3c0eb6d8bab52)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_02b3c0eb6d8bab52)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_02b3c0eb6d8bab52)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_02b3c0eb6d8bab52)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_02b3c0eb6d8bab52)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_02b3c0eb6d8bab52)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_02b3c0eb6d8bab52)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_02b3c0eb6d8bab52)]
    #[bench::space_run(args = (8usize), setup = setup_rust_02b3c0eb6d8bab52)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_02b3c0eb6d8bab52)]
    #[bench::alternating(args = (10usize), setup = setup_rust_02b3c0eb6d8bab52)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_02b3c0eb6d8bab52)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_02b3c0eb6d8bab52)]
    fn rust_02b3c0eb6d8bab52(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_02b3c0eb6d8bab52"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_02b3c0eb6d8bab52(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_02B3C0EB6D8BAB52,
        GROUP_NAME,
        "count_rust_0_2_m1052_m806_02b3c0eb6d8bab52"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_02b3c0eb6d8bab52)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_02b3c0eb6d8bab52)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_02b3c0eb6d8bab52)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_02b3c0eb6d8bab52)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_02b3c0eb6d8bab52)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_02b3c0eb6d8bab52)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_02b3c0eb6d8bab52)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_02b3c0eb6d8bab52)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_02b3c0eb6d8bab52)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_02b3c0eb6d8bab52)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_02b3c0eb6d8bab52)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_02b3c0eb6d8bab52)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_02b3c0eb6d8bab52)]
    fn reference_02b3c0eb6d8bab52(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_02b3c0eb6d8bab52"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ede609fb79f02fee(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_EDE609FB79F02FEE,
        GROUP_NAME,
        "count_pcre_0_2_hd1903_gm1917_ede609fb79f02fee"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ede609fb79f02fee)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ede609fb79f02fee)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ede609fb79f02fee)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ede609fb79f02fee)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ede609fb79f02fee)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ede609fb79f02fee)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ede609fb79f02fee)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ede609fb79f02fee)]
    #[bench::space_run(args = (8usize), setup = setup_native_ede609fb79f02fee)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ede609fb79f02fee)]
    #[bench::alternating(args = (10usize), setup = setup_native_ede609fb79f02fee)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ede609fb79f02fee)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ede609fb79f02fee)]
    fn native_ede609fb79f02fee(input: support::Input) -> usize {
        let result = native_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ede609fb79f02fee"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ede609fb79f02fee(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_EDE609FB79F02FEE,
        GROUP_NAME,
        "count_rust_0_2_hd1903_gm1917_ede609fb79f02fee"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ede609fb79f02fee)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ede609fb79f02fee)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ede609fb79f02fee)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ede609fb79f02fee)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ede609fb79f02fee)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ede609fb79f02fee)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ede609fb79f02fee)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ede609fb79f02fee)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ede609fb79f02fee)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ede609fb79f02fee)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ede609fb79f02fee)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ede609fb79f02fee)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ede609fb79f02fee)]
    fn rust_ede609fb79f02fee(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ede609fb79f02fee"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ede609fb79f02fee(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_EDE609FB79F02FEE,
        GROUP_NAME,
        "count_rust_0_2_hd1903_gm1917_ede609fb79f02fee"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ede609fb79f02fee)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ede609fb79f02fee)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ede609fb79f02fee)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ede609fb79f02fee)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ede609fb79f02fee)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ede609fb79f02fee)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ede609fb79f02fee)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ede609fb79f02fee)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ede609fb79f02fee)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ede609fb79f02fee)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ede609fb79f02fee)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ede609fb79f02fee)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ede609fb79f02fee)]
    fn reference_ede609fb79f02fee(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ede609fb79f02fee"
        );
        std::hint::black_box(result)
    }
    fn setup_native_59f88b4a1dffd36e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_59F88B4A1DFFD36E,
        GROUP_NAME,
        "count_pcre_0_2_cfw_kyros_59f88b4a1dffd36e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_59f88b4a1dffd36e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_59f88b4a1dffd36e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_59f88b4a1dffd36e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_59f88b4a1dffd36e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_59f88b4a1dffd36e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_59f88b4a1dffd36e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_59f88b4a1dffd36e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_59f88b4a1dffd36e)]
    #[bench::space_run(args = (8usize), setup = setup_native_59f88b4a1dffd36e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_59f88b4a1dffd36e)]
    #[bench::alternating(args = (10usize), setup = setup_native_59f88b4a1dffd36e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_59f88b4a1dffd36e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_59f88b4a1dffd36e)]
    fn native_59f88b4a1dffd36e(input: support::Input) -> usize {
        let result = native_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_59f88b4a1dffd36e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_59f88b4a1dffd36e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_59F88B4A1DFFD36E,
        GROUP_NAME,
        "count_rust_0_2_cfw_kyros_59f88b4a1dffd36e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_59f88b4a1dffd36e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_59f88b4a1dffd36e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_59f88b4a1dffd36e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_59f88b4a1dffd36e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_59f88b4a1dffd36e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_59f88b4a1dffd36e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_59f88b4a1dffd36e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_59f88b4a1dffd36e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_59f88b4a1dffd36e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_59f88b4a1dffd36e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_59f88b4a1dffd36e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_59f88b4a1dffd36e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_59f88b4a1dffd36e)]
    fn rust_59f88b4a1dffd36e(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_59f88b4a1dffd36e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_59f88b4a1dffd36e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_59F88B4A1DFFD36E,
        GROUP_NAME,
        "count_rust_0_2_cfw_kyros_59f88b4a1dffd36e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_59f88b4a1dffd36e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_59f88b4a1dffd36e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_59f88b4a1dffd36e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_59f88b4a1dffd36e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_59f88b4a1dffd36e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_59f88b4a1dffd36e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_59f88b4a1dffd36e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_59f88b4a1dffd36e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_59f88b4a1dffd36e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_59f88b4a1dffd36e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_59f88b4a1dffd36e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_59f88b4a1dffd36e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_59f88b4a1dffd36e)]
    fn reference_59f88b4a1dffd36e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_59f88b4a1dffd36e"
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
                criterion::BenchmarkId::new(RUST_09570BEE77AC1076.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_09570bee77ac1076(regime);
                    bencher.iter(|| rust_09570bee77ac1076(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_09570BEE77AC1076.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_09570bee77ac1076(regime);
                    bencher.iter(|| reference_09570bee77ac1076(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_5F79C69ECEE59665.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_5f79c69ecee59665(regime);
                    bencher.iter(|| native_5f79c69ecee59665(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5F79C69ECEE59665.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5f79c69ecee59665(regime);
                    bencher.iter(|| rust_5f79c69ecee59665(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5F79C69ECEE59665.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5f79c69ecee59665(regime);
                    bencher.iter(|| reference_5f79c69ecee59665(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A67210139B20E6CC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a67210139b20e6cc(regime);
                    bencher.iter(|| native_a67210139b20e6cc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A67210139B20E6CC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a67210139b20e6cc(regime);
                    bencher.iter(|| rust_a67210139b20e6cc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A67210139B20E6CC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a67210139b20e6cc(regime);
                    bencher.iter(|| reference_a67210139b20e6cc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_CE3832D0F7BF76C6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ce3832d0f7bf76c6(regime);
                    bencher.iter(|| native_ce3832d0f7bf76c6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CE3832D0F7BF76C6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ce3832d0f7bf76c6(regime);
                    bencher.iter(|| rust_ce3832d0f7bf76c6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CE3832D0F7BF76C6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ce3832d0f7bf76c6(regime);
                    bencher.iter(|| reference_ce3832d0f7bf76c6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_EE43464184F0AA8F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ee43464184f0aa8f(regime);
                    bencher.iter(|| native_ee43464184f0aa8f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_EE43464184F0AA8F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ee43464184f0aa8f(regime);
                    bencher.iter(|| rust_ee43464184f0aa8f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_EE43464184F0AA8F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ee43464184f0aa8f(regime);
                    bencher.iter(|| reference_ee43464184f0aa8f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_4130693F60694C8A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_4130693f60694c8a(regime);
                    bencher.iter(|| native_4130693f60694c8a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4130693F60694C8A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4130693f60694c8a(regime);
                    bencher.iter(|| rust_4130693f60694c8a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4130693F60694C8A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4130693f60694c8a(regime);
                    bencher.iter(|| reference_4130693f60694c8a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_866B4117B45943A6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_866b4117b45943a6(regime);
                    bencher.iter(|| rust_866b4117b45943a6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_866B4117B45943A6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_866b4117b45943a6(regime);
                    bencher.iter(|| reference_866b4117b45943a6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BEA8E89AC00B1FBE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_bea8e89ac00b1fbe(regime);
                    bencher.iter(|| rust_bea8e89ac00b1fbe(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BEA8E89AC00B1FBE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_bea8e89ac00b1fbe(regime);
                    bencher.iter(|| reference_bea8e89ac00b1fbe(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_FFC633F6023B23E7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ffc633f6023b23e7(regime);
                    bencher.iter(|| native_ffc633f6023b23e7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FFC633F6023B23E7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ffc633f6023b23e7(regime);
                    bencher.iter(|| rust_ffc633f6023b23e7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FFC633F6023B23E7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ffc633f6023b23e7(regime);
                    bencher.iter(|| reference_ffc633f6023b23e7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0FA134A43DEBA7D6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0fa134a43deba7d6(regime);
                    bencher.iter(|| rust_0fa134a43deba7d6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0FA134A43DEBA7D6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0fa134a43deba7d6(regime);
                    bencher.iter(|| reference_0fa134a43deba7d6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5A424DE0686B1542.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5a424de0686b1542(regime);
                    bencher.iter(|| rust_5a424de0686b1542(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5A424DE0686B1542.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5a424de0686b1542(regime);
                    bencher.iter(|| reference_5a424de0686b1542(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8B939D6DEEB61E6D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8b939d6deeb61e6d(regime);
                    bencher.iter(|| rust_8b939d6deeb61e6d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8B939D6DEEB61E6D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8b939d6deeb61e6d(regime);
                    bencher.iter(|| reference_8b939d6deeb61e6d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A8446FDC7C3EF7AF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a8446fdc7c3ef7af(regime);
                    bencher.iter(|| rust_a8446fdc7c3ef7af(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A8446FDC7C3EF7AF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a8446fdc7c3ef7af(regime);
                    bencher.iter(|| reference_a8446fdc7c3ef7af(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F0A67ADBC020495D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f0a67adbc020495d(regime);
                    bencher.iter(|| native_f0a67adbc020495d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F0A67ADBC020495D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f0a67adbc020495d(regime);
                    bencher.iter(|| rust_f0a67adbc020495d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F0A67ADBC020495D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f0a67adbc020495d(regime);
                    bencher.iter(|| reference_f0a67adbc020495d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_39C4949CED9C3DFF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_39c4949ced9c3dff(regime);
                    bencher.iter(|| rust_39c4949ced9c3dff(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_39C4949CED9C3DFF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_39c4949ced9c3dff(regime);
                    bencher.iter(|| reference_39c4949ced9c3dff(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_92942639207A1BB9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_92942639207a1bb9(regime);
                    bencher.iter(|| rust_92942639207a1bb9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_92942639207A1BB9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_92942639207a1bb9(regime);
                    bencher.iter(|| reference_92942639207a1bb9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B9ED7C7B29D75555.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b9ed7c7b29d75555(regime);
                    bencher.iter(|| native_b9ed7c7b29d75555(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B9ED7C7B29D75555.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b9ed7c7b29d75555(regime);
                    bencher.iter(|| rust_b9ed7c7b29d75555(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B9ED7C7B29D75555.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b9ed7c7b29d75555(regime);
                    bencher.iter(|| reference_b9ed7c7b29d75555(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_EA9D9E3BD9E4A2C2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ea9d9e3bd9e4a2c2(regime);
                    bencher.iter(|| native_ea9d9e3bd9e4a2c2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_EA9D9E3BD9E4A2C2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ea9d9e3bd9e4a2c2(regime);
                    bencher.iter(|| rust_ea9d9e3bd9e4a2c2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_EA9D9E3BD9E4A2C2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ea9d9e3bd9e4a2c2(regime);
                    bencher.iter(|| reference_ea9d9e3bd9e4a2c2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C847B9F242B5214B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c847b9f242b5214b(regime);
                    bencher.iter(|| native_c847b9f242b5214b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C847B9F242B5214B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c847b9f242b5214b(regime);
                    bencher.iter(|| rust_c847b9f242b5214b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C847B9F242B5214B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c847b9f242b5214b(regime);
                    bencher.iter(|| reference_c847b9f242b5214b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_9336BCB602FF8EB3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_9336bcb602ff8eb3(regime);
                    bencher.iter(|| native_9336bcb602ff8eb3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9336BCB602FF8EB3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9336bcb602ff8eb3(regime);
                    bencher.iter(|| rust_9336bcb602ff8eb3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9336BCB602FF8EB3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9336bcb602ff8eb3(regime);
                    bencher.iter(|| reference_9336bcb602ff8eb3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_01E93B93555B7BBA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_01e93b93555b7bba(regime);
                    bencher.iter(|| native_01e93b93555b7bba(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_01E93B93555B7BBA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_01e93b93555b7bba(regime);
                    bencher.iter(|| rust_01e93b93555b7bba(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_01E93B93555B7BBA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_01e93b93555b7bba(regime);
                    bencher.iter(|| reference_01e93b93555b7bba(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_7CE8BF29349DED84.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_7ce8bf29349ded84(regime);
                    bencher.iter(|| native_7ce8bf29349ded84(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7CE8BF29349DED84.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7ce8bf29349ded84(regime);
                    bencher.iter(|| rust_7ce8bf29349ded84(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7CE8BF29349DED84.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7ce8bf29349ded84(regime);
                    bencher.iter(|| reference_7ce8bf29349ded84(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_0D01B134809044D6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_0d01b134809044d6(regime);
                    bencher.iter(|| native_0d01b134809044d6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0D01B134809044D6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0d01b134809044d6(regime);
                    bencher.iter(|| rust_0d01b134809044d6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0D01B134809044D6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0d01b134809044d6(regime);
                    bencher.iter(|| reference_0d01b134809044d6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_4C2AF459178F9A41.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_4c2af459178f9a41(regime);
                    bencher.iter(|| native_4c2af459178f9a41(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4C2AF459178F9A41.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4c2af459178f9a41(regime);
                    bencher.iter(|| rust_4c2af459178f9a41(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4C2AF459178F9A41.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4c2af459178f9a41(regime);
                    bencher.iter(|| reference_4c2af459178f9a41(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_AF7A8D7C7BCF3F36.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_af7a8d7c7bcf3f36(regime);
                    bencher.iter(|| native_af7a8d7c7bcf3f36(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_AF7A8D7C7BCF3F36.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_af7a8d7c7bcf3f36(regime);
                    bencher.iter(|| rust_af7a8d7c7bcf3f36(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_AF7A8D7C7BCF3F36.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_af7a8d7c7bcf3f36(regime);
                    bencher.iter(|| reference_af7a8d7c7bcf3f36(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_43DAB7629FF8C630.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_43dab7629ff8c630(regime);
                    bencher.iter(|| native_43dab7629ff8c630(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_43DAB7629FF8C630.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_43dab7629ff8c630(regime);
                    bencher.iter(|| rust_43dab7629ff8c630(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_43DAB7629FF8C630.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_43dab7629ff8c630(regime);
                    bencher.iter(|| reference_43dab7629ff8c630(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_DFDD88BA6C57B931.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_dfdd88ba6c57b931(regime);
                    bencher.iter(|| native_dfdd88ba6c57b931(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DFDD88BA6C57B931.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_dfdd88ba6c57b931(regime);
                    bencher.iter(|| rust_dfdd88ba6c57b931(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DFDD88BA6C57B931.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_dfdd88ba6c57b931(regime);
                    bencher.iter(|| reference_dfdd88ba6c57b931(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E060E603252457FD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e060e603252457fd(regime);
                    bencher.iter(|| native_e060e603252457fd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E060E603252457FD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e060e603252457fd(regime);
                    bencher.iter(|| rust_e060e603252457fd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E060E603252457FD.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e060e603252457fd(regime);
                    bencher.iter(|| reference_e060e603252457fd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_80B643661A7A9003.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_80b643661a7a9003(regime);
                    bencher.iter(|| native_80b643661a7a9003(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_80B643661A7A9003.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_80b643661a7a9003(regime);
                    bencher.iter(|| rust_80b643661a7a9003(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_80B643661A7A9003.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_80b643661a7a9003(regime);
                    bencher.iter(|| reference_80b643661a7a9003(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_02B3C0EB6D8BAB52.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_02b3c0eb6d8bab52(regime);
                    bencher.iter(|| native_02b3c0eb6d8bab52(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_02B3C0EB6D8BAB52.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_02b3c0eb6d8bab52(regime);
                    bencher.iter(|| rust_02b3c0eb6d8bab52(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_02B3C0EB6D8BAB52.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_02b3c0eb6d8bab52(regime);
                    bencher.iter(|| reference_02b3c0eb6d8bab52(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_EDE609FB79F02FEE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ede609fb79f02fee(regime);
                    bencher.iter(|| native_ede609fb79f02fee(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_EDE609FB79F02FEE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ede609fb79f02fee(regime);
                    bencher.iter(|| rust_ede609fb79f02fee(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_EDE609FB79F02FEE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ede609fb79f02fee(regime);
                    bencher.iter(|| reference_ede609fb79f02fee(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_59F88B4A1DFFD36E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_59f88b4a1dffd36e(regime);
                    bencher.iter(|| native_59f88b4a1dffd36e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_59F88B4A1DFFD36E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_59f88b4a1dffd36e(regime);
                    bencher.iter(|| rust_59f88b4a1dffd36e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_59F88B4A1DFFD36E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_59f88b4a1dffd36e(regime);
                    bencher.iter(|| reference_59f88b4a1dffd36e(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [RUST_09570BEE77AC1076 , REFERENCE_09570BEE77AC1076 , NATIVE_5F79C69ECEE59665 , RUST_5F79C69ECEE59665 , REFERENCE_5F79C69ECEE59665 , NATIVE_A67210139B20E6CC , RUST_A67210139B20E6CC , REFERENCE_A67210139B20E6CC , NATIVE_CE3832D0F7BF76C6 , RUST_CE3832D0F7BF76C6 , REFERENCE_CE3832D0F7BF76C6 , NATIVE_EE43464184F0AA8F , RUST_EE43464184F0AA8F , REFERENCE_EE43464184F0AA8F , NATIVE_4130693F60694C8A , RUST_4130693F60694C8A , REFERENCE_4130693F60694C8A , RUST_866B4117B45943A6 , REFERENCE_866B4117B45943A6 , RUST_BEA8E89AC00B1FBE , REFERENCE_BEA8E89AC00B1FBE , NATIVE_FFC633F6023B23E7 , RUST_FFC633F6023B23E7 , REFERENCE_FFC633F6023B23E7 , RUST_0FA134A43DEBA7D6 , REFERENCE_0FA134A43DEBA7D6 , RUST_5A424DE0686B1542 , REFERENCE_5A424DE0686B1542 , RUST_8B939D6DEEB61E6D , REFERENCE_8B939D6DEEB61E6D , RUST_A8446FDC7C3EF7AF , REFERENCE_A8446FDC7C3EF7AF , NATIVE_F0A67ADBC020495D , RUST_F0A67ADBC020495D , REFERENCE_F0A67ADBC020495D , RUST_39C4949CED9C3DFF , REFERENCE_39C4949CED9C3DFF , RUST_92942639207A1BB9 , REFERENCE_92942639207A1BB9 , NATIVE_B9ED7C7B29D75555 , RUST_B9ED7C7B29D75555 , REFERENCE_B9ED7C7B29D75555 , NATIVE_EA9D9E3BD9E4A2C2 , RUST_EA9D9E3BD9E4A2C2 , REFERENCE_EA9D9E3BD9E4A2C2 , NATIVE_C847B9F242B5214B , RUST_C847B9F242B5214B , REFERENCE_C847B9F242B5214B , NATIVE_9336BCB602FF8EB3 , RUST_9336BCB602FF8EB3 , REFERENCE_9336BCB602FF8EB3 , NATIVE_01E93B93555B7BBA , RUST_01E93B93555B7BBA , REFERENCE_01E93B93555B7BBA , NATIVE_7CE8BF29349DED84 , RUST_7CE8BF29349DED84 , REFERENCE_7CE8BF29349DED84 , NATIVE_0D01B134809044D6 , RUST_0D01B134809044D6 , REFERENCE_0D01B134809044D6 , NATIVE_4C2AF459178F9A41 , RUST_4C2AF459178F9A41 , REFERENCE_4C2AF459178F9A41 , NATIVE_AF7A8D7C7BCF3F36 , RUST_AF7A8D7C7BCF3F36 , REFERENCE_AF7A8D7C7BCF3F36 , NATIVE_43DAB7629FF8C630 , RUST_43DAB7629FF8C630 , REFERENCE_43DAB7629FF8C630 , NATIVE_DFDD88BA6C57B931 , RUST_DFDD88BA6C57B931 , REFERENCE_DFDD88BA6C57B931 , NATIVE_E060E603252457FD , RUST_E060E603252457FD , REFERENCE_E060E603252457FD , NATIVE_80B643661A7A9003 , RUST_80B643661A7A9003 , REFERENCE_80B643661A7A9003 , NATIVE_02B3C0EB6D8BAB52 , RUST_02B3C0EB6D8BAB52 , REFERENCE_02B3C0EB6D8BAB52 , NATIVE_EDE609FB79F02FEE , RUST_EDE609FB79F02FEE , REFERENCE_EDE609FB79F02FEE , NATIVE_59F88B4A1DFFD36E , RUST_59F88B4A1DFFD36E , REFERENCE_59F88B4A1DFFD36E] , } , } ,);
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
