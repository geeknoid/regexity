//! Count workloads for related pcre expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_pcre_alternation_unicode_016";
regexity::regex!(
    Native0,
    "; {0,2}(LG[ \\-]|LG)([^;/]{1,100})[;/]? Build",
    dialect = Pcre
);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(
    Rust0,
    "; {0,2}(LG[ \\-]|LG)([^;/]{1,100})[;/]? Build",
    dialect = Rust
);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(
    Native1,
    "; {0,2}(E[34][0-9]{2}|LS[6-8][0-9]{2}|VS[6-9][0-9]+[^;/]{1,30}|Nexus 4|Nexus 5X?|GT540f?|Optimus (?:2X|G|4X HD)|OptimusX4HD) {0,2}(?:Build|;)",
    dialect = Pcre
);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(
    Rust1,
    "; {0,2}(E[34][0-9]{2}|LS[6-8][0-9]{2}|VS[6-9][0-9]+[^;/]{1,30}|Nexus 4|Nexus 5X?|GT540f?|Optimus (?:2X|G|4X HD)|OptimusX4HD) {0,2}(?:Build|;)",
    dialect = Rust
);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(
    Native2,
    "; {0,2}(iP[789]\\d{2}(?:-3G)?|IP10\\d{2}(?:-8GB)?)(?: Build|\\) AppleWebKit)",
    dialect = Pcre
);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(
    Rust2,
    "; {0,2}(iP[789]\\d{2}(?:-3G)?|IP10\\d{2}(?:-8GB)?)(?: Build|\\) AppleWebKit)",
    dialect = Rust
);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(
    Native3,
    "; {0,2}(Z1[1235]0|E320[^/]{0,10}|S500|S510|Liquid[^;/]{0,30}|Iconia A\\d+)(?: Build|\\) AppleWebKit)",
    dialect = Pcre
);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(
    Rust3,
    "; {0,2}(Z1[1235]0|E320[^/]{0,10}|S500|S510|Liquid[^;/]{0,30}|Iconia A\\d+)(?: Build|\\) AppleWebKit)",
    dialect = Rust
);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(
    Native4,
    "; {0,2}(EG\\d{2,}|HS-[^;/]{1,100}|MIRA[^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
    dialect = Pcre
);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(
    Rust4,
    "; {0,2}(EG\\d{2,}|HS-[^;/]{1,100}|MIRA[^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
    dialect = Rust
);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(
    Native5,
    "; {0,2}(TPC-\\d+|JAY-TECH)(?: Build|\\) AppleWebKit)",
    dialect = Pcre
);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(
    Rust5,
    "; {0,2}(TPC-\\d+|JAY-TECH)(?: Build|\\) AppleWebKit)",
    dialect = Rust
);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(
    Native6,
    "; {0,2}(TM-MID\\d+[^;/]{1,50}|TOUCHMATE|MID-750)(?: Build|\\) AppleWebKit)",
    dialect = Pcre
);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(
    Rust6,
    "; {0,2}(TM-MID\\d+[^;/]{1,50}|TOUCHMATE|MID-750)(?: Build|\\) AppleWebKit)",
    dialect = Rust
);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(
    Native7,
    "; {0,2}(NXM\\d+[A-Za-z0-9_]{0,50}|Next\\d[A-Za-z0-9_ \\-]{0,50}|NEXT\\d[A-Za-z0-9_ \\-]{0,50}|Nextbook [A-Za-z0-9_ ]{0,50}|DATAM803HC|M805)(?: Build|[\\);])",
    dialect = Pcre
);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(
    Rust7,
    "; {0,2}(NXM\\d+[A-Za-z0-9_]{0,50}|Next\\d[A-Za-z0-9_ \\-]{0,50}|NEXT\\d[A-Za-z0-9_ \\-]{0,50}|Nextbook [A-Za-z0-9_ ]{0,50}|DATAM803HC|M805)(?: Build|[\\);])",
    dialect = Rust
);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(
    Native8,
    "; {0,2}(GN\\d+[A-Z]?|INFINITY_PASSION|Ctrl_V1)(?: Build|\\) AppleWebKit)",
    dialect = Pcre
);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(
    Rust8,
    "; {0,2}(GN\\d+[A-Z]?|INFINITY_PASSION|Ctrl_V1)(?: Build|\\) AppleWebKit)",
    dialect = Rust
);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(
    Native9,
    "; {0,2}(NT-\\d+[^ ;/]{0,50}|Net[Tt]AB [^;/]{1,50}|Mercury [A-Z]{1,50}|iconBIT)(?: S/N:[^;/]{1,50}|)(?: Build|\\) AppleWebKit)",
    dialect = Pcre
);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(
    Rust9,
    "; {0,2}(NT-\\d+[^ ;/]{0,50}|Net[Tt]AB [^;/]{1,50}|Mercury [A-Z]{1,50}|iconBIT)(?: S/N:[^;/]{1,50}|)(?: Build|\\) AppleWebKit)",
    dialect = Rust
);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(
    Native10,
    "; {0,2}(AT[0-9]{2,3}(?:\\-A|LE\\-A|PE\\-A|SE|a|)|AT7-A|AT1S0|Hikari-iFrame/WDPF-[^;/]{1,100}|THRiVE|Thrive)(?: Build|\\) AppleWebKit)",
    dialect = Pcre
);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(
    Rust10,
    "; {0,2}(AT[0-9]{2,3}(?:\\-A|LE\\-A|PE\\-A|SE|a|)|AT7-A|AT1S0|Hikari-iFrame/WDPF-[^;/]{1,100}|THRiVE|Thrive)(?: Build|\\) AppleWebKit)",
    dialect = Rust
);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(
    Native11,
    "; {0,2}(A\\d{2}|A[12]\\d{2}|A90S|A110Q) Build",
    dialect = Pcre
);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(
    Rust11,
    "; {0,2}(A\\d{2}|A[12]\\d{2}|A90S|A110Q) Build",
    dialect = Rust
);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(
    Native12,
    "; {0,2}(JY-[^;/]{1,100}|G[234]S?)(?: Build|\\) AppleWebKit)",
    dialect = Pcre
);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(
    Rust12,
    "; {0,2}(JY-[^;/]{1,100}|G[234]S?)(?: Build|\\) AppleWebKit)",
    dialect = Rust
);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(
    Native13,
    "; {0,2}(SGP\\d{3}|SGPT\\d{2})(?: Build|\\) AppleWebKit)",
    dialect = Pcre
);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(
    Rust13,
    "; {0,2}(SGP\\d{3}|SGPT\\d{2})(?: Build|\\) AppleWebKit)",
    dialect = Rust
);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(
    Native14,
    "; {0,2}(CPH\\d{1,4}|RMX\\d{1,4}|P[A-Z]{3}\\d{2})(?: Build|\\) AppleWebKit)",
    dialect = Pcre
);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(
    Rust14,
    "; {0,2}(CPH\\d{1,4}|RMX\\d{1,4}|P[A-Z]{3}\\d{2})(?: Build|\\) AppleWebKit)",
    dialect = Rust
);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(
    Native15,
    "; {0,2}(M-MP[^;/]{1,30}|SmartPad ?\\d{2,}[^;/]{1,30}?)(?: Build|\\) AppleWebKit)",
    dialect = Pcre
);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(
    Rust15,
    "; {0,2}(M-MP[^;/]{1,30}|SmartPad ?\\d{2,}[^;/]{1,30}?)(?: Build|\\) AppleWebKit)",
    dialect = Rust
);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(
    Native16,
    "; {0,2}(M-PP[^;/]{1,30}|PhonePad ?\\d{2,}[^;/]{1,30}?)(?: Build|\\) AppleWebKit)",
    dialect = Pcre
);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(
    Rust16,
    "; {0,2}(M-PP[^;/]{1,30}|PhonePad ?\\d{2,}[^;/]{1,30}?)(?: Build|\\) AppleWebKit)",
    dialect = Rust
);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(
    Native17,
    "; {0,2}(MediaPad[^;]{1,200}|SpringBoard) Build/Huawei",
    dialect = Pcre
);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(
    Rust17,
    "; {0,2}(MediaPad[^;]{1,200}|SpringBoard) Build/Huawei",
    dialect = Rust
);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(
    Native18,
    "; {0,2}(e\\d{4}[a-z]?_?v\\d+|v89_[^;/]{1,100})[^;/]{1,30} Build/",
    dialect = Pcre
);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(
    Rust18,
    "; {0,2}(e\\d{4}[a-z]?_?v\\d+|v89_[^;/]{1,100})[^;/]{1,30} Build/",
    dialect = Rust
);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(
    Native19,
    "; {0,2}(MZ\\d{3}\\+?|MZ\\d{3} 4G|Xoom|XOOM[^;/]*) Build",
    dialect = Pcre
);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(
    Rust19,
    "; {0,2}(MZ\\d{3}\\+?|MZ\\d{3} 4G|Xoom|XOOM[^;/]*) Build",
    dialect = Rust
);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(
    Native20,
    "; {0,2}(Droid[^;/]*|DROID[^;/]*|Milestone[^;/]*|Photon|Triumph|Devour|Titanium) Build",
    dialect = Pcre
);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(
    Rust20,
    "; {0,2}(Droid[^;/]*|DROID[^;/]*|Milestone[^;/]*|Photon|Triumph|Devour|Titanium) Build",
    dialect = Rust
);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(
    Native21,
    "; {0,2}(ALLVIEW[ _]?|Allview[ _]?)((?:Speed|SPEED).{0,200}?)(?: Build|\\) AppleWebKit)",
    dialect = Pcre
);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(
    Rust21,
    "; {0,2}(ALLVIEW[ _]?|Allview[ _]?)((?:Speed|SPEED).{0,200}?)(?: Build|\\) AppleWebKit)",
    dialect = Rust
);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(
    Native22,
    "; {0,2}(ALLVIEW[ _]?|Allview[ _]?)([^;/]*?)(?: Build|\\) AppleWebKit)",
    dialect = Pcre
);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(
    Rust22,
    "; {0,2}(ALLVIEW[ _]?|Allview[ _]?)([^;/]*?)(?: Build|\\) AppleWebKit)",
    dialect = Rust
);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(
    Native23,
    "; {0,2}(Moto[_ ]?|MOT\\-)([^;/]{1,100}) Build",
    dialect = Pcre
);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(
    Rust23,
    "; {0,2}(Moto[_ ]?|MOT\\-)([^;/]{1,100}) Build",
    dialect = Rust
);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(
    Native24,
    "; {0,2}(Nook ?|Barnes & Noble Nook |BN )([^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
    dialect = Pcre
);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(
    Rust24,
    "; {0,2}(Nook ?|Barnes & Noble Nook |BN )([^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
    dialect = Rust
);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(
    Native25,
    "; {0,2}(PAD ?[79]\\d+[^;/]{0,50}|TelePAD\\d+[^;/])(?: Build|\\) AppleWebKit)",
    dialect = Pcre
);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(
    Rust25,
    "; {0,2}(PAD ?[79]\\d+[^;/]{0,50}|TelePAD\\d+[^;/])(?: Build|\\) AppleWebKit)",
    dialect = Rust
);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(
    Native26,
    "; {0,2}(SH\\-?\\d\\d[^;/]{1,100}|SBM\\d[^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
    dialect = Pcre
);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(
    Rust26,
    "; {0,2}(SH\\-?\\d\\d[^;/]{1,100}|SBM\\d[^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
    dialect = Rust
);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(
    Native27,
    "; {0,2}(Find ?(?:5|7a)|R8[012]\\d{1,2}|T703\\d?|U70\\d{1,2}T?|X90\\d{1,2}|[AFR]\\d{1,2}[a-z]{1,2})(?: Build|\\) AppleWebKit)",
    dialect = Pcre
);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(
    Rust27,
    "; {0,2}(Find ?(?:5|7a)|R8[012]\\d{1,2}|T703\\d?|U70\\d{1,2}T?|X90\\d{1,2}|[AFR]\\d{1,2}[a-z]{1,2})(?: Build|\\) AppleWebKit)",
    dialect = Rust
);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(
    Native28,
    "; {0,2}(Behold ?(?:2|II)|YP\\-G[^;/]{1,100}|EK-GC100|SCL21|I9300) Build",
    dialect = Pcre
);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(
    Rust28,
    "; {0,2}(Behold ?(?:2|II)|YP\\-G[^;/]{1,100}|EK-GC100|SCL21|I9300) Build",
    dialect = Rust
);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(
    Native29,
    "; {0,2}(AN\\d[^;/]{1,100}|ARCHM\\d+)(?: Build|\\) AppleWebKit)",
    dialect = Pcre
);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(
    Rust29,
    "; {0,2}(AN\\d[^;/]{1,100}|ARCHM\\d+)(?: Build|\\) AppleWebKit)",
    dialect = Rust
);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(
    Native30,
    "; {0,2}(ME17\\d[^;/]*|ME3\\d{2}[^;/]{1,100}|K00[A-Z]|Nexus 10|Nexus 7(?: 2013|)|PadFone[^;/]*|Transformer[^;/]*|TF\\d{3}[^;/]*|eeepc)(?: Build|\\) AppleWebKit)",
    dialect = Pcre
);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(
    Rust30,
    "; {0,2}(ME17\\d[^;/]*|ME3\\d{2}[^;/]{1,100}|K00[A-Z]|Nexus 10|Nexus 7(?: 2013|)|PadFone[^;/]*|Transformer[^;/]*|TF\\d{3}[^;/]*|eeepc)(?: Build|\\) AppleWebKit)",
    dialect = Rust
);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(
    Native31,
    "; {0,2}(C(?:1[0-9]|2[0-9]|53|55|6[0-9])[0-9]{2}|D[25]\\d{3}|D6[56]\\d{2})(?: Build|\\) AppleWebKit)",
    dialect = Pcre
);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(
    Rust31,
    "; {0,2}(C(?:1[0-9]|2[0-9]|53|55|6[0-9])[0-9]{2}|D[25]\\d{3}|D6[56]\\d{2})(?: Build|\\) AppleWebKit)",
    dialect = Rust
);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 3984usize,
        id: "e03fb235a3126afc",
        pattern: "; {0,2}(LG[ \\-]|LG)([^;/]{1,100})[;/]? Build",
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
        index: 3918usize,
        id: "43faa9fc3df0be5c",
        pattern: "; {0,2}(E[34][0-9]{2}|LS[6-8][0-9]{2}|VS[6-9][0-9]+[^;/]{1,30}|Nexus 4|Nexus 5X?|GT540f?|Optimus (?:2X|G|4X HD)|OptimusX4HD) {0,2}(?:Build|;)",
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
        index: 4139usize,
        id: "f1cb1a2e0667ec22",
        pattern: "; {0,2}(iP[789]\\d{2}(?:-3G)?|IP10\\d{2}(?:-8GB)?)(?: Build|\\) AppleWebKit)",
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
        index: 4111usize,
        id: "0f54968b667fa109",
        pattern: "; {0,2}(Z1[1235]0|E320[^/]{0,10}|S500|S510|Liquid[^;/]{0,30}|Iconia A\\d+)(?: Build|\\) AppleWebKit)",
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
        index: 3917usize,
        id: "3240eeb97ca01648",
        pattern: "; {0,2}(EG\\d{2,}|HS-[^;/]{1,100}|MIRA[^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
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
        index: 4093usize,
        id: "86ab5546bb918976",
        pattern: "; {0,2}(TPC-\\d+|JAY-TECH)(?: Build|\\) AppleWebKit)",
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
        index: 4089usize,
        id: "32bf21ea7d0600b2",
        pattern: "; {0,2}(TM-MID\\d+[^;/]{1,50}|TOUCHMATE|MID-750)(?: Build|\\) AppleWebKit)",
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
        index: 4020usize,
        id: "c167c8d68afd4c8e",
        pattern: "; {0,2}(NXM\\d+[A-Za-z0-9_]{0,50}|Next\\d[A-Za-z0-9_ \\-]{0,50}|NEXT\\d[A-Za-z0-9_ \\-]{0,50}|Nextbook [A-Za-z0-9_ ]{0,50}|DATAM803HC|M805)(?: Build|[\\);])",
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
        index: 3929usize,
        id: "fc1258cc0e5af960",
        pattern: "; {0,2}(GN\\d+[A-Z]?|INFINITY_PASSION|Ctrl_V1)(?: Build|\\) AppleWebKit)",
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
        index: 4018usize,
        id: "41f92ded9be80f0e",
        pattern: "; {0,2}(NT-\\d+[^ ;/]{0,50}|Net[Tt]AB [^;/]{1,50}|Mercury [A-Z]{1,50}|iconBIT)(?: S/N:[^;/]{1,50}|)(?: Build|\\) AppleWebKit)",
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
        index: 3886usize,
        id: "6dd33ad6e3447476",
        pattern: "; {0,2}(AT[0-9]{2,3}(?:\\-A|LE\\-A|PE\\-A|SE|a|)|AT7-A|AT1S0|Hikari-iFrame/WDPF-[^;/]{1,100}|THRiVE|Thrive)(?: Build|\\) AppleWebKit)",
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
        index: 3889usize,
        id: "cd6ec4b6ff07b557",
        pattern: "; {0,2}(A\\d{2}|A[12]\\d{2}|A90S|A110Q) Build",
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
        index: 3981usize,
        id: "a39d96baed9a21c2",
        pattern: "; {0,2}(JY-[^;/]{1,100}|G[234]S?)(?: Build|\\) AppleWebKit)",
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
        index: 4053usize,
        id: "45937173d72c7aa3",
        pattern: "; {0,2}(SGP\\d{3}|SGPT\\d{2})(?: Build|\\) AppleWebKit)",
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
        index: 3904usize,
        id: "7a7d9bfc9c336371",
        pattern: "; {0,2}(CPH\\d{1,4}|RMX\\d{1,4}|P[A-Z]{3}\\d{2})(?: Build|\\) AppleWebKit)",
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
        index: 3987usize,
        id: "80b0e190ab6e1b35",
        pattern: "; {0,2}(M-MP[^;/]{1,30}|SmartPad ?\\d{2,}[^;/]{1,30}?)(?: Build|\\) AppleWebKit)",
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
        index: 3988usize,
        id: "f90dbff5fdc69257",
        pattern: "; {0,2}(M-PP[^;/]{1,30}|PhonePad ?\\d{2,}[^;/]{1,30}?)(?: Build|\\) AppleWebKit)",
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
        index: 4007usize,
        id: "0738842c3caa7bb5",
        pattern: "; {0,2}(MediaPad[^;]{1,200}|SpringBoard) Build/Huawei",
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
        index: 4136usize,
        id: "ebd54ba79d4f3ddf",
        pattern: "; {0,2}(e\\d{4}[a-z]?_?v\\d+|v89_[^;/]{1,100})[^;/]{1,30} Build/",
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
        index: 4005usize,
        id: "07cbd7eb5235c306",
        pattern: "; {0,2}(MZ\\d{3}\\+?|MZ\\d{3} 4G|Xoom|XOOM[^;/]*) Build",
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
        index: 3914usize,
        id: "5cf3ac4d45c5f36e",
        pattern: "; {0,2}(Droid[^;/]*|DROID[^;/]*|Milestone[^;/]*|Photon|Triumph|Devour|Titanium) Build",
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
        index: 3879usize,
        id: "aa39d23cbb3abfce",
        pattern: "; {0,2}(ALLVIEW[ _]?|Allview[ _]?)((?:Speed|SPEED).{0,200}?)(?: Build|\\) AppleWebKit)",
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
        index: 3880usize,
        id: "e5de2d7729bace30",
        pattern: "; {0,2}(ALLVIEW[ _]?|Allview[ _]?)([^;/]*?)(?: Build|\\) AppleWebKit)",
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
        index: 4010usize,
        id: "3ae909316defc5b0",
        pattern: "; {0,2}(Moto[_ ]?|MOT\\-)([^;/]{1,100}) Build",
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
        index: 4023usize,
        id: "6134bf9a2bfbab44",
        pattern: "; {0,2}(Nook ?|Barnes & Noble Nook |BN )([^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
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
        index: 4029usize,
        id: "ffa3bc61528f41d0",
        pattern: "; {0,2}(PAD ?[79]\\d+[^;/]{0,50}|TelePAD\\d+[^;/])(?: Build|\\) AppleWebKit)",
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
        index: 4055usize,
        id: "713508701d72a4d8",
        pattern: "; {0,2}(SH\\-?\\d\\d[^;/]{1,100}|SBM\\d[^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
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
        index: 3924usize,
        id: "b17537657a685887",
        pattern: "; {0,2}(Find ?(?:5|7a)|R8[012]\\d{1,2}|T703\\d?|U70\\d{1,2}T?|X90\\d{1,2}|[AFR]\\d{1,2}[a-z]{1,2})(?: Build|\\) AppleWebKit)",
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
        index: 3897usize,
        id: "4fd5ed55fbda8cc3",
        pattern: "; {0,2}(Behold ?(?:2|II)|YP\\-G[^;/]{1,100}|EK-GC100|SCL21|I9300) Build",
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
        index: 3883usize,
        id: "bce82a504d6d576b",
        pattern: "; {0,2}(AN\\d[^;/]{1,100}|ARCHM\\d+)(?: Build|\\) AppleWebKit)",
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
        index: 3994usize,
        id: "dafe91bdf5faa509",
        pattern: "; {0,2}(ME17\\d[^;/]*|ME3\\d{2}[^;/]{1,100}|K00[A-Z]|Nexus 10|Nexus 7(?: 2013|)|PadFone[^;/]*|Transformer[^;/]*|TF\\d{3}[^;/]*|eeepc)(?: Build|\\) AppleWebKit)",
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
        index: 3902usize,
        id: "de2ce0f9ac8574fb",
        pattern: "; {0,2}(C(?:1[0-9]|2[0-9]|53|55|6[0-9])[0-9]{2}|D[25]\\d{3}|D6[56]\\d{2})(?: Build|\\) AppleWebKit)",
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
    fn setup_native_e03fb235a3126afc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E03FB235A3126AFC,
        GROUP_NAME,
        "count_pcre_0_2_lg_lg_e03fb235a3126afc"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e03fb235a3126afc)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e03fb235a3126afc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e03fb235a3126afc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e03fb235a3126afc)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e03fb235a3126afc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e03fb235a3126afc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e03fb235a3126afc)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e03fb235a3126afc)]
    #[bench::space_run(args = (8usize), setup = setup_native_e03fb235a3126afc)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e03fb235a3126afc)]
    #[bench::alternating(args = (10usize), setup = setup_native_e03fb235a3126afc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e03fb235a3126afc)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e03fb235a3126afc)]
    fn native_e03fb235a3126afc(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e03fb235a3126afc"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e03fb235a3126afc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E03FB235A3126AFC,
        GROUP_NAME,
        "count_rust_0_2_lg_lg_e03fb235a3126afc"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e03fb235a3126afc)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e03fb235a3126afc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e03fb235a3126afc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e03fb235a3126afc)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e03fb235a3126afc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e03fb235a3126afc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e03fb235a3126afc)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e03fb235a3126afc)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e03fb235a3126afc)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e03fb235a3126afc)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e03fb235a3126afc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e03fb235a3126afc)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e03fb235a3126afc)]
    fn rust_e03fb235a3126afc(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e03fb235a3126afc"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e03fb235a3126afc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E03FB235A3126AFC,
        GROUP_NAME,
        "count_rust_0_2_lg_lg_e03fb235a3126afc"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e03fb235a3126afc)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e03fb235a3126afc)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e03fb235a3126afc)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e03fb235a3126afc)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e03fb235a3126afc)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e03fb235a3126afc)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e03fb235a3126afc)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e03fb235a3126afc)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e03fb235a3126afc)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e03fb235a3126afc)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e03fb235a3126afc)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e03fb235a3126afc)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e03fb235a3126afc)]
    fn reference_e03fb235a3126afc(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e03fb235a3126afc"
        );
        std::hint::black_box(result)
    }
    fn setup_native_43faa9fc3df0be5c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_43FAA9FC3DF0BE5C,
        GROUP_NAME,
        "count_pcre_0_2_e_34_43faa9fc3df0be5c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_43faa9fc3df0be5c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_43faa9fc3df0be5c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_43faa9fc3df0be5c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_43faa9fc3df0be5c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_43faa9fc3df0be5c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_43faa9fc3df0be5c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_43faa9fc3df0be5c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_43faa9fc3df0be5c)]
    #[bench::space_run(args = (8usize), setup = setup_native_43faa9fc3df0be5c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_43faa9fc3df0be5c)]
    #[bench::alternating(args = (10usize), setup = setup_native_43faa9fc3df0be5c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_43faa9fc3df0be5c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_43faa9fc3df0be5c)]
    fn native_43faa9fc3df0be5c(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_43faa9fc3df0be5c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_43faa9fc3df0be5c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_43FAA9FC3DF0BE5C,
        GROUP_NAME,
        "count_rust_0_2_e_34_43faa9fc3df0be5c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_43faa9fc3df0be5c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_43faa9fc3df0be5c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_43faa9fc3df0be5c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_43faa9fc3df0be5c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_43faa9fc3df0be5c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_43faa9fc3df0be5c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_43faa9fc3df0be5c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_43faa9fc3df0be5c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_43faa9fc3df0be5c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_43faa9fc3df0be5c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_43faa9fc3df0be5c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_43faa9fc3df0be5c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_43faa9fc3df0be5c)]
    fn rust_43faa9fc3df0be5c(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_43faa9fc3df0be5c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_43faa9fc3df0be5c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_43FAA9FC3DF0BE5C,
        GROUP_NAME,
        "count_rust_0_2_e_34_43faa9fc3df0be5c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_43faa9fc3df0be5c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_43faa9fc3df0be5c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_43faa9fc3df0be5c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_43faa9fc3df0be5c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_43faa9fc3df0be5c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_43faa9fc3df0be5c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_43faa9fc3df0be5c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_43faa9fc3df0be5c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_43faa9fc3df0be5c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_43faa9fc3df0be5c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_43faa9fc3df0be5c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_43faa9fc3df0be5c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_43faa9fc3df0be5c)]
    fn reference_43faa9fc3df0be5c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_43faa9fc3df0be5c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f1cb1a2e0667ec22(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F1CB1A2E0667EC22,
        GROUP_NAME,
        "count_pcre_0_2_ip_789_f1cb1a2e0667ec22"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f1cb1a2e0667ec22)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f1cb1a2e0667ec22)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f1cb1a2e0667ec22)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f1cb1a2e0667ec22)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f1cb1a2e0667ec22)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f1cb1a2e0667ec22)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f1cb1a2e0667ec22)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f1cb1a2e0667ec22)]
    #[bench::space_run(args = (8usize), setup = setup_native_f1cb1a2e0667ec22)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f1cb1a2e0667ec22)]
    #[bench::alternating(args = (10usize), setup = setup_native_f1cb1a2e0667ec22)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f1cb1a2e0667ec22)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f1cb1a2e0667ec22)]
    fn native_f1cb1a2e0667ec22(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f1cb1a2e0667ec22"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f1cb1a2e0667ec22(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F1CB1A2E0667EC22,
        GROUP_NAME,
        "count_rust_0_2_ip_789_f1cb1a2e0667ec22"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f1cb1a2e0667ec22)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f1cb1a2e0667ec22)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f1cb1a2e0667ec22)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f1cb1a2e0667ec22)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f1cb1a2e0667ec22)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f1cb1a2e0667ec22)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f1cb1a2e0667ec22)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f1cb1a2e0667ec22)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f1cb1a2e0667ec22)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f1cb1a2e0667ec22)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f1cb1a2e0667ec22)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f1cb1a2e0667ec22)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f1cb1a2e0667ec22)]
    fn rust_f1cb1a2e0667ec22(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f1cb1a2e0667ec22"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f1cb1a2e0667ec22(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F1CB1A2E0667EC22,
        GROUP_NAME,
        "count_rust_0_2_ip_789_f1cb1a2e0667ec22"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f1cb1a2e0667ec22)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f1cb1a2e0667ec22)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f1cb1a2e0667ec22)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f1cb1a2e0667ec22)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f1cb1a2e0667ec22)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f1cb1a2e0667ec22)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f1cb1a2e0667ec22)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f1cb1a2e0667ec22)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f1cb1a2e0667ec22)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f1cb1a2e0667ec22)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f1cb1a2e0667ec22)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f1cb1a2e0667ec22)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f1cb1a2e0667ec22)]
    fn reference_f1cb1a2e0667ec22(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f1cb1a2e0667ec22"
        );
        std::hint::black_box(result)
    }
    fn setup_native_0f54968b667fa109(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_0F54968B667FA109,
        GROUP_NAME,
        "count_pcre_0_2_z1_1235_0f54968b667fa109"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_0f54968b667fa109)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_0f54968b667fa109)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_0f54968b667fa109)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_0f54968b667fa109)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_0f54968b667fa109)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_0f54968b667fa109)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_0f54968b667fa109)]
    #[bench::zero_run(args = (7usize), setup = setup_native_0f54968b667fa109)]
    #[bench::space_run(args = (8usize), setup = setup_native_0f54968b667fa109)]
    #[bench::newline_run(args = (9usize), setup = setup_native_0f54968b667fa109)]
    #[bench::alternating(args = (10usize), setup = setup_native_0f54968b667fa109)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_0f54968b667fa109)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_0f54968b667fa109)]
    fn native_0f54968b667fa109(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_0f54968b667fa109"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0f54968b667fa109(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0F54968B667FA109,
        GROUP_NAME,
        "count_rust_0_2_z1_1235_0f54968b667fa109"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0f54968b667fa109)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0f54968b667fa109)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0f54968b667fa109)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0f54968b667fa109)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0f54968b667fa109)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0f54968b667fa109)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0f54968b667fa109)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0f54968b667fa109)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0f54968b667fa109)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0f54968b667fa109)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0f54968b667fa109)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0f54968b667fa109)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0f54968b667fa109)]
    fn rust_0f54968b667fa109(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0f54968b667fa109"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0f54968b667fa109(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0F54968B667FA109,
        GROUP_NAME,
        "count_rust_0_2_z1_1235_0f54968b667fa109"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0f54968b667fa109)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0f54968b667fa109)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0f54968b667fa109)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0f54968b667fa109)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0f54968b667fa109)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0f54968b667fa109)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0f54968b667fa109)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0f54968b667fa109)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0f54968b667fa109)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0f54968b667fa109)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0f54968b667fa109)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0f54968b667fa109)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0f54968b667fa109)]
    fn reference_0f54968b667fa109(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0f54968b667fa109"
        );
        std::hint::black_box(result)
    }
    fn setup_native_3240eeb97ca01648(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_3240EEB97CA01648,
        GROUP_NAME,
        "count_pcre_0_2_eg_d_3240eeb97ca01648"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_3240eeb97ca01648)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_3240eeb97ca01648)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_3240eeb97ca01648)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_3240eeb97ca01648)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_3240eeb97ca01648)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_3240eeb97ca01648)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_3240eeb97ca01648)]
    #[bench::zero_run(args = (7usize), setup = setup_native_3240eeb97ca01648)]
    #[bench::space_run(args = (8usize), setup = setup_native_3240eeb97ca01648)]
    #[bench::newline_run(args = (9usize), setup = setup_native_3240eeb97ca01648)]
    #[bench::alternating(args = (10usize), setup = setup_native_3240eeb97ca01648)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_3240eeb97ca01648)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_3240eeb97ca01648)]
    fn native_3240eeb97ca01648(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_3240eeb97ca01648"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3240eeb97ca01648(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3240EEB97CA01648,
        GROUP_NAME,
        "count_rust_0_2_eg_d_3240eeb97ca01648"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3240eeb97ca01648)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3240eeb97ca01648)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3240eeb97ca01648)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3240eeb97ca01648)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3240eeb97ca01648)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3240eeb97ca01648)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3240eeb97ca01648)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3240eeb97ca01648)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3240eeb97ca01648)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3240eeb97ca01648)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3240eeb97ca01648)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3240eeb97ca01648)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3240eeb97ca01648)]
    fn rust_3240eeb97ca01648(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3240eeb97ca01648"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3240eeb97ca01648(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3240EEB97CA01648,
        GROUP_NAME,
        "count_rust_0_2_eg_d_3240eeb97ca01648"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3240eeb97ca01648)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3240eeb97ca01648)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3240eeb97ca01648)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3240eeb97ca01648)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3240eeb97ca01648)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3240eeb97ca01648)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3240eeb97ca01648)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3240eeb97ca01648)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3240eeb97ca01648)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3240eeb97ca01648)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3240eeb97ca01648)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3240eeb97ca01648)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3240eeb97ca01648)]
    fn reference_3240eeb97ca01648(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3240eeb97ca01648"
        );
        std::hint::black_box(result)
    }
    fn setup_native_86ab5546bb918976(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_86AB5546BB918976,
        GROUP_NAME,
        "count_pcre_0_2_tpc_d_86ab5546bb918976"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_86ab5546bb918976)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_86ab5546bb918976)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_86ab5546bb918976)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_86ab5546bb918976)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_86ab5546bb918976)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_86ab5546bb918976)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_86ab5546bb918976)]
    #[bench::zero_run(args = (7usize), setup = setup_native_86ab5546bb918976)]
    #[bench::space_run(args = (8usize), setup = setup_native_86ab5546bb918976)]
    #[bench::newline_run(args = (9usize), setup = setup_native_86ab5546bb918976)]
    #[bench::alternating(args = (10usize), setup = setup_native_86ab5546bb918976)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_86ab5546bb918976)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_86ab5546bb918976)]
    fn native_86ab5546bb918976(input: support::Input) -> usize {
        let result = native_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_86ab5546bb918976"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_86ab5546bb918976(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_86AB5546BB918976,
        GROUP_NAME,
        "count_rust_0_2_tpc_d_86ab5546bb918976"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_86ab5546bb918976)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_86ab5546bb918976)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_86ab5546bb918976)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_86ab5546bb918976)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_86ab5546bb918976)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_86ab5546bb918976)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_86ab5546bb918976)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_86ab5546bb918976)]
    #[bench::space_run(args = (8usize), setup = setup_rust_86ab5546bb918976)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_86ab5546bb918976)]
    #[bench::alternating(args = (10usize), setup = setup_rust_86ab5546bb918976)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_86ab5546bb918976)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_86ab5546bb918976)]
    fn rust_86ab5546bb918976(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_86ab5546bb918976"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_86ab5546bb918976(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_86AB5546BB918976,
        GROUP_NAME,
        "count_rust_0_2_tpc_d_86ab5546bb918976"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_86ab5546bb918976)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_86ab5546bb918976)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_86ab5546bb918976)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_86ab5546bb918976)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_86ab5546bb918976)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_86ab5546bb918976)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_86ab5546bb918976)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_86ab5546bb918976)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_86ab5546bb918976)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_86ab5546bb918976)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_86ab5546bb918976)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_86ab5546bb918976)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_86ab5546bb918976)]
    fn reference_86ab5546bb918976(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_86ab5546bb918976"
        );
        std::hint::black_box(result)
    }
    fn setup_native_32bf21ea7d0600b2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_32BF21EA7D0600B2,
        GROUP_NAME,
        "count_pcre_0_2_tm_mid_32bf21ea7d0600b2"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_32bf21ea7d0600b2)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_32bf21ea7d0600b2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_32bf21ea7d0600b2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_32bf21ea7d0600b2)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_32bf21ea7d0600b2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_32bf21ea7d0600b2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_32bf21ea7d0600b2)]
    #[bench::zero_run(args = (7usize), setup = setup_native_32bf21ea7d0600b2)]
    #[bench::space_run(args = (8usize), setup = setup_native_32bf21ea7d0600b2)]
    #[bench::newline_run(args = (9usize), setup = setup_native_32bf21ea7d0600b2)]
    #[bench::alternating(args = (10usize), setup = setup_native_32bf21ea7d0600b2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_32bf21ea7d0600b2)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_32bf21ea7d0600b2)]
    fn native_32bf21ea7d0600b2(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_32bf21ea7d0600b2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_32bf21ea7d0600b2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_32BF21EA7D0600B2,
        GROUP_NAME,
        "count_rust_0_2_tm_mid_32bf21ea7d0600b2"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_32bf21ea7d0600b2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_32bf21ea7d0600b2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_32bf21ea7d0600b2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_32bf21ea7d0600b2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_32bf21ea7d0600b2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_32bf21ea7d0600b2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_32bf21ea7d0600b2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_32bf21ea7d0600b2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_32bf21ea7d0600b2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_32bf21ea7d0600b2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_32bf21ea7d0600b2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_32bf21ea7d0600b2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_32bf21ea7d0600b2)]
    fn rust_32bf21ea7d0600b2(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_32bf21ea7d0600b2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_32bf21ea7d0600b2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_32BF21EA7D0600B2,
        GROUP_NAME,
        "count_rust_0_2_tm_mid_32bf21ea7d0600b2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_32bf21ea7d0600b2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_32bf21ea7d0600b2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_32bf21ea7d0600b2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_32bf21ea7d0600b2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_32bf21ea7d0600b2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_32bf21ea7d0600b2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_32bf21ea7d0600b2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_32bf21ea7d0600b2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_32bf21ea7d0600b2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_32bf21ea7d0600b2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_32bf21ea7d0600b2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_32bf21ea7d0600b2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_32bf21ea7d0600b2)]
    fn reference_32bf21ea7d0600b2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_32bf21ea7d0600b2"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c167c8d68afd4c8e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_C167C8D68AFD4C8E,
        GROUP_NAME,
        "count_pcre_0_2_nxm_d_c167c8d68afd4c8e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_c167c8d68afd4c8e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c167c8d68afd4c8e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c167c8d68afd4c8e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c167c8d68afd4c8e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c167c8d68afd4c8e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c167c8d68afd4c8e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c167c8d68afd4c8e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c167c8d68afd4c8e)]
    #[bench::space_run(args = (8usize), setup = setup_native_c167c8d68afd4c8e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c167c8d68afd4c8e)]
    #[bench::alternating(args = (10usize), setup = setup_native_c167c8d68afd4c8e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c167c8d68afd4c8e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c167c8d68afd4c8e)]
    fn native_c167c8d68afd4c8e(input: support::Input) -> usize {
        let result = native_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c167c8d68afd4c8e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c167c8d68afd4c8e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C167C8D68AFD4C8E,
        GROUP_NAME,
        "count_rust_0_2_nxm_d_c167c8d68afd4c8e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c167c8d68afd4c8e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c167c8d68afd4c8e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c167c8d68afd4c8e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c167c8d68afd4c8e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c167c8d68afd4c8e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c167c8d68afd4c8e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c167c8d68afd4c8e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c167c8d68afd4c8e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c167c8d68afd4c8e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c167c8d68afd4c8e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c167c8d68afd4c8e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c167c8d68afd4c8e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c167c8d68afd4c8e)]
    fn rust_c167c8d68afd4c8e(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c167c8d68afd4c8e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c167c8d68afd4c8e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C167C8D68AFD4C8E,
        GROUP_NAME,
        "count_rust_0_2_nxm_d_c167c8d68afd4c8e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c167c8d68afd4c8e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c167c8d68afd4c8e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c167c8d68afd4c8e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c167c8d68afd4c8e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c167c8d68afd4c8e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c167c8d68afd4c8e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c167c8d68afd4c8e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c167c8d68afd4c8e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c167c8d68afd4c8e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c167c8d68afd4c8e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c167c8d68afd4c8e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c167c8d68afd4c8e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c167c8d68afd4c8e)]
    fn reference_c167c8d68afd4c8e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c167c8d68afd4c8e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_fc1258cc0e5af960(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_FC1258CC0E5AF960,
        GROUP_NAME,
        "count_pcre_0_2_gn_d_fc1258cc0e5af960"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_fc1258cc0e5af960)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_fc1258cc0e5af960)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_fc1258cc0e5af960)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_fc1258cc0e5af960)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_fc1258cc0e5af960)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_fc1258cc0e5af960)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_fc1258cc0e5af960)]
    #[bench::zero_run(args = (7usize), setup = setup_native_fc1258cc0e5af960)]
    #[bench::space_run(args = (8usize), setup = setup_native_fc1258cc0e5af960)]
    #[bench::newline_run(args = (9usize), setup = setup_native_fc1258cc0e5af960)]
    #[bench::alternating(args = (10usize), setup = setup_native_fc1258cc0e5af960)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_fc1258cc0e5af960)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_fc1258cc0e5af960)]
    fn native_fc1258cc0e5af960(input: support::Input) -> usize {
        let result = native_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_fc1258cc0e5af960"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_fc1258cc0e5af960(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_FC1258CC0E5AF960,
        GROUP_NAME,
        "count_rust_0_2_gn_d_fc1258cc0e5af960"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_fc1258cc0e5af960)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_fc1258cc0e5af960)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_fc1258cc0e5af960)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_fc1258cc0e5af960)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_fc1258cc0e5af960)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_fc1258cc0e5af960)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_fc1258cc0e5af960)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_fc1258cc0e5af960)]
    #[bench::space_run(args = (8usize), setup = setup_rust_fc1258cc0e5af960)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_fc1258cc0e5af960)]
    #[bench::alternating(args = (10usize), setup = setup_rust_fc1258cc0e5af960)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_fc1258cc0e5af960)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_fc1258cc0e5af960)]
    fn rust_fc1258cc0e5af960(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_fc1258cc0e5af960"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_fc1258cc0e5af960(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FC1258CC0E5AF960,
        GROUP_NAME,
        "count_rust_0_2_gn_d_fc1258cc0e5af960"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_fc1258cc0e5af960)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_fc1258cc0e5af960)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_fc1258cc0e5af960)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_fc1258cc0e5af960)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_fc1258cc0e5af960)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_fc1258cc0e5af960)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_fc1258cc0e5af960)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_fc1258cc0e5af960)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_fc1258cc0e5af960)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_fc1258cc0e5af960)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_fc1258cc0e5af960)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_fc1258cc0e5af960)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_fc1258cc0e5af960)]
    fn reference_fc1258cc0e5af960(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_fc1258cc0e5af960"
        );
        std::hint::black_box(result)
    }
    fn setup_native_41f92ded9be80f0e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_41F92DED9BE80F0E,
        GROUP_NAME,
        "count_pcre_0_2_nt_d_41f92ded9be80f0e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_41f92ded9be80f0e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_41f92ded9be80f0e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_41f92ded9be80f0e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_41f92ded9be80f0e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_41f92ded9be80f0e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_41f92ded9be80f0e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_41f92ded9be80f0e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_41f92ded9be80f0e)]
    #[bench::space_run(args = (8usize), setup = setup_native_41f92ded9be80f0e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_41f92ded9be80f0e)]
    #[bench::alternating(args = (10usize), setup = setup_native_41f92ded9be80f0e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_41f92ded9be80f0e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_41f92ded9be80f0e)]
    fn native_41f92ded9be80f0e(input: support::Input) -> usize {
        let result = native_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_41f92ded9be80f0e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_41f92ded9be80f0e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_41F92DED9BE80F0E,
        GROUP_NAME,
        "count_rust_0_2_nt_d_41f92ded9be80f0e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_41f92ded9be80f0e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_41f92ded9be80f0e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_41f92ded9be80f0e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_41f92ded9be80f0e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_41f92ded9be80f0e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_41f92ded9be80f0e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_41f92ded9be80f0e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_41f92ded9be80f0e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_41f92ded9be80f0e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_41f92ded9be80f0e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_41f92ded9be80f0e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_41f92ded9be80f0e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_41f92ded9be80f0e)]
    fn rust_41f92ded9be80f0e(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_41f92ded9be80f0e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_41f92ded9be80f0e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_41F92DED9BE80F0E,
        GROUP_NAME,
        "count_rust_0_2_nt_d_41f92ded9be80f0e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_41f92ded9be80f0e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_41f92ded9be80f0e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_41f92ded9be80f0e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_41f92ded9be80f0e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_41f92ded9be80f0e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_41f92ded9be80f0e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_41f92ded9be80f0e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_41f92ded9be80f0e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_41f92ded9be80f0e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_41f92ded9be80f0e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_41f92ded9be80f0e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_41f92ded9be80f0e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_41f92ded9be80f0e)]
    fn reference_41f92ded9be80f0e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_41f92ded9be80f0e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_6dd33ad6e3447476(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_6DD33AD6E3447476,
        GROUP_NAME,
        "count_pcre_0_2_at_0_6dd33ad6e3447476"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_6dd33ad6e3447476)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_6dd33ad6e3447476)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_6dd33ad6e3447476)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_6dd33ad6e3447476)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_6dd33ad6e3447476)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_6dd33ad6e3447476)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_6dd33ad6e3447476)]
    #[bench::zero_run(args = (7usize), setup = setup_native_6dd33ad6e3447476)]
    #[bench::space_run(args = (8usize), setup = setup_native_6dd33ad6e3447476)]
    #[bench::newline_run(args = (9usize), setup = setup_native_6dd33ad6e3447476)]
    #[bench::alternating(args = (10usize), setup = setup_native_6dd33ad6e3447476)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_6dd33ad6e3447476)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_6dd33ad6e3447476)]
    fn native_6dd33ad6e3447476(input: support::Input) -> usize {
        let result = native_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_6dd33ad6e3447476"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6dd33ad6e3447476(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6DD33AD6E3447476,
        GROUP_NAME,
        "count_rust_0_2_at_0_6dd33ad6e3447476"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6dd33ad6e3447476)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6dd33ad6e3447476)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6dd33ad6e3447476)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6dd33ad6e3447476)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6dd33ad6e3447476)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6dd33ad6e3447476)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6dd33ad6e3447476)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6dd33ad6e3447476)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6dd33ad6e3447476)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6dd33ad6e3447476)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6dd33ad6e3447476)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6dd33ad6e3447476)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6dd33ad6e3447476)]
    fn rust_6dd33ad6e3447476(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6dd33ad6e3447476"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6dd33ad6e3447476(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6DD33AD6E3447476,
        GROUP_NAME,
        "count_rust_0_2_at_0_6dd33ad6e3447476"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6dd33ad6e3447476)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6dd33ad6e3447476)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6dd33ad6e3447476)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6dd33ad6e3447476)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6dd33ad6e3447476)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6dd33ad6e3447476)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6dd33ad6e3447476)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6dd33ad6e3447476)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6dd33ad6e3447476)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6dd33ad6e3447476)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6dd33ad6e3447476)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6dd33ad6e3447476)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6dd33ad6e3447476)]
    fn reference_6dd33ad6e3447476(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6dd33ad6e3447476"
        );
        std::hint::black_box(result)
    }
    fn setup_native_cd6ec4b6ff07b557(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_CD6EC4B6FF07B557,
        GROUP_NAME,
        "count_pcre_0_2_a_d_cd6ec4b6ff07b557"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_cd6ec4b6ff07b557)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_cd6ec4b6ff07b557)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_cd6ec4b6ff07b557)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_cd6ec4b6ff07b557)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_cd6ec4b6ff07b557)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_cd6ec4b6ff07b557)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_cd6ec4b6ff07b557)]
    #[bench::zero_run(args = (7usize), setup = setup_native_cd6ec4b6ff07b557)]
    #[bench::space_run(args = (8usize), setup = setup_native_cd6ec4b6ff07b557)]
    #[bench::newline_run(args = (9usize), setup = setup_native_cd6ec4b6ff07b557)]
    #[bench::alternating(args = (10usize), setup = setup_native_cd6ec4b6ff07b557)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_cd6ec4b6ff07b557)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_cd6ec4b6ff07b557)]
    fn native_cd6ec4b6ff07b557(input: support::Input) -> usize {
        let result = native_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_cd6ec4b6ff07b557"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_cd6ec4b6ff07b557(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_CD6EC4B6FF07B557,
        GROUP_NAME,
        "count_rust_0_2_a_d_cd6ec4b6ff07b557"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_cd6ec4b6ff07b557)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_cd6ec4b6ff07b557)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_cd6ec4b6ff07b557)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_cd6ec4b6ff07b557)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_cd6ec4b6ff07b557)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_cd6ec4b6ff07b557)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_cd6ec4b6ff07b557)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_cd6ec4b6ff07b557)]
    #[bench::space_run(args = (8usize), setup = setup_rust_cd6ec4b6ff07b557)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_cd6ec4b6ff07b557)]
    #[bench::alternating(args = (10usize), setup = setup_rust_cd6ec4b6ff07b557)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_cd6ec4b6ff07b557)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_cd6ec4b6ff07b557)]
    fn rust_cd6ec4b6ff07b557(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_cd6ec4b6ff07b557"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_cd6ec4b6ff07b557(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CD6EC4B6FF07B557,
        GROUP_NAME,
        "count_rust_0_2_a_d_cd6ec4b6ff07b557"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_cd6ec4b6ff07b557)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_cd6ec4b6ff07b557)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_cd6ec4b6ff07b557)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_cd6ec4b6ff07b557)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_cd6ec4b6ff07b557)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_cd6ec4b6ff07b557)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_cd6ec4b6ff07b557)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_cd6ec4b6ff07b557)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_cd6ec4b6ff07b557)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_cd6ec4b6ff07b557)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_cd6ec4b6ff07b557)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_cd6ec4b6ff07b557)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_cd6ec4b6ff07b557)]
    fn reference_cd6ec4b6ff07b557(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_cd6ec4b6ff07b557"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a39d96baed9a21c2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A39D96BAED9A21C2,
        GROUP_NAME,
        "count_pcre_0_2_jy_1_a39d96baed9a21c2"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a39d96baed9a21c2)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a39d96baed9a21c2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a39d96baed9a21c2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a39d96baed9a21c2)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a39d96baed9a21c2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a39d96baed9a21c2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a39d96baed9a21c2)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a39d96baed9a21c2)]
    #[bench::space_run(args = (8usize), setup = setup_native_a39d96baed9a21c2)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a39d96baed9a21c2)]
    #[bench::alternating(args = (10usize), setup = setup_native_a39d96baed9a21c2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a39d96baed9a21c2)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a39d96baed9a21c2)]
    fn native_a39d96baed9a21c2(input: support::Input) -> usize {
        let result = native_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a39d96baed9a21c2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a39d96baed9a21c2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A39D96BAED9A21C2,
        GROUP_NAME,
        "count_rust_0_2_jy_1_a39d96baed9a21c2"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a39d96baed9a21c2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a39d96baed9a21c2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a39d96baed9a21c2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a39d96baed9a21c2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a39d96baed9a21c2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a39d96baed9a21c2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a39d96baed9a21c2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a39d96baed9a21c2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a39d96baed9a21c2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a39d96baed9a21c2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a39d96baed9a21c2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a39d96baed9a21c2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a39d96baed9a21c2)]
    fn rust_a39d96baed9a21c2(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a39d96baed9a21c2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a39d96baed9a21c2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A39D96BAED9A21C2,
        GROUP_NAME,
        "count_rust_0_2_jy_1_a39d96baed9a21c2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a39d96baed9a21c2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a39d96baed9a21c2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a39d96baed9a21c2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a39d96baed9a21c2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a39d96baed9a21c2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a39d96baed9a21c2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a39d96baed9a21c2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a39d96baed9a21c2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a39d96baed9a21c2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a39d96baed9a21c2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a39d96baed9a21c2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a39d96baed9a21c2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a39d96baed9a21c2)]
    fn reference_a39d96baed9a21c2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a39d96baed9a21c2"
        );
        std::hint::black_box(result)
    }
    fn setup_native_45937173d72c7aa3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_45937173D72C7AA3,
        GROUP_NAME,
        "count_pcre_0_2_sgp_d_45937173d72c7aa3"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_45937173d72c7aa3)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_45937173d72c7aa3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_45937173d72c7aa3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_45937173d72c7aa3)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_45937173d72c7aa3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_45937173d72c7aa3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_45937173d72c7aa3)]
    #[bench::zero_run(args = (7usize), setup = setup_native_45937173d72c7aa3)]
    #[bench::space_run(args = (8usize), setup = setup_native_45937173d72c7aa3)]
    #[bench::newline_run(args = (9usize), setup = setup_native_45937173d72c7aa3)]
    #[bench::alternating(args = (10usize), setup = setup_native_45937173d72c7aa3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_45937173d72c7aa3)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_45937173d72c7aa3)]
    fn native_45937173d72c7aa3(input: support::Input) -> usize {
        let result = native_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_45937173d72c7aa3"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_45937173d72c7aa3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_45937173D72C7AA3,
        GROUP_NAME,
        "count_rust_0_2_sgp_d_45937173d72c7aa3"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_45937173d72c7aa3)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_45937173d72c7aa3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_45937173d72c7aa3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_45937173d72c7aa3)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_45937173d72c7aa3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_45937173d72c7aa3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_45937173d72c7aa3)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_45937173d72c7aa3)]
    #[bench::space_run(args = (8usize), setup = setup_rust_45937173d72c7aa3)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_45937173d72c7aa3)]
    #[bench::alternating(args = (10usize), setup = setup_rust_45937173d72c7aa3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_45937173d72c7aa3)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_45937173d72c7aa3)]
    fn rust_45937173d72c7aa3(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_45937173d72c7aa3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_45937173d72c7aa3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_45937173D72C7AA3,
        GROUP_NAME,
        "count_rust_0_2_sgp_d_45937173d72c7aa3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_45937173d72c7aa3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_45937173d72c7aa3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_45937173d72c7aa3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_45937173d72c7aa3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_45937173d72c7aa3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_45937173d72c7aa3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_45937173d72c7aa3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_45937173d72c7aa3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_45937173d72c7aa3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_45937173d72c7aa3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_45937173d72c7aa3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_45937173d72c7aa3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_45937173d72c7aa3)]
    fn reference_45937173d72c7aa3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_45937173d72c7aa3"
        );
        std::hint::black_box(result)
    }
    fn setup_native_7a7d9bfc9c336371(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_7A7D9BFC9C336371,
        GROUP_NAME,
        "count_pcre_0_2_cph_d_7a7d9bfc9c336371"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_7a7d9bfc9c336371)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_7a7d9bfc9c336371)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_7a7d9bfc9c336371)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_7a7d9bfc9c336371)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_7a7d9bfc9c336371)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_7a7d9bfc9c336371)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_7a7d9bfc9c336371)]
    #[bench::zero_run(args = (7usize), setup = setup_native_7a7d9bfc9c336371)]
    #[bench::space_run(args = (8usize), setup = setup_native_7a7d9bfc9c336371)]
    #[bench::newline_run(args = (9usize), setup = setup_native_7a7d9bfc9c336371)]
    #[bench::alternating(args = (10usize), setup = setup_native_7a7d9bfc9c336371)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_7a7d9bfc9c336371)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_7a7d9bfc9c336371)]
    fn native_7a7d9bfc9c336371(input: support::Input) -> usize {
        let result = native_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_7a7d9bfc9c336371"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7a7d9bfc9c336371(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7A7D9BFC9C336371,
        GROUP_NAME,
        "count_rust_0_2_cph_d_7a7d9bfc9c336371"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7a7d9bfc9c336371)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7a7d9bfc9c336371)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7a7d9bfc9c336371)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7a7d9bfc9c336371)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7a7d9bfc9c336371)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7a7d9bfc9c336371)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7a7d9bfc9c336371)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7a7d9bfc9c336371)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7a7d9bfc9c336371)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7a7d9bfc9c336371)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7a7d9bfc9c336371)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7a7d9bfc9c336371)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7a7d9bfc9c336371)]
    fn rust_7a7d9bfc9c336371(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7a7d9bfc9c336371"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7a7d9bfc9c336371(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7A7D9BFC9C336371,
        GROUP_NAME,
        "count_rust_0_2_cph_d_7a7d9bfc9c336371"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7a7d9bfc9c336371)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7a7d9bfc9c336371)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7a7d9bfc9c336371)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7a7d9bfc9c336371)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7a7d9bfc9c336371)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7a7d9bfc9c336371)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7a7d9bfc9c336371)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7a7d9bfc9c336371)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7a7d9bfc9c336371)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7a7d9bfc9c336371)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7a7d9bfc9c336371)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7a7d9bfc9c336371)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7a7d9bfc9c336371)]
    fn reference_7a7d9bfc9c336371(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7a7d9bfc9c336371"
        );
        std::hint::black_box(result)
    }
    fn setup_native_80b0e190ab6e1b35(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_80B0E190AB6E1B35,
        GROUP_NAME,
        "count_pcre_0_2_m_mp_80b0e190ab6e1b35"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_80b0e190ab6e1b35)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_80b0e190ab6e1b35)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_80b0e190ab6e1b35)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_80b0e190ab6e1b35)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_80b0e190ab6e1b35)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_80b0e190ab6e1b35)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_80b0e190ab6e1b35)]
    #[bench::zero_run(args = (7usize), setup = setup_native_80b0e190ab6e1b35)]
    #[bench::space_run(args = (8usize), setup = setup_native_80b0e190ab6e1b35)]
    #[bench::newline_run(args = (9usize), setup = setup_native_80b0e190ab6e1b35)]
    #[bench::alternating(args = (10usize), setup = setup_native_80b0e190ab6e1b35)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_80b0e190ab6e1b35)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_80b0e190ab6e1b35)]
    fn native_80b0e190ab6e1b35(input: support::Input) -> usize {
        let result = native_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_80b0e190ab6e1b35"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_80b0e190ab6e1b35(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_80B0E190AB6E1B35,
        GROUP_NAME,
        "count_rust_0_2_m_mp_80b0e190ab6e1b35"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_80b0e190ab6e1b35)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_80b0e190ab6e1b35)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_80b0e190ab6e1b35)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_80b0e190ab6e1b35)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_80b0e190ab6e1b35)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_80b0e190ab6e1b35)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_80b0e190ab6e1b35)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_80b0e190ab6e1b35)]
    #[bench::space_run(args = (8usize), setup = setup_rust_80b0e190ab6e1b35)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_80b0e190ab6e1b35)]
    #[bench::alternating(args = (10usize), setup = setup_rust_80b0e190ab6e1b35)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_80b0e190ab6e1b35)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_80b0e190ab6e1b35)]
    fn rust_80b0e190ab6e1b35(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_80b0e190ab6e1b35"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_80b0e190ab6e1b35(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_80B0E190AB6E1B35,
        GROUP_NAME,
        "count_rust_0_2_m_mp_80b0e190ab6e1b35"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_80b0e190ab6e1b35)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_80b0e190ab6e1b35)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_80b0e190ab6e1b35)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_80b0e190ab6e1b35)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_80b0e190ab6e1b35)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_80b0e190ab6e1b35)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_80b0e190ab6e1b35)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_80b0e190ab6e1b35)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_80b0e190ab6e1b35)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_80b0e190ab6e1b35)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_80b0e190ab6e1b35)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_80b0e190ab6e1b35)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_80b0e190ab6e1b35)]
    fn reference_80b0e190ab6e1b35(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_80b0e190ab6e1b35"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f90dbff5fdc69257(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F90DBFF5FDC69257,
        GROUP_NAME,
        "count_pcre_0_2_m_pp_f90dbff5fdc69257"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f90dbff5fdc69257)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f90dbff5fdc69257)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f90dbff5fdc69257)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f90dbff5fdc69257)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f90dbff5fdc69257)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f90dbff5fdc69257)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f90dbff5fdc69257)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f90dbff5fdc69257)]
    #[bench::space_run(args = (8usize), setup = setup_native_f90dbff5fdc69257)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f90dbff5fdc69257)]
    #[bench::alternating(args = (10usize), setup = setup_native_f90dbff5fdc69257)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f90dbff5fdc69257)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f90dbff5fdc69257)]
    fn native_f90dbff5fdc69257(input: support::Input) -> usize {
        let result = native_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f90dbff5fdc69257"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f90dbff5fdc69257(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F90DBFF5FDC69257,
        GROUP_NAME,
        "count_rust_0_2_m_pp_f90dbff5fdc69257"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f90dbff5fdc69257)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f90dbff5fdc69257)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f90dbff5fdc69257)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f90dbff5fdc69257)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f90dbff5fdc69257)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f90dbff5fdc69257)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f90dbff5fdc69257)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f90dbff5fdc69257)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f90dbff5fdc69257)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f90dbff5fdc69257)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f90dbff5fdc69257)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f90dbff5fdc69257)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f90dbff5fdc69257)]
    fn rust_f90dbff5fdc69257(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f90dbff5fdc69257"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f90dbff5fdc69257(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F90DBFF5FDC69257,
        GROUP_NAME,
        "count_rust_0_2_m_pp_f90dbff5fdc69257"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f90dbff5fdc69257)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f90dbff5fdc69257)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f90dbff5fdc69257)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f90dbff5fdc69257)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f90dbff5fdc69257)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f90dbff5fdc69257)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f90dbff5fdc69257)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f90dbff5fdc69257)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f90dbff5fdc69257)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f90dbff5fdc69257)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f90dbff5fdc69257)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f90dbff5fdc69257)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f90dbff5fdc69257)]
    fn reference_f90dbff5fdc69257(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f90dbff5fdc69257"
        );
        std::hint::black_box(result)
    }
    fn setup_native_0738842c3caa7bb5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_0738842C3CAA7BB5,
        GROUP_NAME,
        "count_pcre_0_2_mediapad_1_0738842c3caa7bb5"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_0738842c3caa7bb5)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_0738842c3caa7bb5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_0738842c3caa7bb5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_0738842c3caa7bb5)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_0738842c3caa7bb5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_0738842c3caa7bb5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_0738842c3caa7bb5)]
    #[bench::zero_run(args = (7usize), setup = setup_native_0738842c3caa7bb5)]
    #[bench::space_run(args = (8usize), setup = setup_native_0738842c3caa7bb5)]
    #[bench::newline_run(args = (9usize), setup = setup_native_0738842c3caa7bb5)]
    #[bench::alternating(args = (10usize), setup = setup_native_0738842c3caa7bb5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_0738842c3caa7bb5)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_0738842c3caa7bb5)]
    fn native_0738842c3caa7bb5(input: support::Input) -> usize {
        let result = native_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_0738842c3caa7bb5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0738842c3caa7bb5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0738842C3CAA7BB5,
        GROUP_NAME,
        "count_rust_0_2_mediapad_1_0738842c3caa7bb5"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0738842c3caa7bb5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0738842c3caa7bb5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0738842c3caa7bb5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0738842c3caa7bb5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0738842c3caa7bb5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0738842c3caa7bb5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0738842c3caa7bb5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0738842c3caa7bb5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0738842c3caa7bb5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0738842c3caa7bb5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0738842c3caa7bb5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0738842c3caa7bb5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0738842c3caa7bb5)]
    fn rust_0738842c3caa7bb5(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0738842c3caa7bb5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0738842c3caa7bb5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0738842C3CAA7BB5,
        GROUP_NAME,
        "count_rust_0_2_mediapad_1_0738842c3caa7bb5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0738842c3caa7bb5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0738842c3caa7bb5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0738842c3caa7bb5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0738842c3caa7bb5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0738842c3caa7bb5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0738842c3caa7bb5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0738842c3caa7bb5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0738842c3caa7bb5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0738842c3caa7bb5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0738842c3caa7bb5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0738842c3caa7bb5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0738842c3caa7bb5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0738842c3caa7bb5)]
    fn reference_0738842c3caa7bb5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0738842c3caa7bb5"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ebd54ba79d4f3ddf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_EBD54BA79D4F3DDF,
        GROUP_NAME,
        "count_pcre_0_2_e_d_ebd54ba79d4f3ddf"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ebd54ba79d4f3ddf)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ebd54ba79d4f3ddf)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ebd54ba79d4f3ddf)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ebd54ba79d4f3ddf)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ebd54ba79d4f3ddf)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ebd54ba79d4f3ddf)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ebd54ba79d4f3ddf)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ebd54ba79d4f3ddf)]
    #[bench::space_run(args = (8usize), setup = setup_native_ebd54ba79d4f3ddf)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ebd54ba79d4f3ddf)]
    #[bench::alternating(args = (10usize), setup = setup_native_ebd54ba79d4f3ddf)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ebd54ba79d4f3ddf)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ebd54ba79d4f3ddf)]
    fn native_ebd54ba79d4f3ddf(input: support::Input) -> usize {
        let result = native_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ebd54ba79d4f3ddf"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ebd54ba79d4f3ddf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_EBD54BA79D4F3DDF,
        GROUP_NAME,
        "count_rust_0_2_e_d_ebd54ba79d4f3ddf"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ebd54ba79d4f3ddf)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ebd54ba79d4f3ddf)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ebd54ba79d4f3ddf)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ebd54ba79d4f3ddf)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ebd54ba79d4f3ddf)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ebd54ba79d4f3ddf)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ebd54ba79d4f3ddf)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ebd54ba79d4f3ddf)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ebd54ba79d4f3ddf)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ebd54ba79d4f3ddf)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ebd54ba79d4f3ddf)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ebd54ba79d4f3ddf)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ebd54ba79d4f3ddf)]
    fn rust_ebd54ba79d4f3ddf(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ebd54ba79d4f3ddf"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ebd54ba79d4f3ddf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_EBD54BA79D4F3DDF,
        GROUP_NAME,
        "count_rust_0_2_e_d_ebd54ba79d4f3ddf"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ebd54ba79d4f3ddf)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ebd54ba79d4f3ddf)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ebd54ba79d4f3ddf)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ebd54ba79d4f3ddf)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ebd54ba79d4f3ddf)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ebd54ba79d4f3ddf)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ebd54ba79d4f3ddf)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ebd54ba79d4f3ddf)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ebd54ba79d4f3ddf)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ebd54ba79d4f3ddf)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ebd54ba79d4f3ddf)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ebd54ba79d4f3ddf)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ebd54ba79d4f3ddf)]
    fn reference_ebd54ba79d4f3ddf(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ebd54ba79d4f3ddf"
        );
        std::hint::black_box(result)
    }
    fn setup_native_07cbd7eb5235c306(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_07CBD7EB5235C306,
        GROUP_NAME,
        "count_pcre_0_2_mz_d_07cbd7eb5235c306"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_07cbd7eb5235c306)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_07cbd7eb5235c306)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_07cbd7eb5235c306)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_07cbd7eb5235c306)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_07cbd7eb5235c306)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_07cbd7eb5235c306)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_07cbd7eb5235c306)]
    #[bench::zero_run(args = (7usize), setup = setup_native_07cbd7eb5235c306)]
    #[bench::space_run(args = (8usize), setup = setup_native_07cbd7eb5235c306)]
    #[bench::newline_run(args = (9usize), setup = setup_native_07cbd7eb5235c306)]
    #[bench::alternating(args = (10usize), setup = setup_native_07cbd7eb5235c306)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_07cbd7eb5235c306)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_07cbd7eb5235c306)]
    fn native_07cbd7eb5235c306(input: support::Input) -> usize {
        let result = native_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_07cbd7eb5235c306"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_07cbd7eb5235c306(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_07CBD7EB5235C306,
        GROUP_NAME,
        "count_rust_0_2_mz_d_07cbd7eb5235c306"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_07cbd7eb5235c306)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_07cbd7eb5235c306)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_07cbd7eb5235c306)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_07cbd7eb5235c306)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_07cbd7eb5235c306)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_07cbd7eb5235c306)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_07cbd7eb5235c306)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_07cbd7eb5235c306)]
    #[bench::space_run(args = (8usize), setup = setup_rust_07cbd7eb5235c306)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_07cbd7eb5235c306)]
    #[bench::alternating(args = (10usize), setup = setup_rust_07cbd7eb5235c306)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_07cbd7eb5235c306)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_07cbd7eb5235c306)]
    fn rust_07cbd7eb5235c306(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_07cbd7eb5235c306"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_07cbd7eb5235c306(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_07CBD7EB5235C306,
        GROUP_NAME,
        "count_rust_0_2_mz_d_07cbd7eb5235c306"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_07cbd7eb5235c306)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_07cbd7eb5235c306)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_07cbd7eb5235c306)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_07cbd7eb5235c306)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_07cbd7eb5235c306)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_07cbd7eb5235c306)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_07cbd7eb5235c306)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_07cbd7eb5235c306)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_07cbd7eb5235c306)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_07cbd7eb5235c306)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_07cbd7eb5235c306)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_07cbd7eb5235c306)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_07cbd7eb5235c306)]
    fn reference_07cbd7eb5235c306(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_07cbd7eb5235c306"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5cf3ac4d45c5f36e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5CF3AC4D45C5F36E,
        GROUP_NAME,
        "count_rust_0_2_droid_droid_5cf3ac4d45c5f36e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5cf3ac4d45c5f36e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5cf3ac4d45c5f36e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5cf3ac4d45c5f36e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5cf3ac4d45c5f36e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5cf3ac4d45c5f36e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5cf3ac4d45c5f36e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5cf3ac4d45c5f36e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5cf3ac4d45c5f36e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5cf3ac4d45c5f36e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5cf3ac4d45c5f36e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5cf3ac4d45c5f36e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5cf3ac4d45c5f36e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5cf3ac4d45c5f36e)]
    fn rust_5cf3ac4d45c5f36e(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5cf3ac4d45c5f36e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5cf3ac4d45c5f36e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5CF3AC4D45C5F36E,
        GROUP_NAME,
        "count_rust_0_2_droid_droid_5cf3ac4d45c5f36e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5cf3ac4d45c5f36e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5cf3ac4d45c5f36e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5cf3ac4d45c5f36e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5cf3ac4d45c5f36e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5cf3ac4d45c5f36e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5cf3ac4d45c5f36e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5cf3ac4d45c5f36e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5cf3ac4d45c5f36e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5cf3ac4d45c5f36e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5cf3ac4d45c5f36e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5cf3ac4d45c5f36e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5cf3ac4d45c5f36e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5cf3ac4d45c5f36e)]
    fn reference_5cf3ac4d45c5f36e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5cf3ac4d45c5f36e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_aa39d23cbb3abfce(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_AA39D23CBB3ABFCE,
        GROUP_NAME,
        "count_pcre_0_2_allview_allview_aa39d23cbb3abfce"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_aa39d23cbb3abfce)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_aa39d23cbb3abfce)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_aa39d23cbb3abfce)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_aa39d23cbb3abfce)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_aa39d23cbb3abfce)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_aa39d23cbb3abfce)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_aa39d23cbb3abfce)]
    #[bench::zero_run(args = (7usize), setup = setup_native_aa39d23cbb3abfce)]
    #[bench::space_run(args = (8usize), setup = setup_native_aa39d23cbb3abfce)]
    #[bench::newline_run(args = (9usize), setup = setup_native_aa39d23cbb3abfce)]
    #[bench::alternating(args = (10usize), setup = setup_native_aa39d23cbb3abfce)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_aa39d23cbb3abfce)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_aa39d23cbb3abfce)]
    fn native_aa39d23cbb3abfce(input: support::Input) -> usize {
        let result = native_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_aa39d23cbb3abfce"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_aa39d23cbb3abfce(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_AA39D23CBB3ABFCE,
        GROUP_NAME,
        "count_rust_0_2_allview_allview_aa39d23cbb3abfce"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_aa39d23cbb3abfce)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_aa39d23cbb3abfce)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_aa39d23cbb3abfce)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_aa39d23cbb3abfce)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_aa39d23cbb3abfce)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_aa39d23cbb3abfce)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_aa39d23cbb3abfce)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_aa39d23cbb3abfce)]
    #[bench::space_run(args = (8usize), setup = setup_rust_aa39d23cbb3abfce)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_aa39d23cbb3abfce)]
    #[bench::alternating(args = (10usize), setup = setup_rust_aa39d23cbb3abfce)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_aa39d23cbb3abfce)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_aa39d23cbb3abfce)]
    fn rust_aa39d23cbb3abfce(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_aa39d23cbb3abfce"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_aa39d23cbb3abfce(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_AA39D23CBB3ABFCE,
        GROUP_NAME,
        "count_rust_0_2_allview_allview_aa39d23cbb3abfce"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_aa39d23cbb3abfce)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_aa39d23cbb3abfce)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_aa39d23cbb3abfce)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_aa39d23cbb3abfce)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_aa39d23cbb3abfce)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_aa39d23cbb3abfce)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_aa39d23cbb3abfce)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_aa39d23cbb3abfce)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_aa39d23cbb3abfce)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_aa39d23cbb3abfce)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_aa39d23cbb3abfce)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_aa39d23cbb3abfce)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_aa39d23cbb3abfce)]
    fn reference_aa39d23cbb3abfce(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_aa39d23cbb3abfce"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e5de2d7729bace30(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E5DE2D7729BACE30,
        GROUP_NAME,
        "count_pcre_0_2_allview_allview_e5de2d7729bace30"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e5de2d7729bace30)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e5de2d7729bace30)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e5de2d7729bace30)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e5de2d7729bace30)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e5de2d7729bace30)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e5de2d7729bace30)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e5de2d7729bace30)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e5de2d7729bace30)]
    #[bench::space_run(args = (8usize), setup = setup_native_e5de2d7729bace30)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e5de2d7729bace30)]
    #[bench::alternating(args = (10usize), setup = setup_native_e5de2d7729bace30)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e5de2d7729bace30)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e5de2d7729bace30)]
    fn native_e5de2d7729bace30(input: support::Input) -> usize {
        let result = native_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e5de2d7729bace30"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e5de2d7729bace30(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E5DE2D7729BACE30,
        GROUP_NAME,
        "count_rust_0_2_allview_allview_e5de2d7729bace30"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e5de2d7729bace30)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e5de2d7729bace30)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e5de2d7729bace30)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e5de2d7729bace30)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e5de2d7729bace30)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e5de2d7729bace30)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e5de2d7729bace30)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e5de2d7729bace30)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e5de2d7729bace30)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e5de2d7729bace30)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e5de2d7729bace30)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e5de2d7729bace30)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e5de2d7729bace30)]
    fn rust_e5de2d7729bace30(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e5de2d7729bace30"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e5de2d7729bace30(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E5DE2D7729BACE30,
        GROUP_NAME,
        "count_rust_0_2_allview_allview_e5de2d7729bace30"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e5de2d7729bace30)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e5de2d7729bace30)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e5de2d7729bace30)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e5de2d7729bace30)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e5de2d7729bace30)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e5de2d7729bace30)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e5de2d7729bace30)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e5de2d7729bace30)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e5de2d7729bace30)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e5de2d7729bace30)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e5de2d7729bace30)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e5de2d7729bace30)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e5de2d7729bace30)]
    fn reference_e5de2d7729bace30(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e5de2d7729bace30"
        );
        std::hint::black_box(result)
    }
    fn setup_native_3ae909316defc5b0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_3AE909316DEFC5B0,
        GROUP_NAME,
        "count_pcre_0_2_moto_mot_3ae909316defc5b0"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_3ae909316defc5b0)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_3ae909316defc5b0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_3ae909316defc5b0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_3ae909316defc5b0)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_3ae909316defc5b0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_3ae909316defc5b0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_3ae909316defc5b0)]
    #[bench::zero_run(args = (7usize), setup = setup_native_3ae909316defc5b0)]
    #[bench::space_run(args = (8usize), setup = setup_native_3ae909316defc5b0)]
    #[bench::newline_run(args = (9usize), setup = setup_native_3ae909316defc5b0)]
    #[bench::alternating(args = (10usize), setup = setup_native_3ae909316defc5b0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_3ae909316defc5b0)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_3ae909316defc5b0)]
    fn native_3ae909316defc5b0(input: support::Input) -> usize {
        let result = native_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_3ae909316defc5b0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3ae909316defc5b0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3AE909316DEFC5B0,
        GROUP_NAME,
        "count_rust_0_2_moto_mot_3ae909316defc5b0"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3ae909316defc5b0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3ae909316defc5b0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3ae909316defc5b0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3ae909316defc5b0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3ae909316defc5b0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3ae909316defc5b0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3ae909316defc5b0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3ae909316defc5b0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3ae909316defc5b0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3ae909316defc5b0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3ae909316defc5b0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3ae909316defc5b0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3ae909316defc5b0)]
    fn rust_3ae909316defc5b0(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3ae909316defc5b0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3ae909316defc5b0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3AE909316DEFC5B0,
        GROUP_NAME,
        "count_rust_0_2_moto_mot_3ae909316defc5b0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3ae909316defc5b0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3ae909316defc5b0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3ae909316defc5b0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3ae909316defc5b0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3ae909316defc5b0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3ae909316defc5b0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3ae909316defc5b0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3ae909316defc5b0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3ae909316defc5b0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3ae909316defc5b0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3ae909316defc5b0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3ae909316defc5b0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3ae909316defc5b0)]
    fn reference_3ae909316defc5b0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3ae909316defc5b0"
        );
        std::hint::black_box(result)
    }
    fn setup_native_6134bf9a2bfbab44(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_6134BF9A2BFBAB44,
        GROUP_NAME,
        "count_pcre_0_2_nook_barnes_6134bf9a2bfbab44"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_6134bf9a2bfbab44)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_6134bf9a2bfbab44)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_6134bf9a2bfbab44)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_6134bf9a2bfbab44)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_6134bf9a2bfbab44)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_6134bf9a2bfbab44)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_6134bf9a2bfbab44)]
    #[bench::zero_run(args = (7usize), setup = setup_native_6134bf9a2bfbab44)]
    #[bench::space_run(args = (8usize), setup = setup_native_6134bf9a2bfbab44)]
    #[bench::newline_run(args = (9usize), setup = setup_native_6134bf9a2bfbab44)]
    #[bench::alternating(args = (10usize), setup = setup_native_6134bf9a2bfbab44)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_6134bf9a2bfbab44)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_6134bf9a2bfbab44)]
    fn native_6134bf9a2bfbab44(input: support::Input) -> usize {
        let result = native_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_6134bf9a2bfbab44"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6134bf9a2bfbab44(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6134BF9A2BFBAB44,
        GROUP_NAME,
        "count_rust_0_2_nook_barnes_6134bf9a2bfbab44"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6134bf9a2bfbab44)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6134bf9a2bfbab44)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6134bf9a2bfbab44)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6134bf9a2bfbab44)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6134bf9a2bfbab44)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6134bf9a2bfbab44)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6134bf9a2bfbab44)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6134bf9a2bfbab44)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6134bf9a2bfbab44)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6134bf9a2bfbab44)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6134bf9a2bfbab44)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6134bf9a2bfbab44)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6134bf9a2bfbab44)]
    fn rust_6134bf9a2bfbab44(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6134bf9a2bfbab44"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6134bf9a2bfbab44(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6134BF9A2BFBAB44,
        GROUP_NAME,
        "count_rust_0_2_nook_barnes_6134bf9a2bfbab44"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6134bf9a2bfbab44)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6134bf9a2bfbab44)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6134bf9a2bfbab44)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6134bf9a2bfbab44)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6134bf9a2bfbab44)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6134bf9a2bfbab44)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6134bf9a2bfbab44)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6134bf9a2bfbab44)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6134bf9a2bfbab44)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6134bf9a2bfbab44)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6134bf9a2bfbab44)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6134bf9a2bfbab44)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6134bf9a2bfbab44)]
    fn reference_6134bf9a2bfbab44(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6134bf9a2bfbab44"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ffa3bc61528f41d0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_FFA3BC61528F41D0,
        GROUP_NAME,
        "count_pcre_0_2_pad_79_ffa3bc61528f41d0"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ffa3bc61528f41d0)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ffa3bc61528f41d0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ffa3bc61528f41d0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ffa3bc61528f41d0)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ffa3bc61528f41d0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ffa3bc61528f41d0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ffa3bc61528f41d0)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ffa3bc61528f41d0)]
    #[bench::space_run(args = (8usize), setup = setup_native_ffa3bc61528f41d0)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ffa3bc61528f41d0)]
    #[bench::alternating(args = (10usize), setup = setup_native_ffa3bc61528f41d0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ffa3bc61528f41d0)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ffa3bc61528f41d0)]
    fn native_ffa3bc61528f41d0(input: support::Input) -> usize {
        let result = native_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ffa3bc61528f41d0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ffa3bc61528f41d0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_FFA3BC61528F41D0,
        GROUP_NAME,
        "count_rust_0_2_pad_79_ffa3bc61528f41d0"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ffa3bc61528f41d0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ffa3bc61528f41d0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ffa3bc61528f41d0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ffa3bc61528f41d0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ffa3bc61528f41d0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ffa3bc61528f41d0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ffa3bc61528f41d0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ffa3bc61528f41d0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ffa3bc61528f41d0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ffa3bc61528f41d0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ffa3bc61528f41d0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ffa3bc61528f41d0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ffa3bc61528f41d0)]
    fn rust_ffa3bc61528f41d0(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ffa3bc61528f41d0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ffa3bc61528f41d0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FFA3BC61528F41D0,
        GROUP_NAME,
        "count_rust_0_2_pad_79_ffa3bc61528f41d0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ffa3bc61528f41d0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ffa3bc61528f41d0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ffa3bc61528f41d0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ffa3bc61528f41d0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ffa3bc61528f41d0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ffa3bc61528f41d0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ffa3bc61528f41d0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ffa3bc61528f41d0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ffa3bc61528f41d0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ffa3bc61528f41d0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ffa3bc61528f41d0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ffa3bc61528f41d0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ffa3bc61528f41d0)]
    fn reference_ffa3bc61528f41d0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ffa3bc61528f41d0"
        );
        std::hint::black_box(result)
    }
    fn setup_native_713508701d72a4d8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_713508701D72A4D8,
        GROUP_NAME,
        "count_pcre_0_2_sh_d_713508701d72a4d8"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_713508701d72a4d8)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_713508701d72a4d8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_713508701d72a4d8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_713508701d72a4d8)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_713508701d72a4d8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_713508701d72a4d8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_713508701d72a4d8)]
    #[bench::zero_run(args = (7usize), setup = setup_native_713508701d72a4d8)]
    #[bench::space_run(args = (8usize), setup = setup_native_713508701d72a4d8)]
    #[bench::newline_run(args = (9usize), setup = setup_native_713508701d72a4d8)]
    #[bench::alternating(args = (10usize), setup = setup_native_713508701d72a4d8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_713508701d72a4d8)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_713508701d72a4d8)]
    fn native_713508701d72a4d8(input: support::Input) -> usize {
        let result = native_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_713508701d72a4d8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_713508701d72a4d8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_713508701D72A4D8,
        GROUP_NAME,
        "count_rust_0_2_sh_d_713508701d72a4d8"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_713508701d72a4d8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_713508701d72a4d8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_713508701d72a4d8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_713508701d72a4d8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_713508701d72a4d8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_713508701d72a4d8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_713508701d72a4d8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_713508701d72a4d8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_713508701d72a4d8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_713508701d72a4d8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_713508701d72a4d8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_713508701d72a4d8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_713508701d72a4d8)]
    fn rust_713508701d72a4d8(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_713508701d72a4d8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_713508701d72a4d8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_713508701D72A4D8,
        GROUP_NAME,
        "count_rust_0_2_sh_d_713508701d72a4d8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_713508701d72a4d8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_713508701d72a4d8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_713508701d72a4d8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_713508701d72a4d8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_713508701d72a4d8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_713508701d72a4d8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_713508701d72a4d8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_713508701d72a4d8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_713508701d72a4d8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_713508701d72a4d8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_713508701d72a4d8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_713508701d72a4d8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_713508701d72a4d8)]
    fn reference_713508701d72a4d8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_713508701d72a4d8"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b17537657a685887(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B17537657A685887,
        GROUP_NAME,
        "count_pcre_0_2_find_5_b17537657a685887"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b17537657a685887)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b17537657a685887)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b17537657a685887)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b17537657a685887)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b17537657a685887)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b17537657a685887)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b17537657a685887)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b17537657a685887)]
    #[bench::space_run(args = (8usize), setup = setup_native_b17537657a685887)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b17537657a685887)]
    #[bench::alternating(args = (10usize), setup = setup_native_b17537657a685887)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b17537657a685887)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b17537657a685887)]
    fn native_b17537657a685887(input: support::Input) -> usize {
        let result = native_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b17537657a685887"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b17537657a685887(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B17537657A685887,
        GROUP_NAME,
        "count_rust_0_2_find_5_b17537657a685887"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b17537657a685887)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b17537657a685887)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b17537657a685887)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b17537657a685887)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b17537657a685887)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b17537657a685887)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b17537657a685887)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b17537657a685887)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b17537657a685887)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b17537657a685887)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b17537657a685887)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b17537657a685887)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b17537657a685887)]
    fn rust_b17537657a685887(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b17537657a685887"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b17537657a685887(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B17537657A685887,
        GROUP_NAME,
        "count_rust_0_2_find_5_b17537657a685887"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b17537657a685887)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b17537657a685887)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b17537657a685887)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b17537657a685887)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b17537657a685887)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b17537657a685887)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b17537657a685887)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b17537657a685887)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b17537657a685887)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b17537657a685887)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b17537657a685887)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b17537657a685887)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b17537657a685887)]
    fn reference_b17537657a685887(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b17537657a685887"
        );
        std::hint::black_box(result)
    }
    fn setup_native_4fd5ed55fbda8cc3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_4FD5ED55FBDA8CC3,
        GROUP_NAME,
        "count_pcre_0_2_behold_2_4fd5ed55fbda8cc3"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_4fd5ed55fbda8cc3)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_4fd5ed55fbda8cc3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_4fd5ed55fbda8cc3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_4fd5ed55fbda8cc3)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_4fd5ed55fbda8cc3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_4fd5ed55fbda8cc3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_4fd5ed55fbda8cc3)]
    #[bench::zero_run(args = (7usize), setup = setup_native_4fd5ed55fbda8cc3)]
    #[bench::space_run(args = (8usize), setup = setup_native_4fd5ed55fbda8cc3)]
    #[bench::newline_run(args = (9usize), setup = setup_native_4fd5ed55fbda8cc3)]
    #[bench::alternating(args = (10usize), setup = setup_native_4fd5ed55fbda8cc3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_4fd5ed55fbda8cc3)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_4fd5ed55fbda8cc3)]
    fn native_4fd5ed55fbda8cc3(input: support::Input) -> usize {
        let result = native_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_4fd5ed55fbda8cc3"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4fd5ed55fbda8cc3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4FD5ED55FBDA8CC3,
        GROUP_NAME,
        "count_rust_0_2_behold_2_4fd5ed55fbda8cc3"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4fd5ed55fbda8cc3)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4fd5ed55fbda8cc3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4fd5ed55fbda8cc3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4fd5ed55fbda8cc3)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4fd5ed55fbda8cc3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4fd5ed55fbda8cc3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4fd5ed55fbda8cc3)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4fd5ed55fbda8cc3)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4fd5ed55fbda8cc3)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4fd5ed55fbda8cc3)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4fd5ed55fbda8cc3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4fd5ed55fbda8cc3)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4fd5ed55fbda8cc3)]
    fn rust_4fd5ed55fbda8cc3(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4fd5ed55fbda8cc3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4fd5ed55fbda8cc3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4FD5ED55FBDA8CC3,
        GROUP_NAME,
        "count_rust_0_2_behold_2_4fd5ed55fbda8cc3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4fd5ed55fbda8cc3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4fd5ed55fbda8cc3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4fd5ed55fbda8cc3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4fd5ed55fbda8cc3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4fd5ed55fbda8cc3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4fd5ed55fbda8cc3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4fd5ed55fbda8cc3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4fd5ed55fbda8cc3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4fd5ed55fbda8cc3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4fd5ed55fbda8cc3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4fd5ed55fbda8cc3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4fd5ed55fbda8cc3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4fd5ed55fbda8cc3)]
    fn reference_4fd5ed55fbda8cc3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4fd5ed55fbda8cc3"
        );
        std::hint::black_box(result)
    }
    fn setup_native_bce82a504d6d576b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_BCE82A504D6D576B,
        GROUP_NAME,
        "count_pcre_0_2_an_d_bce82a504d6d576b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_bce82a504d6d576b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_bce82a504d6d576b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_bce82a504d6d576b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_bce82a504d6d576b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_bce82a504d6d576b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_bce82a504d6d576b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_bce82a504d6d576b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_bce82a504d6d576b)]
    #[bench::space_run(args = (8usize), setup = setup_native_bce82a504d6d576b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_bce82a504d6d576b)]
    #[bench::alternating(args = (10usize), setup = setup_native_bce82a504d6d576b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_bce82a504d6d576b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_bce82a504d6d576b)]
    fn native_bce82a504d6d576b(input: support::Input) -> usize {
        let result = native_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_bce82a504d6d576b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_bce82a504d6d576b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_BCE82A504D6D576B,
        GROUP_NAME,
        "count_rust_0_2_an_d_bce82a504d6d576b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_bce82a504d6d576b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_bce82a504d6d576b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_bce82a504d6d576b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_bce82a504d6d576b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_bce82a504d6d576b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_bce82a504d6d576b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_bce82a504d6d576b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_bce82a504d6d576b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_bce82a504d6d576b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_bce82a504d6d576b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_bce82a504d6d576b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_bce82a504d6d576b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_bce82a504d6d576b)]
    fn rust_bce82a504d6d576b(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_bce82a504d6d576b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_bce82a504d6d576b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BCE82A504D6D576B,
        GROUP_NAME,
        "count_rust_0_2_an_d_bce82a504d6d576b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_bce82a504d6d576b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_bce82a504d6d576b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_bce82a504d6d576b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_bce82a504d6d576b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_bce82a504d6d576b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_bce82a504d6d576b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_bce82a504d6d576b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_bce82a504d6d576b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_bce82a504d6d576b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_bce82a504d6d576b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_bce82a504d6d576b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_bce82a504d6d576b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_bce82a504d6d576b)]
    fn reference_bce82a504d6d576b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_bce82a504d6d576b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_dafe91bdf5faa509(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_DAFE91BDF5FAA509,
        GROUP_NAME,
        "count_pcre_0_2_me17_d_dafe91bdf5faa509"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_dafe91bdf5faa509)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_dafe91bdf5faa509)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_dafe91bdf5faa509)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_dafe91bdf5faa509)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_dafe91bdf5faa509)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_dafe91bdf5faa509)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_dafe91bdf5faa509)]
    #[bench::zero_run(args = (7usize), setup = setup_native_dafe91bdf5faa509)]
    #[bench::space_run(args = (8usize), setup = setup_native_dafe91bdf5faa509)]
    #[bench::newline_run(args = (9usize), setup = setup_native_dafe91bdf5faa509)]
    #[bench::alternating(args = (10usize), setup = setup_native_dafe91bdf5faa509)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_dafe91bdf5faa509)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_dafe91bdf5faa509)]
    fn native_dafe91bdf5faa509(input: support::Input) -> usize {
        let result = native_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_dafe91bdf5faa509"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_dafe91bdf5faa509(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_DAFE91BDF5FAA509,
        GROUP_NAME,
        "count_rust_0_2_me17_d_dafe91bdf5faa509"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_dafe91bdf5faa509)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_dafe91bdf5faa509)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_dafe91bdf5faa509)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_dafe91bdf5faa509)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_dafe91bdf5faa509)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_dafe91bdf5faa509)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_dafe91bdf5faa509)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_dafe91bdf5faa509)]
    #[bench::space_run(args = (8usize), setup = setup_rust_dafe91bdf5faa509)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_dafe91bdf5faa509)]
    #[bench::alternating(args = (10usize), setup = setup_rust_dafe91bdf5faa509)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_dafe91bdf5faa509)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_dafe91bdf5faa509)]
    fn rust_dafe91bdf5faa509(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_dafe91bdf5faa509"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_dafe91bdf5faa509(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DAFE91BDF5FAA509,
        GROUP_NAME,
        "count_rust_0_2_me17_d_dafe91bdf5faa509"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_dafe91bdf5faa509)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_dafe91bdf5faa509)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_dafe91bdf5faa509)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_dafe91bdf5faa509)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_dafe91bdf5faa509)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_dafe91bdf5faa509)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_dafe91bdf5faa509)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_dafe91bdf5faa509)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_dafe91bdf5faa509)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_dafe91bdf5faa509)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_dafe91bdf5faa509)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_dafe91bdf5faa509)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_dafe91bdf5faa509)]
    fn reference_dafe91bdf5faa509(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_dafe91bdf5faa509"
        );
        std::hint::black_box(result)
    }
    fn setup_native_de2ce0f9ac8574fb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_DE2CE0F9AC8574FB,
        GROUP_NAME,
        "count_pcre_0_2_c_1_de2ce0f9ac8574fb"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_de2ce0f9ac8574fb)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_de2ce0f9ac8574fb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_de2ce0f9ac8574fb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_de2ce0f9ac8574fb)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_de2ce0f9ac8574fb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_de2ce0f9ac8574fb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_de2ce0f9ac8574fb)]
    #[bench::zero_run(args = (7usize), setup = setup_native_de2ce0f9ac8574fb)]
    #[bench::space_run(args = (8usize), setup = setup_native_de2ce0f9ac8574fb)]
    #[bench::newline_run(args = (9usize), setup = setup_native_de2ce0f9ac8574fb)]
    #[bench::alternating(args = (10usize), setup = setup_native_de2ce0f9ac8574fb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_de2ce0f9ac8574fb)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_de2ce0f9ac8574fb)]
    fn native_de2ce0f9ac8574fb(input: support::Input) -> usize {
        let result = native_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_de2ce0f9ac8574fb"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_de2ce0f9ac8574fb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_DE2CE0F9AC8574FB,
        GROUP_NAME,
        "count_rust_0_2_c_1_de2ce0f9ac8574fb"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_de2ce0f9ac8574fb)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_de2ce0f9ac8574fb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_de2ce0f9ac8574fb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_de2ce0f9ac8574fb)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_de2ce0f9ac8574fb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_de2ce0f9ac8574fb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_de2ce0f9ac8574fb)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_de2ce0f9ac8574fb)]
    #[bench::space_run(args = (8usize), setup = setup_rust_de2ce0f9ac8574fb)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_de2ce0f9ac8574fb)]
    #[bench::alternating(args = (10usize), setup = setup_rust_de2ce0f9ac8574fb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_de2ce0f9ac8574fb)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_de2ce0f9ac8574fb)]
    fn rust_de2ce0f9ac8574fb(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_de2ce0f9ac8574fb"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_de2ce0f9ac8574fb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DE2CE0F9AC8574FB,
        GROUP_NAME,
        "count_rust_0_2_c_1_de2ce0f9ac8574fb"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_de2ce0f9ac8574fb)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_de2ce0f9ac8574fb)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_de2ce0f9ac8574fb)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_de2ce0f9ac8574fb)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_de2ce0f9ac8574fb)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_de2ce0f9ac8574fb)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_de2ce0f9ac8574fb)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_de2ce0f9ac8574fb)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_de2ce0f9ac8574fb)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_de2ce0f9ac8574fb)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_de2ce0f9ac8574fb)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_de2ce0f9ac8574fb)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_de2ce0f9ac8574fb)]
    fn reference_de2ce0f9ac8574fb(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_de2ce0f9ac8574fb"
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
                criterion::BenchmarkId::new(NATIVE_E03FB235A3126AFC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e03fb235a3126afc(regime);
                    bencher.iter(|| native_e03fb235a3126afc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E03FB235A3126AFC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e03fb235a3126afc(regime);
                    bencher.iter(|| rust_e03fb235a3126afc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E03FB235A3126AFC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e03fb235a3126afc(regime);
                    bencher.iter(|| reference_e03fb235a3126afc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_43FAA9FC3DF0BE5C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_43faa9fc3df0be5c(regime);
                    bencher.iter(|| native_43faa9fc3df0be5c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_43FAA9FC3DF0BE5C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_43faa9fc3df0be5c(regime);
                    bencher.iter(|| rust_43faa9fc3df0be5c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_43FAA9FC3DF0BE5C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_43faa9fc3df0be5c(regime);
                    bencher.iter(|| reference_43faa9fc3df0be5c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F1CB1A2E0667EC22.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f1cb1a2e0667ec22(regime);
                    bencher.iter(|| native_f1cb1a2e0667ec22(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F1CB1A2E0667EC22.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f1cb1a2e0667ec22(regime);
                    bencher.iter(|| rust_f1cb1a2e0667ec22(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F1CB1A2E0667EC22.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f1cb1a2e0667ec22(regime);
                    bencher.iter(|| reference_f1cb1a2e0667ec22(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_0F54968B667FA109.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_0f54968b667fa109(regime);
                    bencher.iter(|| native_0f54968b667fa109(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0F54968B667FA109.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0f54968b667fa109(regime);
                    bencher.iter(|| rust_0f54968b667fa109(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0F54968B667FA109.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0f54968b667fa109(regime);
                    bencher.iter(|| reference_0f54968b667fa109(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_3240EEB97CA01648.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_3240eeb97ca01648(regime);
                    bencher.iter(|| native_3240eeb97ca01648(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3240EEB97CA01648.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3240eeb97ca01648(regime);
                    bencher.iter(|| rust_3240eeb97ca01648(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3240EEB97CA01648.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3240eeb97ca01648(regime);
                    bencher.iter(|| reference_3240eeb97ca01648(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_86AB5546BB918976.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_86ab5546bb918976(regime);
                    bencher.iter(|| native_86ab5546bb918976(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_86AB5546BB918976.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_86ab5546bb918976(regime);
                    bencher.iter(|| rust_86ab5546bb918976(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_86AB5546BB918976.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_86ab5546bb918976(regime);
                    bencher.iter(|| reference_86ab5546bb918976(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_32BF21EA7D0600B2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_32bf21ea7d0600b2(regime);
                    bencher.iter(|| native_32bf21ea7d0600b2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_32BF21EA7D0600B2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_32bf21ea7d0600b2(regime);
                    bencher.iter(|| rust_32bf21ea7d0600b2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_32BF21EA7D0600B2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_32bf21ea7d0600b2(regime);
                    bencher.iter(|| reference_32bf21ea7d0600b2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C167C8D68AFD4C8E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c167c8d68afd4c8e(regime);
                    bencher.iter(|| native_c167c8d68afd4c8e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C167C8D68AFD4C8E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c167c8d68afd4c8e(regime);
                    bencher.iter(|| rust_c167c8d68afd4c8e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C167C8D68AFD4C8E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c167c8d68afd4c8e(regime);
                    bencher.iter(|| reference_c167c8d68afd4c8e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_FC1258CC0E5AF960.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_fc1258cc0e5af960(regime);
                    bencher.iter(|| native_fc1258cc0e5af960(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FC1258CC0E5AF960.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_fc1258cc0e5af960(regime);
                    bencher.iter(|| rust_fc1258cc0e5af960(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FC1258CC0E5AF960.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_fc1258cc0e5af960(regime);
                    bencher.iter(|| reference_fc1258cc0e5af960(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_41F92DED9BE80F0E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_41f92ded9be80f0e(regime);
                    bencher.iter(|| native_41f92ded9be80f0e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_41F92DED9BE80F0E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_41f92ded9be80f0e(regime);
                    bencher.iter(|| rust_41f92ded9be80f0e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_41F92DED9BE80F0E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_41f92ded9be80f0e(regime);
                    bencher.iter(|| reference_41f92ded9be80f0e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_6DD33AD6E3447476.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_6dd33ad6e3447476(regime);
                    bencher.iter(|| native_6dd33ad6e3447476(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6DD33AD6E3447476.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6dd33ad6e3447476(regime);
                    bencher.iter(|| rust_6dd33ad6e3447476(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6DD33AD6E3447476.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6dd33ad6e3447476(regime);
                    bencher.iter(|| reference_6dd33ad6e3447476(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_CD6EC4B6FF07B557.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_cd6ec4b6ff07b557(regime);
                    bencher.iter(|| native_cd6ec4b6ff07b557(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CD6EC4B6FF07B557.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_cd6ec4b6ff07b557(regime);
                    bencher.iter(|| rust_cd6ec4b6ff07b557(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CD6EC4B6FF07B557.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_cd6ec4b6ff07b557(regime);
                    bencher.iter(|| reference_cd6ec4b6ff07b557(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A39D96BAED9A21C2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a39d96baed9a21c2(regime);
                    bencher.iter(|| native_a39d96baed9a21c2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A39D96BAED9A21C2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a39d96baed9a21c2(regime);
                    bencher.iter(|| rust_a39d96baed9a21c2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A39D96BAED9A21C2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a39d96baed9a21c2(regime);
                    bencher.iter(|| reference_a39d96baed9a21c2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_45937173D72C7AA3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_45937173d72c7aa3(regime);
                    bencher.iter(|| native_45937173d72c7aa3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_45937173D72C7AA3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_45937173d72c7aa3(regime);
                    bencher.iter(|| rust_45937173d72c7aa3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_45937173D72C7AA3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_45937173d72c7aa3(regime);
                    bencher.iter(|| reference_45937173d72c7aa3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_7A7D9BFC9C336371.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_7a7d9bfc9c336371(regime);
                    bencher.iter(|| native_7a7d9bfc9c336371(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7A7D9BFC9C336371.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7a7d9bfc9c336371(regime);
                    bencher.iter(|| rust_7a7d9bfc9c336371(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7A7D9BFC9C336371.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7a7d9bfc9c336371(regime);
                    bencher.iter(|| reference_7a7d9bfc9c336371(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_80B0E190AB6E1B35.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_80b0e190ab6e1b35(regime);
                    bencher.iter(|| native_80b0e190ab6e1b35(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_80B0E190AB6E1B35.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_80b0e190ab6e1b35(regime);
                    bencher.iter(|| rust_80b0e190ab6e1b35(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_80B0E190AB6E1B35.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_80b0e190ab6e1b35(regime);
                    bencher.iter(|| reference_80b0e190ab6e1b35(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F90DBFF5FDC69257.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f90dbff5fdc69257(regime);
                    bencher.iter(|| native_f90dbff5fdc69257(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F90DBFF5FDC69257.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f90dbff5fdc69257(regime);
                    bencher.iter(|| rust_f90dbff5fdc69257(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F90DBFF5FDC69257.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f90dbff5fdc69257(regime);
                    bencher.iter(|| reference_f90dbff5fdc69257(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_0738842C3CAA7BB5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_0738842c3caa7bb5(regime);
                    bencher.iter(|| native_0738842c3caa7bb5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0738842C3CAA7BB5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0738842c3caa7bb5(regime);
                    bencher.iter(|| rust_0738842c3caa7bb5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0738842C3CAA7BB5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0738842c3caa7bb5(regime);
                    bencher.iter(|| reference_0738842c3caa7bb5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_EBD54BA79D4F3DDF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ebd54ba79d4f3ddf(regime);
                    bencher.iter(|| native_ebd54ba79d4f3ddf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_EBD54BA79D4F3DDF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ebd54ba79d4f3ddf(regime);
                    bencher.iter(|| rust_ebd54ba79d4f3ddf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_EBD54BA79D4F3DDF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ebd54ba79d4f3ddf(regime);
                    bencher.iter(|| reference_ebd54ba79d4f3ddf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_07CBD7EB5235C306.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_07cbd7eb5235c306(regime);
                    bencher.iter(|| native_07cbd7eb5235c306(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_07CBD7EB5235C306.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_07cbd7eb5235c306(regime);
                    bencher.iter(|| rust_07cbd7eb5235c306(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_07CBD7EB5235C306.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_07cbd7eb5235c306(regime);
                    bencher.iter(|| reference_07cbd7eb5235c306(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5CF3AC4D45C5F36E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5cf3ac4d45c5f36e(regime);
                    bencher.iter(|| rust_5cf3ac4d45c5f36e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5CF3AC4D45C5F36E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5cf3ac4d45c5f36e(regime);
                    bencher.iter(|| reference_5cf3ac4d45c5f36e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_AA39D23CBB3ABFCE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_aa39d23cbb3abfce(regime);
                    bencher.iter(|| native_aa39d23cbb3abfce(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_AA39D23CBB3ABFCE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_aa39d23cbb3abfce(regime);
                    bencher.iter(|| rust_aa39d23cbb3abfce(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_AA39D23CBB3ABFCE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_aa39d23cbb3abfce(regime);
                    bencher.iter(|| reference_aa39d23cbb3abfce(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E5DE2D7729BACE30.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e5de2d7729bace30(regime);
                    bencher.iter(|| native_e5de2d7729bace30(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E5DE2D7729BACE30.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e5de2d7729bace30(regime);
                    bencher.iter(|| rust_e5de2d7729bace30(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E5DE2D7729BACE30.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e5de2d7729bace30(regime);
                    bencher.iter(|| reference_e5de2d7729bace30(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_3AE909316DEFC5B0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_3ae909316defc5b0(regime);
                    bencher.iter(|| native_3ae909316defc5b0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3AE909316DEFC5B0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3ae909316defc5b0(regime);
                    bencher.iter(|| rust_3ae909316defc5b0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3AE909316DEFC5B0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3ae909316defc5b0(regime);
                    bencher.iter(|| reference_3ae909316defc5b0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_6134BF9A2BFBAB44.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_6134bf9a2bfbab44(regime);
                    bencher.iter(|| native_6134bf9a2bfbab44(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6134BF9A2BFBAB44.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6134bf9a2bfbab44(regime);
                    bencher.iter(|| rust_6134bf9a2bfbab44(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6134BF9A2BFBAB44.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6134bf9a2bfbab44(regime);
                    bencher.iter(|| reference_6134bf9a2bfbab44(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_FFA3BC61528F41D0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ffa3bc61528f41d0(regime);
                    bencher.iter(|| native_ffa3bc61528f41d0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FFA3BC61528F41D0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ffa3bc61528f41d0(regime);
                    bencher.iter(|| rust_ffa3bc61528f41d0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FFA3BC61528F41D0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ffa3bc61528f41d0(regime);
                    bencher.iter(|| reference_ffa3bc61528f41d0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_713508701D72A4D8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_713508701d72a4d8(regime);
                    bencher.iter(|| native_713508701d72a4d8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_713508701D72A4D8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_713508701d72a4d8(regime);
                    bencher.iter(|| rust_713508701d72a4d8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_713508701D72A4D8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_713508701d72a4d8(regime);
                    bencher.iter(|| reference_713508701d72a4d8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B17537657A685887.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b17537657a685887(regime);
                    bencher.iter(|| native_b17537657a685887(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B17537657A685887.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b17537657a685887(regime);
                    bencher.iter(|| rust_b17537657a685887(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B17537657A685887.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b17537657a685887(regime);
                    bencher.iter(|| reference_b17537657a685887(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_4FD5ED55FBDA8CC3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_4fd5ed55fbda8cc3(regime);
                    bencher.iter(|| native_4fd5ed55fbda8cc3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4FD5ED55FBDA8CC3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4fd5ed55fbda8cc3(regime);
                    bencher.iter(|| rust_4fd5ed55fbda8cc3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4FD5ED55FBDA8CC3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4fd5ed55fbda8cc3(regime);
                    bencher.iter(|| reference_4fd5ed55fbda8cc3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_BCE82A504D6D576B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_bce82a504d6d576b(regime);
                    bencher.iter(|| native_bce82a504d6d576b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BCE82A504D6D576B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_bce82a504d6d576b(regime);
                    bencher.iter(|| rust_bce82a504d6d576b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BCE82A504D6D576B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_bce82a504d6d576b(regime);
                    bencher.iter(|| reference_bce82a504d6d576b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_DAFE91BDF5FAA509.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_dafe91bdf5faa509(regime);
                    bencher.iter(|| native_dafe91bdf5faa509(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DAFE91BDF5FAA509.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_dafe91bdf5faa509(regime);
                    bencher.iter(|| rust_dafe91bdf5faa509(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DAFE91BDF5FAA509.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_dafe91bdf5faa509(regime);
                    bencher.iter(|| reference_dafe91bdf5faa509(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_DE2CE0F9AC8574FB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_de2ce0f9ac8574fb(regime);
                    bencher.iter(|| native_de2ce0f9ac8574fb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DE2CE0F9AC8574FB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_de2ce0f9ac8574fb(regime);
                    bencher.iter(|| rust_de2ce0f9ac8574fb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DE2CE0F9AC8574FB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_de2ce0f9ac8574fb(regime);
                    bencher.iter(|| reference_de2ce0f9ac8574fb(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_E03FB235A3126AFC , RUST_E03FB235A3126AFC , REFERENCE_E03FB235A3126AFC , NATIVE_43FAA9FC3DF0BE5C , RUST_43FAA9FC3DF0BE5C , REFERENCE_43FAA9FC3DF0BE5C , NATIVE_F1CB1A2E0667EC22 , RUST_F1CB1A2E0667EC22 , REFERENCE_F1CB1A2E0667EC22 , NATIVE_0F54968B667FA109 , RUST_0F54968B667FA109 , REFERENCE_0F54968B667FA109 , NATIVE_3240EEB97CA01648 , RUST_3240EEB97CA01648 , REFERENCE_3240EEB97CA01648 , NATIVE_86AB5546BB918976 , RUST_86AB5546BB918976 , REFERENCE_86AB5546BB918976 , NATIVE_32BF21EA7D0600B2 , RUST_32BF21EA7D0600B2 , REFERENCE_32BF21EA7D0600B2 , NATIVE_C167C8D68AFD4C8E , RUST_C167C8D68AFD4C8E , REFERENCE_C167C8D68AFD4C8E , NATIVE_FC1258CC0E5AF960 , RUST_FC1258CC0E5AF960 , REFERENCE_FC1258CC0E5AF960 , NATIVE_41F92DED9BE80F0E , RUST_41F92DED9BE80F0E , REFERENCE_41F92DED9BE80F0E , NATIVE_6DD33AD6E3447476 , RUST_6DD33AD6E3447476 , REFERENCE_6DD33AD6E3447476 , NATIVE_CD6EC4B6FF07B557 , RUST_CD6EC4B6FF07B557 , REFERENCE_CD6EC4B6FF07B557 , NATIVE_A39D96BAED9A21C2 , RUST_A39D96BAED9A21C2 , REFERENCE_A39D96BAED9A21C2 , NATIVE_45937173D72C7AA3 , RUST_45937173D72C7AA3 , REFERENCE_45937173D72C7AA3 , NATIVE_7A7D9BFC9C336371 , RUST_7A7D9BFC9C336371 , REFERENCE_7A7D9BFC9C336371 , NATIVE_80B0E190AB6E1B35 , RUST_80B0E190AB6E1B35 , REFERENCE_80B0E190AB6E1B35 , NATIVE_F90DBFF5FDC69257 , RUST_F90DBFF5FDC69257 , REFERENCE_F90DBFF5FDC69257 , NATIVE_0738842C3CAA7BB5 , RUST_0738842C3CAA7BB5 , REFERENCE_0738842C3CAA7BB5 , NATIVE_EBD54BA79D4F3DDF , RUST_EBD54BA79D4F3DDF , REFERENCE_EBD54BA79D4F3DDF , NATIVE_07CBD7EB5235C306 , RUST_07CBD7EB5235C306 , REFERENCE_07CBD7EB5235C306 , RUST_5CF3AC4D45C5F36E , REFERENCE_5CF3AC4D45C5F36E , NATIVE_AA39D23CBB3ABFCE , RUST_AA39D23CBB3ABFCE , REFERENCE_AA39D23CBB3ABFCE , NATIVE_E5DE2D7729BACE30 , RUST_E5DE2D7729BACE30 , REFERENCE_E5DE2D7729BACE30 , NATIVE_3AE909316DEFC5B0 , RUST_3AE909316DEFC5B0 , REFERENCE_3AE909316DEFC5B0 , NATIVE_6134BF9A2BFBAB44 , RUST_6134BF9A2BFBAB44 , REFERENCE_6134BF9A2BFBAB44 , NATIVE_FFA3BC61528F41D0 , RUST_FFA3BC61528F41D0 , REFERENCE_FFA3BC61528F41D0 , NATIVE_713508701D72A4D8 , RUST_713508701D72A4D8 , REFERENCE_713508701D72A4D8 , NATIVE_B17537657A685887 , RUST_B17537657A685887 , REFERENCE_B17537657A685887 , NATIVE_4FD5ED55FBDA8CC3 , RUST_4FD5ED55FBDA8CC3 , REFERENCE_4FD5ED55FBDA8CC3 , NATIVE_BCE82A504D6D576B , RUST_BCE82A504D6D576B , REFERENCE_BCE82A504D6D576B , NATIVE_DAFE91BDF5FAA509 , RUST_DAFE91BDF5FAA509 , REFERENCE_DAFE91BDF5FAA509 , NATIVE_DE2CE0F9AC8574FB , RUST_DE2CE0F9AC8574FB , REFERENCE_DE2CE0F9AC8574FB] , } , } ,);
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
