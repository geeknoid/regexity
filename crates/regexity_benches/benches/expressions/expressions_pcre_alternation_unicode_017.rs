//! Count workloads for related pcre expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_pcre_alternation_unicode_017";
regexity::regex!(
    Native0,
    "; {0,2}((?:FONE|QUANTUM|INSIGNIA) \\d+[^;/]{0,100}|PLAYTAB)(?: Build|\\) AppleWebKit)",
    dialect = Pcre
);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(
    Rust0,
    "; {0,2}((?:FONE|QUANTUM|INSIGNIA) \\d+[^;/]{0,100}|PLAYTAB)(?: Build|\\) AppleWebKit)",
    dialect = Rust
);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(
    Native1,
    "; {0,2}((?:CSL_Spice|Spice|SPICE|CSL)[ _\\-]?|)([Mm][Ii])([ _\\-]|)(\\d{3}[^;/]*)(?: Build|\\) AppleWebKit)",
    dialect = Pcre
);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(
    Rust1,
    "; {0,2}((?:CSL_Spice|Spice|SPICE|CSL)[ _\\-]?|)([Mm][Ii])([ _\\-]|)(\\d{3}[^;/]*)(?: Build|\\) AppleWebKit)",
    dialect = Rust
);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(
    Native2,
    "; {0,2}((?:SK|ST|E|X|LT|MK|MT|WT)\\d{2}[a-z0-9]*(?:-o|)|R800i|U20i) Build",
    dialect = Pcre
);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(
    Rust2,
    "; {0,2}((?:SK|ST|E|X|LT|MK|MT|WT)\\d{2}[a-z0-9]*(?:-o|)|R800i|U20i) Build",
    dialect = Rust
);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(
    Native3,
    "; {0,2}(Motorola MOT-|Motorola[ _\\-]|MOT\\-?)([^;/]{1,100}) Build",
    dialect = Pcre
);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(
    Rust3,
    "; {0,2}(Motorola MOT-|Motorola[ _\\-]|MOT\\-?)([^;/]{1,100}) Build",
    dialect = Rust
);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(
    Native4,
    "; {0,2}(A555|A85[34][^;/]*|A95[356]|ME[58]\\d{2}\\+?|ME600|ME632|ME722|MB\\d{3}\\+?|MT680|MT710|MT870|MT887|MT917|WX435|WX453|WX44[25]|XT\\d{3,4}[A-Z\\+]*|CL[iI]Q|CL[iI]Q XT) Build",
    dialect = Pcre
);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(
    Rust4,
    "; {0,2}(A555|A85[34][^;/]*|A95[356]|ME[58]\\d{2}\\+?|ME600|ME632|ME722|MB\\d{3}\\+?|MT680|MT710|MT870|MT887|MT917|WX435|WX453|WX44[25]|XT\\d{3,4}[A-Z\\+]*|CL[iI]Q|CL[iI]Q XT) Build",
    dialect = Rust
);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(
    Native5,
    "; {0,2}(OP110|OliPad[^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
    dialect = Pcre
);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(
    Rust5,
    "; {0,2}(OP110|OliPad[^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
    dialect = Rust
);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(
    Native6,
    "; {0,2}(IS06|IS\\d{2}PT)(?: Build|\\) AppleWebKit)",
    dialect = Pcre
);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(
    Rust6,
    "; {0,2}(IS06|IS\\d{2}PT)(?: Build|\\) AppleWebKit)",
    dialect = Rust
);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(
    Native7,
    "; {0,2}(GenxDroid7|MSD7.{0,200}?|AX\\d.{0,200}?|Tab 701|Tab 722)(?: Build|\\) AppleWebKit)",
    dialect = Pcre
);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(
    Rust7,
    "; {0,2}(GenxDroid7|MSD7.{0,200}?|AX\\d.{0,200}?|Tab 701|Tab 722)(?: Build|\\) AppleWebKit)",
    dialect = Rust
);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(
    Native8,
    "; {0,2}(SAMSUNG-|)(GT\\-[BINPS]\\d{4}[^\\/]{0,50})(\\/[^ ]{0,50}) Build",
    dialect = Pcre
);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(
    Rust8,
    "; {0,2}(SAMSUNG-|)(GT\\-[BINPS]\\d{4}[^\\/]{0,50})(\\/[^ ]{0,50}) Build",
    dialect = Rust
);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(
    Native9,
    "; {0,2}(Advent |)(Vega(?:Bean|Comb|)).{0,200}?(?: Build|\\) AppleWebKit)",
    dialect = Pcre
);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(
    Rust9,
    "; {0,2}(Advent |)(Vega(?:Bean|Comb|)).{0,200}?(?: Build|\\) AppleWebKit)",
    dialect = Rust
);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(
    Native10,
    "; {0,2}(Ainol |)((?:NOVO|[Nn]ovo)[^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
    dialect = Pcre
);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(
    Rust10,
    "; {0,2}(Ainol |)((?:NOVO|[Nn]ovo)[^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
    dialect = Rust
);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(
    Native11,
    "; {0,2}(MODECOM |)(FreeTab) ?([^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
    dialect = Pcre
);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(
    Rust11,
    "; {0,2}(MODECOM |)(FreeTab) ?([^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
    dialect = Rust
);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(
    Native12,
    "; {0,2}(Acer |ACER )([^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
    dialect = Pcre
);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(
    Rust12,
    "; {0,2}(Acer |ACER )([^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
    dialect = Rust
);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(
    Native13,
    "; {0,2}(SAMSUNG |Samsung )([^\\/]{0,50})\\/[^ ]{0,50} Build/",
    dialect = Pcre
);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(
    Rust13,
    "; {0,2}(SAMSUNG |Samsung )([^\\/]{0,50})\\/[^ ]{0,50} Build/",
    dialect = Rust
);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(
    Native14,
    "; {0,2}(Excite|ICE)[ _](\\d+[^;/]{0,100}?)(?: Build|\\) AppleWebKit)",
    dialect = Pcre
);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(
    Rust14,
    "; {0,2}(Excite|ICE)[ _](\\d+[^;/]{0,100}?)(?: Build|\\) AppleWebKit)",
    dialect = Rust
);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(
    Native15,
    "; {0,2}(Cloudfone|CloudPad)[ _]([^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
    dialect = Pcre
);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(
    Rust15,
    "; {0,2}(Cloudfone|CloudPad)[ _]([^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
    dialect = Rust
);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(
    Native16,
    "; {0,2}(JOYPAD|Joypad)[ _]([^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
    dialect = Pcre
);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(
    Rust16,
    "; {0,2}(JOYPAD|Joypad)[ _]([^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
    dialect = Rust
);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(
    Native17,
    "; {0,2}(CROSS|Cross)[ _\\-]([^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
    dialect = Pcre
);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(
    Rust17,
    "; {0,2}(CROSS|Cross)[ _\\-]([^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
    dialect = Rust
);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(
    Native18,
    "; {0,2}(Fly|FLY)[ _](IQ[^;]{1,100}?|F[34]\\d+[^;]{0,100}?);?(?: Build|\\) AppleWebKit)",
    dialect = Pcre
);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(
    Rust18,
    "; {0,2}(Fly|FLY)[ _](IQ[^;]{1,100}?|F[34]\\d+[^;]{0,100}?);?(?: Build|\\) AppleWebKit)",
    dialect = Rust
);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(
    Native19,
    "; {0,2}(Enot|ENOT)[ -]?([^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
    dialect = Pcre
);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(
    Rust19,
    "; {0,2}(Enot|ENOT)[ -]?([^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
    dialect = Rust
);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(
    Native20,
    "\\(Mobile; ALCATEL ?(One|ONE) ?(Touch|TOUCH) ?([^;/]{1,100}?)(?:/[^;]{1,200}|); rv:[^\\)]{1,200}\\) Gecko/[^\\/]{1,200} Firefox/",
    dialect = Pcre
);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(
    Rust20,
    "\\(Mobile; ALCATEL ?(One|ONE) ?(Touch|TOUCH) ?([^;/]{1,100}?)(?:/[^;]{1,200}|); rv:[^\\)]{1,200}\\) Gecko/[^\\/]{1,200} Firefox/",
    dialect = Rust
);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(
    Native21,
    "ArcGIS\\.?(iOS|Android)-\\d+\\.\\d+(?:\\.\\d+|)(?:[^\\/]{1,50}|)\\/(\\d+)(?:\\.(\\d+)(?:\\.(\\d+)|)|)",
    dialect = Pcre
);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(
    Rust21,
    "ArcGIS\\.?(iOS|Android)-\\d+\\.\\d+(?:\\.\\d+|)(?:[^\\/]{1,50}|)\\/(\\d+)(?:\\.(\\d+)(?:\\.(\\d+)|)|)",
    dialect = Rust
);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(
    Native22,
    "; {0,2}(WF7C|WF10C|SBT[^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
    dialect = Pcre
);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(
    Rust22,
    "; {0,2}(WF7C|WF10C|SBT[^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
    dialect = Rust
);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(
    Native23,
    "; {0,2}(101DL|GS01|Streak Pro[^;/]{0,100})(?: Build|\\) AppleWebKit)",
    dialect = Pcre
);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(
    Rust23,
    "; {0,2}(101DL|GS01|Streak Pro[^;/]{0,100})(?: Build|\\) AppleWebKit)",
    dialect = Rust
);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(
    Native24,
    "; {0,2}(HUAWEI |Huawei-|)([UY][^;/]{1,100}) Build/(?:Huawei|HUAWEI)([UY][^\\);]+)\\)",
    dialect = Pcre
);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(
    Rust24,
    "; {0,2}(HUAWEI |Huawei-|)([UY][^;/]{1,100}) Build/(?:Huawei|HUAWEI)([UY][^\\);]+)\\)",
    dialect = Rust
);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(
    Native25,
    "; {0,2}(SAMSUNG |Samsung |)((?:Galaxy (?:Note II|S\\d)|GT-I9082|GT-I9205|GT-N7\\d{3}|SM-N9005)[^;/]{0,100})\\/?[^;/]{0,50} Build/",
    dialect = Pcre
);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(
    Rust25,
    "; {0,2}(SAMSUNG |Samsung |)((?:Galaxy (?:Note II|S\\d)|GT-I9082|GT-I9205|GT-N7\\d{3}|SM-N9005)[^;/]{0,100})\\/?[^;/]{0,50} Build/",
    dialect = Rust
);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(
    Native26,
    "; {0,2}(IS01|IS03|IS05|IS\\d{2}SH)(?: Build|\\) AppleWebKit)",
    dialect = Pcre
);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(
    Rust26,
    "; {0,2}(IS01|IS03|IS05|IS\\d{2}SH)(?: Build|\\) AppleWebKit)",
    dialect = Rust
);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(
    Native27,
    "; {0,2}(A19|A19Q|A105|A107[^;/\\)]*) ?(?:Build|;|\\))",
    dialect = Pcre
);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(
    Rust27,
    "; {0,2}(A19|A19Q|A105|A107[^;/\\)]*) ?(?:Build|;|\\))",
    dialect = Rust
);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(
    Native28,
    "ArcGIS\\.?(iOS|Android|NET|Qt)(?:-|\\.)(\\d+)\\.(\\d+)(?:\\.(\\d+)|)",
    dialect = Pcre
);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(
    Rust28,
    "ArcGIS\\.?(iOS|Android|NET|Qt)(?:-|\\.)(\\d+)\\.(\\d+)(?:\\.(\\d+)|)",
    dialect = Rust
);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(
    Native29,
    "; {0,2}(A6277|ADR6200|ADR6300|ADR6350|ADR6400[A-Z]*|ADR6425[A-Z]*|APX515CKT|ARIA|Desire[^_ ]*|Dream|EndeavorU|Eris|Evo|Flyer|HD2|Hero|HERO200|Hero CDMA|HTL21|Incredible|Inspire[A-Z0-9]*|Legend|Liberty|Nexus ?(?:One|HD2)|One|One S C2|One[ _]?(?:S|V|X\\+?)\\w*|PC36100|PG06100|PG86100|S31HT|Sensation|Wildfire)(?: Build|[/;\\(\\)])",
    dialect = Pcre
);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(
    Rust29,
    "; {0,2}(A6277|ADR6200|ADR6300|ADR6350|ADR6400[A-Z]*|ADR6425[A-Z]*|APX515CKT|ARIA|Desire[^_ ]*|Dream|EndeavorU|Eris|Evo|Flyer|HD2|Hero|HERO200|Hero CDMA|HTL21|Incredible|Inspire[A-Z0-9]*|Legend|Liberty|Nexus ?(?:One|HD2)|One|One S C2|One[ _]?(?:S|V|X\\+?)\\w*|PC36100|PG06100|PG86100|S31HT|Sensation|Wildfire)(?: Build|[/;\\(\\)])",
    dialect = Rust
);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(
    Native30,
    "; {0,2}(ADR6200|ADR6400L|ADR6425LVW|Amaze|DesireS?|EndeavorU|Eris|EVO|Evo\\d[A-Z]+|HD2|IncredibleS?|Inspire[A-Z0-9]*|Sensation[A-Z0-9]*|Wildfire)[ _-](.{1,200}?)(?:[/;\\)]|Build|MIUI|1\\.0)",
    dialect = Pcre
);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(
    Rust30,
    "; {0,2}(ADR6200|ADR6400L|ADR6425LVW|Amaze|DesireS?|EndeavorU|Eris|EVO|Evo\\d[A-Z]+|HD2|IncredibleS?|Inspire[A-Z0-9]*|Sensation[A-Z0-9]*|Wildfire)[ _-](.{1,200}?)(?:[/;\\)]|Build|MIUI|1\\.0)",
    dialect = Rust
);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(
    Native31,
    "BODY\\[HEADER\\.FIELDS \\(\"?(FROM|REPLY-TO|SENDER|TO|SUBJECT)\"?\\)\\] (.*)",
    dialect = Pcre
);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(
    Rust31,
    "BODY\\[HEADER\\.FIELDS \\(\"?(FROM|REPLY-TO|SENDER|TO|SUBJECT)\"?\\)\\] (.*)",
    dialect = Rust
);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 3787usize,
        id: "4774c1fbd0eae476",
        pattern: "; {0,2}((?:FONE|QUANTUM|INSIGNIA) \\d+[^;/]{0,100}|PLAYTAB)(?: Build|\\) AppleWebKit)",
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
        index: 3784usize,
        id: "d188034c7e127272",
        pattern: "; {0,2}((?:CSL_Spice|Spice|SPICE|CSL)[ _\\-]?|)([Mm][Ii])([ _\\-]|)(\\d{3}[^;/]*)(?: Build|\\) AppleWebKit)",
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
        index: 3796usize,
        id: "91774b260aef4786",
        pattern: "; {0,2}((?:SK|ST|E|X|LT|MK|MT|WT)\\d{2}[a-z0-9]*(?:-o|)|R800i|U20i) Build",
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
        index: 4012usize,
        id: "17322805bf2aa759",
        pattern: "; {0,2}(Motorola MOT-|Motorola[ _\\-]|MOT\\-?)([^;/]{1,100}) Build",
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
        index: 3874usize,
        id: "7a07971a6c540e32",
        pattern: "; {0,2}(A555|A85[34][^;/]*|A95[356]|ME[58]\\d{2}\\+?|ME600|ME632|ME722|MB\\d{3}\\+?|MT680|MT710|MT870|MT887|MT917|WX435|WX453|WX44[25]|XT\\d{3,4}[A-Z\\+]*|CL[iI]Q|CL[iI]Q XT) Build",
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
        index: 4024usize,
        id: "e84df81a0547d685",
        pattern: "; {0,2}(OP110|OliPad[^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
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
        index: 3956usize,
        id: "8de52455148148c0",
        pattern: "; {0,2}(IS06|IS\\d{2}PT)(?: Build|\\) AppleWebKit)",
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
        index: 3936usize,
        id: "b3b8a16331232744",
        pattern: "; {0,2}(GenxDroid7|MSD7.{0,200}?|AX\\d.{0,200}?|Tab 701|Tab 722)(?: Build|\\) AppleWebKit)",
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
        index: 4048usize,
        id: "b54f064e72402aae",
        pattern: "; {0,2}(SAMSUNG-|)(GT\\-[BINPS]\\d{4}[^\\/]{0,50})(\\/[^ ]{0,50}) Build",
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
        index: 3891usize,
        id: "03f8d6e1f7a57dc2",
        pattern: "; {0,2}(Advent |)(Vega(?:Bean|Comb|)).{0,200}?(?: Build|\\) AppleWebKit)",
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
        index: 3892usize,
        id: "6485fc6d8bc16e83",
        pattern: "; {0,2}(Ainol |)((?:NOVO|[Nn]ovo)[^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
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
        index: 4001usize,
        id: "7b6fd485f34b3c0f",
        pattern: "; {0,2}(MODECOM |)(FreeTab) ?([^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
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
        index: 3890usize,
        id: "cb2a04f80863928c",
        pattern: "; {0,2}(Acer |ACER )([^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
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
        index: 4046usize,
        id: "588687ea6809c049",
        pattern: "; {0,2}(SAMSUNG |Samsung )([^\\/]{0,50})\\/[^ ]{0,50} Build/",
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
        index: 3920usize,
        id: "6c435379b7377dde",
        pattern: "; {0,2}(Excite|ICE)[ _](\\d+[^;/]{0,100}?)(?: Build|\\) AppleWebKit)",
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
        index: 3909usize,
        id: "09097b4a07eb1146",
        pattern: "; {0,2}(Cloudfone|CloudPad)[ _]([^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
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
        index: 3979usize,
        id: "1db1311855f10935",
        pattern: "; {0,2}(JOYPAD|Joypad)[ _]([^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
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
        index: 3905usize,
        id: "604888438e206de6",
        pattern: "; {0,2}(CROSS|Cross)[ _\\-]([^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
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
        index: 3925usize,
        id: "542df06bda6c449d",
        pattern: "; {0,2}(Fly|FLY)[ _](IQ[^;]{1,100}?|F[34]\\d+[^;]{0,100}?);?(?: Build|\\) AppleWebKit)",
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
        index: 3919usize,
        id: "9783e97bfb90b628",
        pattern: "; {0,2}(Enot|ENOT)[ -]?([^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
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
        index: 6510usize,
        id: "2d671b25118ac3f0",
        pattern: "\\(Mobile; ALCATEL ?(One|ONE) ?(Touch|TOUCH) ?([^;/]{1,100}?)(?:/[^;]{1,200}|); rv:[^\\)]{1,200}\\) Gecko/[^\\/]{1,200} Firefox/",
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
        index: 4634usize,
        id: "2ade146dfc86353e",
        pattern: "ArcGIS\\.?(iOS|Android)-\\d+\\.\\d+(?:\\.\\d+|)(?:[^\\/]{1,50}|)\\/(\\d+)(?:\\.(\\d+)(?:\\.(\\d+)|)|)",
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
        index: 4105usize,
        id: "bbdf5a99ea595ed0",
        pattern: "; {0,2}(WF7C|WF10C|SBT[^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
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
        index: 3808usize,
        id: "75860da86d853f85",
        pattern: "; {0,2}(101DL|GS01|Streak Pro[^;/]{0,100})(?: Build|\\) AppleWebKit)",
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
        index: 3943usize,
        id: "861b76399bac5d17",
        pattern: "; {0,2}(HUAWEI |Huawei-|)([UY][^;/]{1,100}) Build/(?:Huawei|HUAWEI)([UY][^\\);]+)\\)",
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
        index: 4047usize,
        id: "f3169971211d9976",
        pattern: "; {0,2}(SAMSUNG |Samsung |)((?:Galaxy (?:Note II|S\\d)|GT-I9082|GT-I9205|GT-N7\\d{3}|SM-N9005)[^;/]{0,100})\\/?[^;/]{0,50} Build/",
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
        index: 3954usize,
        id: "35607e1e938edb02",
        pattern: "; {0,2}(IS01|IS03|IS05|IS\\d{2}SH)(?: Build|\\) AppleWebKit)",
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
        index: 3869usize,
        id: "c444cc8c8a166964",
        pattern: "; {0,2}(A19|A19Q|A105|A107[^;/\\)]*) ?(?:Build|;|\\))",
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
        index: 4635usize,
        id: "3f4ca55a2a95ab7b",
        pattern: "ArcGIS\\.?(iOS|Android|NET|Qt)(?:-|\\.)(\\d+)\\.(\\d+)(?:\\.(\\d+)|)",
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
        index: 3875usize,
        id: "b045721c1016c4ea",
        pattern: "; {0,2}(A6277|ADR6200|ADR6300|ADR6350|ADR6400[A-Z]*|ADR6425[A-Z]*|APX515CKT|ARIA|Desire[^_ ]*|Dream|EndeavorU|Eris|Evo|Flyer|HD2|Hero|HERO200|Hero CDMA|HTL21|Incredible|Inspire[A-Z0-9]*|Legend|Liberty|Nexus ?(?:One|HD2)|One|One S C2|One[ _]?(?:S|V|X\\+?)\\w*|PC36100|PG06100|PG86100|S31HT|Sensation|Wildfire)(?: Build|[/;\\(\\)])",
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
        index: 3877usize,
        id: "43168a49f0da2b31",
        pattern: "; {0,2}(ADR6200|ADR6400L|ADR6425LVW|Amaze|DesireS?|EndeavorU|Eris|EVO|Evo\\d[A-Z]+|HD2|IncredibleS?|Inspire[A-Z0-9]*|Sensation[A-Z0-9]*|Wildfire)[ _-](.{1,200}?)(?:[/;\\)]|Build|MIUI|1\\.0)",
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
        index: 4656usize,
        id: "a4051bd6143bf5f6",
        pattern: "BODY\\[HEADER\\.FIELDS \\(\"?(FROM|REPLY-TO|SENDER|TO|SUBJECT)\"?\\)\\] (.*)",
        engine: "PHP PCRE2",
        url: "https://github.com/roundcube/roundcubemail/blob/3283b0e9e86f38e73d8f3736857d48ab9c175867/program/lib/Roundcube/rcube_imap_generic.php",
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
    fn setup_native_4774c1fbd0eae476(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_4774C1FBD0EAE476,
        GROUP_NAME,
        "count_pcre_0_2_fone_quantum_4774c1fbd0eae476"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_4774c1fbd0eae476)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_4774c1fbd0eae476)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_4774c1fbd0eae476)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_4774c1fbd0eae476)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_4774c1fbd0eae476)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_4774c1fbd0eae476)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_4774c1fbd0eae476)]
    #[bench::zero_run(args = (7usize), setup = setup_native_4774c1fbd0eae476)]
    #[bench::space_run(args = (8usize), setup = setup_native_4774c1fbd0eae476)]
    #[bench::newline_run(args = (9usize), setup = setup_native_4774c1fbd0eae476)]
    #[bench::alternating(args = (10usize), setup = setup_native_4774c1fbd0eae476)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_4774c1fbd0eae476)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_4774c1fbd0eae476)]
    fn native_4774c1fbd0eae476(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_4774c1fbd0eae476"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4774c1fbd0eae476(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4774C1FBD0EAE476,
        GROUP_NAME,
        "count_rust_0_2_fone_quantum_4774c1fbd0eae476"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4774c1fbd0eae476)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4774c1fbd0eae476)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4774c1fbd0eae476)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4774c1fbd0eae476)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4774c1fbd0eae476)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4774c1fbd0eae476)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4774c1fbd0eae476)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4774c1fbd0eae476)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4774c1fbd0eae476)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4774c1fbd0eae476)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4774c1fbd0eae476)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4774c1fbd0eae476)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4774c1fbd0eae476)]
    fn rust_4774c1fbd0eae476(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4774c1fbd0eae476"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4774c1fbd0eae476(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4774C1FBD0EAE476,
        GROUP_NAME,
        "count_rust_0_2_fone_quantum_4774c1fbd0eae476"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4774c1fbd0eae476)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4774c1fbd0eae476)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4774c1fbd0eae476)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4774c1fbd0eae476)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4774c1fbd0eae476)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4774c1fbd0eae476)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4774c1fbd0eae476)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4774c1fbd0eae476)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4774c1fbd0eae476)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4774c1fbd0eae476)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4774c1fbd0eae476)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4774c1fbd0eae476)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4774c1fbd0eae476)]
    fn reference_4774c1fbd0eae476(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4774c1fbd0eae476"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d188034c7e127272(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D188034C7E127272,
        GROUP_NAME,
        "count_pcre_0_2_csl_spice_d188034c7e127272"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d188034c7e127272)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d188034c7e127272)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d188034c7e127272)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d188034c7e127272)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d188034c7e127272)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d188034c7e127272)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d188034c7e127272)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d188034c7e127272)]
    #[bench::space_run(args = (8usize), setup = setup_native_d188034c7e127272)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d188034c7e127272)]
    #[bench::alternating(args = (10usize), setup = setup_native_d188034c7e127272)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d188034c7e127272)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d188034c7e127272)]
    fn native_d188034c7e127272(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d188034c7e127272"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d188034c7e127272(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D188034C7E127272,
        GROUP_NAME,
        "count_rust_0_2_csl_spice_d188034c7e127272"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d188034c7e127272)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d188034c7e127272)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d188034c7e127272)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d188034c7e127272)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d188034c7e127272)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d188034c7e127272)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d188034c7e127272)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d188034c7e127272)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d188034c7e127272)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d188034c7e127272)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d188034c7e127272)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d188034c7e127272)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d188034c7e127272)]
    fn rust_d188034c7e127272(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d188034c7e127272"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d188034c7e127272(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D188034C7E127272,
        GROUP_NAME,
        "count_rust_0_2_csl_spice_d188034c7e127272"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d188034c7e127272)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d188034c7e127272)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d188034c7e127272)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d188034c7e127272)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d188034c7e127272)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d188034c7e127272)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d188034c7e127272)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d188034c7e127272)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d188034c7e127272)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d188034c7e127272)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d188034c7e127272)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d188034c7e127272)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d188034c7e127272)]
    fn reference_d188034c7e127272(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d188034c7e127272"
        );
        std::hint::black_box(result)
    }
    fn setup_native_91774b260aef4786(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_91774B260AEF4786,
        GROUP_NAME,
        "count_pcre_0_2_sk_st_91774b260aef4786"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_91774b260aef4786)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_91774b260aef4786)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_91774b260aef4786)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_91774b260aef4786)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_91774b260aef4786)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_91774b260aef4786)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_91774b260aef4786)]
    #[bench::zero_run(args = (7usize), setup = setup_native_91774b260aef4786)]
    #[bench::space_run(args = (8usize), setup = setup_native_91774b260aef4786)]
    #[bench::newline_run(args = (9usize), setup = setup_native_91774b260aef4786)]
    #[bench::alternating(args = (10usize), setup = setup_native_91774b260aef4786)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_91774b260aef4786)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_91774b260aef4786)]
    fn native_91774b260aef4786(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_91774b260aef4786"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_91774b260aef4786(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_91774B260AEF4786,
        GROUP_NAME,
        "count_rust_0_2_sk_st_91774b260aef4786"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_91774b260aef4786)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_91774b260aef4786)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_91774b260aef4786)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_91774b260aef4786)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_91774b260aef4786)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_91774b260aef4786)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_91774b260aef4786)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_91774b260aef4786)]
    #[bench::space_run(args = (8usize), setup = setup_rust_91774b260aef4786)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_91774b260aef4786)]
    #[bench::alternating(args = (10usize), setup = setup_rust_91774b260aef4786)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_91774b260aef4786)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_91774b260aef4786)]
    fn rust_91774b260aef4786(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_91774b260aef4786"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_91774b260aef4786(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_91774B260AEF4786,
        GROUP_NAME,
        "count_rust_0_2_sk_st_91774b260aef4786"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_91774b260aef4786)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_91774b260aef4786)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_91774b260aef4786)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_91774b260aef4786)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_91774b260aef4786)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_91774b260aef4786)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_91774b260aef4786)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_91774b260aef4786)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_91774b260aef4786)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_91774b260aef4786)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_91774b260aef4786)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_91774b260aef4786)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_91774b260aef4786)]
    fn reference_91774b260aef4786(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_91774b260aef4786"
        );
        std::hint::black_box(result)
    }
    fn setup_native_17322805bf2aa759(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_17322805BF2AA759,
        GROUP_NAME,
        "count_pcre_0_2_motorola_mot_17322805bf2aa759"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_17322805bf2aa759)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_17322805bf2aa759)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_17322805bf2aa759)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_17322805bf2aa759)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_17322805bf2aa759)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_17322805bf2aa759)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_17322805bf2aa759)]
    #[bench::zero_run(args = (7usize), setup = setup_native_17322805bf2aa759)]
    #[bench::space_run(args = (8usize), setup = setup_native_17322805bf2aa759)]
    #[bench::newline_run(args = (9usize), setup = setup_native_17322805bf2aa759)]
    #[bench::alternating(args = (10usize), setup = setup_native_17322805bf2aa759)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_17322805bf2aa759)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_17322805bf2aa759)]
    fn native_17322805bf2aa759(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_17322805bf2aa759"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_17322805bf2aa759(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_17322805BF2AA759,
        GROUP_NAME,
        "count_rust_0_2_motorola_mot_17322805bf2aa759"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_17322805bf2aa759)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_17322805bf2aa759)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_17322805bf2aa759)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_17322805bf2aa759)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_17322805bf2aa759)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_17322805bf2aa759)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_17322805bf2aa759)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_17322805bf2aa759)]
    #[bench::space_run(args = (8usize), setup = setup_rust_17322805bf2aa759)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_17322805bf2aa759)]
    #[bench::alternating(args = (10usize), setup = setup_rust_17322805bf2aa759)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_17322805bf2aa759)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_17322805bf2aa759)]
    fn rust_17322805bf2aa759(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_17322805bf2aa759"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_17322805bf2aa759(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_17322805BF2AA759,
        GROUP_NAME,
        "count_rust_0_2_motorola_mot_17322805bf2aa759"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_17322805bf2aa759)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_17322805bf2aa759)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_17322805bf2aa759)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_17322805bf2aa759)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_17322805bf2aa759)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_17322805bf2aa759)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_17322805bf2aa759)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_17322805bf2aa759)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_17322805bf2aa759)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_17322805bf2aa759)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_17322805bf2aa759)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_17322805bf2aa759)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_17322805bf2aa759)]
    fn reference_17322805bf2aa759(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_17322805bf2aa759"
        );
        std::hint::black_box(result)
    }
    fn setup_native_7a07971a6c540e32(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_7A07971A6C540E32,
        GROUP_NAME,
        "count_pcre_0_2_a555_a85_7a07971a6c540e32"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_7a07971a6c540e32)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_7a07971a6c540e32)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_7a07971a6c540e32)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_7a07971a6c540e32)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_7a07971a6c540e32)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_7a07971a6c540e32)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_7a07971a6c540e32)]
    #[bench::zero_run(args = (7usize), setup = setup_native_7a07971a6c540e32)]
    #[bench::space_run(args = (8usize), setup = setup_native_7a07971a6c540e32)]
    #[bench::newline_run(args = (9usize), setup = setup_native_7a07971a6c540e32)]
    #[bench::alternating(args = (10usize), setup = setup_native_7a07971a6c540e32)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_7a07971a6c540e32)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_7a07971a6c540e32)]
    fn native_7a07971a6c540e32(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_7a07971a6c540e32"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7a07971a6c540e32(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7A07971A6C540E32,
        GROUP_NAME,
        "count_rust_0_2_a555_a85_7a07971a6c540e32"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7a07971a6c540e32)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7a07971a6c540e32)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7a07971a6c540e32)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7a07971a6c540e32)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7a07971a6c540e32)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7a07971a6c540e32)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7a07971a6c540e32)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7a07971a6c540e32)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7a07971a6c540e32)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7a07971a6c540e32)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7a07971a6c540e32)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7a07971a6c540e32)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7a07971a6c540e32)]
    fn rust_7a07971a6c540e32(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7a07971a6c540e32"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7a07971a6c540e32(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7A07971A6C540E32,
        GROUP_NAME,
        "count_rust_0_2_a555_a85_7a07971a6c540e32"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7a07971a6c540e32)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7a07971a6c540e32)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7a07971a6c540e32)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7a07971a6c540e32)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7a07971a6c540e32)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7a07971a6c540e32)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7a07971a6c540e32)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7a07971a6c540e32)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7a07971a6c540e32)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7a07971a6c540e32)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7a07971a6c540e32)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7a07971a6c540e32)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7a07971a6c540e32)]
    fn reference_7a07971a6c540e32(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7a07971a6c540e32"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e84df81a0547d685(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E84DF81A0547D685,
        GROUP_NAME,
        "count_pcre_0_2_op110_olipad_e84df81a0547d685"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e84df81a0547d685)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e84df81a0547d685)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e84df81a0547d685)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e84df81a0547d685)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e84df81a0547d685)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e84df81a0547d685)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e84df81a0547d685)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e84df81a0547d685)]
    #[bench::space_run(args = (8usize), setup = setup_native_e84df81a0547d685)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e84df81a0547d685)]
    #[bench::alternating(args = (10usize), setup = setup_native_e84df81a0547d685)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e84df81a0547d685)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e84df81a0547d685)]
    fn native_e84df81a0547d685(input: support::Input) -> usize {
        let result = native_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e84df81a0547d685"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e84df81a0547d685(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E84DF81A0547D685,
        GROUP_NAME,
        "count_rust_0_2_op110_olipad_e84df81a0547d685"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e84df81a0547d685)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e84df81a0547d685)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e84df81a0547d685)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e84df81a0547d685)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e84df81a0547d685)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e84df81a0547d685)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e84df81a0547d685)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e84df81a0547d685)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e84df81a0547d685)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e84df81a0547d685)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e84df81a0547d685)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e84df81a0547d685)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e84df81a0547d685)]
    fn rust_e84df81a0547d685(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e84df81a0547d685"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e84df81a0547d685(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E84DF81A0547D685,
        GROUP_NAME,
        "count_rust_0_2_op110_olipad_e84df81a0547d685"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e84df81a0547d685)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e84df81a0547d685)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e84df81a0547d685)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e84df81a0547d685)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e84df81a0547d685)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e84df81a0547d685)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e84df81a0547d685)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e84df81a0547d685)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e84df81a0547d685)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e84df81a0547d685)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e84df81a0547d685)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e84df81a0547d685)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e84df81a0547d685)]
    fn reference_e84df81a0547d685(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e84df81a0547d685"
        );
        std::hint::black_box(result)
    }
    fn setup_native_8de52455148148c0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_8DE52455148148C0,
        GROUP_NAME,
        "count_pcre_0_2_is06_is_8de52455148148c0"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_8de52455148148c0)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_8de52455148148c0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_8de52455148148c0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_8de52455148148c0)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_8de52455148148c0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_8de52455148148c0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_8de52455148148c0)]
    #[bench::zero_run(args = (7usize), setup = setup_native_8de52455148148c0)]
    #[bench::space_run(args = (8usize), setup = setup_native_8de52455148148c0)]
    #[bench::newline_run(args = (9usize), setup = setup_native_8de52455148148c0)]
    #[bench::alternating(args = (10usize), setup = setup_native_8de52455148148c0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_8de52455148148c0)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_8de52455148148c0)]
    fn native_8de52455148148c0(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_8de52455148148c0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8de52455148148c0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8DE52455148148C0,
        GROUP_NAME,
        "count_rust_0_2_is06_is_8de52455148148c0"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8de52455148148c0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8de52455148148c0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8de52455148148c0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8de52455148148c0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8de52455148148c0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8de52455148148c0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8de52455148148c0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8de52455148148c0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8de52455148148c0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8de52455148148c0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8de52455148148c0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8de52455148148c0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8de52455148148c0)]
    fn rust_8de52455148148c0(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8de52455148148c0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8de52455148148c0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8DE52455148148C0,
        GROUP_NAME,
        "count_rust_0_2_is06_is_8de52455148148c0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8de52455148148c0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8de52455148148c0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8de52455148148c0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8de52455148148c0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8de52455148148c0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8de52455148148c0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8de52455148148c0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8de52455148148c0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8de52455148148c0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8de52455148148c0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8de52455148148c0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8de52455148148c0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8de52455148148c0)]
    fn reference_8de52455148148c0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8de52455148148c0"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b3b8a16331232744(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B3B8A16331232744,
        GROUP_NAME,
        "count_pcre_0_2_genxdroid7_msd7_b3b8a16331232744"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b3b8a16331232744)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b3b8a16331232744)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b3b8a16331232744)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b3b8a16331232744)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b3b8a16331232744)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b3b8a16331232744)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b3b8a16331232744)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b3b8a16331232744)]
    #[bench::space_run(args = (8usize), setup = setup_native_b3b8a16331232744)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b3b8a16331232744)]
    #[bench::alternating(args = (10usize), setup = setup_native_b3b8a16331232744)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b3b8a16331232744)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b3b8a16331232744)]
    fn native_b3b8a16331232744(input: support::Input) -> usize {
        let result = native_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b3b8a16331232744"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b3b8a16331232744(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B3B8A16331232744,
        GROUP_NAME,
        "count_rust_0_2_genxdroid7_msd7_b3b8a16331232744"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b3b8a16331232744)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b3b8a16331232744)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b3b8a16331232744)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b3b8a16331232744)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b3b8a16331232744)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b3b8a16331232744)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b3b8a16331232744)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b3b8a16331232744)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b3b8a16331232744)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b3b8a16331232744)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b3b8a16331232744)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b3b8a16331232744)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b3b8a16331232744)]
    fn rust_b3b8a16331232744(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b3b8a16331232744"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b3b8a16331232744(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B3B8A16331232744,
        GROUP_NAME,
        "count_rust_0_2_genxdroid7_msd7_b3b8a16331232744"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b3b8a16331232744)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b3b8a16331232744)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b3b8a16331232744)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b3b8a16331232744)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b3b8a16331232744)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b3b8a16331232744)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b3b8a16331232744)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b3b8a16331232744)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b3b8a16331232744)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b3b8a16331232744)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b3b8a16331232744)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b3b8a16331232744)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b3b8a16331232744)]
    fn reference_b3b8a16331232744(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b3b8a16331232744"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b54f064e72402aae(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B54F064E72402AAE,
        GROUP_NAME,
        "count_pcre_0_2_samsung_gt_b54f064e72402aae"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b54f064e72402aae)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b54f064e72402aae)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b54f064e72402aae)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b54f064e72402aae)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b54f064e72402aae)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b54f064e72402aae)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b54f064e72402aae)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b54f064e72402aae)]
    #[bench::space_run(args = (8usize), setup = setup_native_b54f064e72402aae)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b54f064e72402aae)]
    #[bench::alternating(args = (10usize), setup = setup_native_b54f064e72402aae)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b54f064e72402aae)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b54f064e72402aae)]
    fn native_b54f064e72402aae(input: support::Input) -> usize {
        let result = native_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b54f064e72402aae"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b54f064e72402aae(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B54F064E72402AAE,
        GROUP_NAME,
        "count_rust_0_2_samsung_gt_b54f064e72402aae"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b54f064e72402aae)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b54f064e72402aae)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b54f064e72402aae)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b54f064e72402aae)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b54f064e72402aae)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b54f064e72402aae)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b54f064e72402aae)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b54f064e72402aae)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b54f064e72402aae)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b54f064e72402aae)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b54f064e72402aae)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b54f064e72402aae)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b54f064e72402aae)]
    fn rust_b54f064e72402aae(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b54f064e72402aae"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b54f064e72402aae(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B54F064E72402AAE,
        GROUP_NAME,
        "count_rust_0_2_samsung_gt_b54f064e72402aae"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b54f064e72402aae)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b54f064e72402aae)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b54f064e72402aae)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b54f064e72402aae)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b54f064e72402aae)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b54f064e72402aae)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b54f064e72402aae)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b54f064e72402aae)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b54f064e72402aae)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b54f064e72402aae)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b54f064e72402aae)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b54f064e72402aae)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b54f064e72402aae)]
    fn reference_b54f064e72402aae(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b54f064e72402aae"
        );
        std::hint::black_box(result)
    }
    fn setup_native_03f8d6e1f7a57dc2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_03F8D6E1F7A57DC2,
        GROUP_NAME,
        "count_pcre_0_2_advent_vega_03f8d6e1f7a57dc2"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_03f8d6e1f7a57dc2)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_03f8d6e1f7a57dc2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_03f8d6e1f7a57dc2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_03f8d6e1f7a57dc2)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_03f8d6e1f7a57dc2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_03f8d6e1f7a57dc2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_03f8d6e1f7a57dc2)]
    #[bench::zero_run(args = (7usize), setup = setup_native_03f8d6e1f7a57dc2)]
    #[bench::space_run(args = (8usize), setup = setup_native_03f8d6e1f7a57dc2)]
    #[bench::newline_run(args = (9usize), setup = setup_native_03f8d6e1f7a57dc2)]
    #[bench::alternating(args = (10usize), setup = setup_native_03f8d6e1f7a57dc2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_03f8d6e1f7a57dc2)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_03f8d6e1f7a57dc2)]
    fn native_03f8d6e1f7a57dc2(input: support::Input) -> usize {
        let result = native_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_03f8d6e1f7a57dc2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_03f8d6e1f7a57dc2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_03F8D6E1F7A57DC2,
        GROUP_NAME,
        "count_rust_0_2_advent_vega_03f8d6e1f7a57dc2"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_03f8d6e1f7a57dc2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_03f8d6e1f7a57dc2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_03f8d6e1f7a57dc2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_03f8d6e1f7a57dc2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_03f8d6e1f7a57dc2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_03f8d6e1f7a57dc2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_03f8d6e1f7a57dc2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_03f8d6e1f7a57dc2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_03f8d6e1f7a57dc2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_03f8d6e1f7a57dc2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_03f8d6e1f7a57dc2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_03f8d6e1f7a57dc2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_03f8d6e1f7a57dc2)]
    fn rust_03f8d6e1f7a57dc2(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_03f8d6e1f7a57dc2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_03f8d6e1f7a57dc2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_03F8D6E1F7A57DC2,
        GROUP_NAME,
        "count_rust_0_2_advent_vega_03f8d6e1f7a57dc2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_03f8d6e1f7a57dc2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_03f8d6e1f7a57dc2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_03f8d6e1f7a57dc2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_03f8d6e1f7a57dc2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_03f8d6e1f7a57dc2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_03f8d6e1f7a57dc2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_03f8d6e1f7a57dc2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_03f8d6e1f7a57dc2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_03f8d6e1f7a57dc2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_03f8d6e1f7a57dc2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_03f8d6e1f7a57dc2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_03f8d6e1f7a57dc2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_03f8d6e1f7a57dc2)]
    fn reference_03f8d6e1f7a57dc2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_03f8d6e1f7a57dc2"
        );
        std::hint::black_box(result)
    }
    fn setup_native_6485fc6d8bc16e83(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_6485FC6D8BC16E83,
        GROUP_NAME,
        "count_pcre_0_2_ainol_novo_6485fc6d8bc16e83"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_6485fc6d8bc16e83)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_6485fc6d8bc16e83)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_6485fc6d8bc16e83)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_6485fc6d8bc16e83)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_6485fc6d8bc16e83)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_6485fc6d8bc16e83)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_6485fc6d8bc16e83)]
    #[bench::zero_run(args = (7usize), setup = setup_native_6485fc6d8bc16e83)]
    #[bench::space_run(args = (8usize), setup = setup_native_6485fc6d8bc16e83)]
    #[bench::newline_run(args = (9usize), setup = setup_native_6485fc6d8bc16e83)]
    #[bench::alternating(args = (10usize), setup = setup_native_6485fc6d8bc16e83)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_6485fc6d8bc16e83)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_6485fc6d8bc16e83)]
    fn native_6485fc6d8bc16e83(input: support::Input) -> usize {
        let result = native_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_6485fc6d8bc16e83"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6485fc6d8bc16e83(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6485FC6D8BC16E83,
        GROUP_NAME,
        "count_rust_0_2_ainol_novo_6485fc6d8bc16e83"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6485fc6d8bc16e83)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6485fc6d8bc16e83)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6485fc6d8bc16e83)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6485fc6d8bc16e83)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6485fc6d8bc16e83)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6485fc6d8bc16e83)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6485fc6d8bc16e83)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6485fc6d8bc16e83)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6485fc6d8bc16e83)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6485fc6d8bc16e83)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6485fc6d8bc16e83)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6485fc6d8bc16e83)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6485fc6d8bc16e83)]
    fn rust_6485fc6d8bc16e83(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6485fc6d8bc16e83"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6485fc6d8bc16e83(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6485FC6D8BC16E83,
        GROUP_NAME,
        "count_rust_0_2_ainol_novo_6485fc6d8bc16e83"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6485fc6d8bc16e83)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6485fc6d8bc16e83)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6485fc6d8bc16e83)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6485fc6d8bc16e83)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6485fc6d8bc16e83)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6485fc6d8bc16e83)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6485fc6d8bc16e83)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6485fc6d8bc16e83)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6485fc6d8bc16e83)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6485fc6d8bc16e83)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6485fc6d8bc16e83)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6485fc6d8bc16e83)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6485fc6d8bc16e83)]
    fn reference_6485fc6d8bc16e83(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6485fc6d8bc16e83"
        );
        std::hint::black_box(result)
    }
    fn setup_native_7b6fd485f34b3c0f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_7B6FD485F34B3C0F,
        GROUP_NAME,
        "count_pcre_0_2_modecom_freetab_7b6fd485f34b3c0f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_7b6fd485f34b3c0f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_7b6fd485f34b3c0f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_7b6fd485f34b3c0f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_7b6fd485f34b3c0f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_7b6fd485f34b3c0f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_7b6fd485f34b3c0f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_7b6fd485f34b3c0f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_7b6fd485f34b3c0f)]
    #[bench::space_run(args = (8usize), setup = setup_native_7b6fd485f34b3c0f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_7b6fd485f34b3c0f)]
    #[bench::alternating(args = (10usize), setup = setup_native_7b6fd485f34b3c0f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_7b6fd485f34b3c0f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_7b6fd485f34b3c0f)]
    fn native_7b6fd485f34b3c0f(input: support::Input) -> usize {
        let result = native_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_7b6fd485f34b3c0f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7b6fd485f34b3c0f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7B6FD485F34B3C0F,
        GROUP_NAME,
        "count_rust_0_2_modecom_freetab_7b6fd485f34b3c0f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7b6fd485f34b3c0f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7b6fd485f34b3c0f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7b6fd485f34b3c0f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7b6fd485f34b3c0f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7b6fd485f34b3c0f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7b6fd485f34b3c0f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7b6fd485f34b3c0f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7b6fd485f34b3c0f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7b6fd485f34b3c0f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7b6fd485f34b3c0f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7b6fd485f34b3c0f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7b6fd485f34b3c0f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7b6fd485f34b3c0f)]
    fn rust_7b6fd485f34b3c0f(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7b6fd485f34b3c0f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7b6fd485f34b3c0f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7B6FD485F34B3C0F,
        GROUP_NAME,
        "count_rust_0_2_modecom_freetab_7b6fd485f34b3c0f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7b6fd485f34b3c0f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7b6fd485f34b3c0f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7b6fd485f34b3c0f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7b6fd485f34b3c0f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7b6fd485f34b3c0f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7b6fd485f34b3c0f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7b6fd485f34b3c0f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7b6fd485f34b3c0f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7b6fd485f34b3c0f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7b6fd485f34b3c0f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7b6fd485f34b3c0f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7b6fd485f34b3c0f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7b6fd485f34b3c0f)]
    fn reference_7b6fd485f34b3c0f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7b6fd485f34b3c0f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_cb2a04f80863928c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_CB2A04F80863928C,
        GROUP_NAME,
        "count_pcre_0_2_acer_acer_cb2a04f80863928c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_cb2a04f80863928c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_cb2a04f80863928c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_cb2a04f80863928c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_cb2a04f80863928c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_cb2a04f80863928c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_cb2a04f80863928c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_cb2a04f80863928c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_cb2a04f80863928c)]
    #[bench::space_run(args = (8usize), setup = setup_native_cb2a04f80863928c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_cb2a04f80863928c)]
    #[bench::alternating(args = (10usize), setup = setup_native_cb2a04f80863928c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_cb2a04f80863928c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_cb2a04f80863928c)]
    fn native_cb2a04f80863928c(input: support::Input) -> usize {
        let result = native_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_cb2a04f80863928c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_cb2a04f80863928c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_CB2A04F80863928C,
        GROUP_NAME,
        "count_rust_0_2_acer_acer_cb2a04f80863928c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_cb2a04f80863928c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_cb2a04f80863928c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_cb2a04f80863928c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_cb2a04f80863928c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_cb2a04f80863928c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_cb2a04f80863928c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_cb2a04f80863928c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_cb2a04f80863928c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_cb2a04f80863928c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_cb2a04f80863928c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_cb2a04f80863928c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_cb2a04f80863928c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_cb2a04f80863928c)]
    fn rust_cb2a04f80863928c(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_cb2a04f80863928c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_cb2a04f80863928c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CB2A04F80863928C,
        GROUP_NAME,
        "count_rust_0_2_acer_acer_cb2a04f80863928c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_cb2a04f80863928c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_cb2a04f80863928c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_cb2a04f80863928c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_cb2a04f80863928c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_cb2a04f80863928c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_cb2a04f80863928c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_cb2a04f80863928c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_cb2a04f80863928c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_cb2a04f80863928c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_cb2a04f80863928c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_cb2a04f80863928c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_cb2a04f80863928c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_cb2a04f80863928c)]
    fn reference_cb2a04f80863928c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_cb2a04f80863928c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_588687ea6809c049(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_588687EA6809C049,
        GROUP_NAME,
        "count_pcre_0_2_samsung_samsung_588687ea6809c049"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_588687ea6809c049)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_588687ea6809c049)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_588687ea6809c049)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_588687ea6809c049)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_588687ea6809c049)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_588687ea6809c049)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_588687ea6809c049)]
    #[bench::zero_run(args = (7usize), setup = setup_native_588687ea6809c049)]
    #[bench::space_run(args = (8usize), setup = setup_native_588687ea6809c049)]
    #[bench::newline_run(args = (9usize), setup = setup_native_588687ea6809c049)]
    #[bench::alternating(args = (10usize), setup = setup_native_588687ea6809c049)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_588687ea6809c049)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_588687ea6809c049)]
    fn native_588687ea6809c049(input: support::Input) -> usize {
        let result = native_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_588687ea6809c049"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_588687ea6809c049(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_588687EA6809C049,
        GROUP_NAME,
        "count_rust_0_2_samsung_samsung_588687ea6809c049"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_588687ea6809c049)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_588687ea6809c049)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_588687ea6809c049)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_588687ea6809c049)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_588687ea6809c049)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_588687ea6809c049)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_588687ea6809c049)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_588687ea6809c049)]
    #[bench::space_run(args = (8usize), setup = setup_rust_588687ea6809c049)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_588687ea6809c049)]
    #[bench::alternating(args = (10usize), setup = setup_rust_588687ea6809c049)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_588687ea6809c049)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_588687ea6809c049)]
    fn rust_588687ea6809c049(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_588687ea6809c049"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_588687ea6809c049(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_588687EA6809C049,
        GROUP_NAME,
        "count_rust_0_2_samsung_samsung_588687ea6809c049"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_588687ea6809c049)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_588687ea6809c049)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_588687ea6809c049)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_588687ea6809c049)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_588687ea6809c049)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_588687ea6809c049)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_588687ea6809c049)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_588687ea6809c049)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_588687ea6809c049)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_588687ea6809c049)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_588687ea6809c049)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_588687ea6809c049)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_588687ea6809c049)]
    fn reference_588687ea6809c049(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_588687ea6809c049"
        );
        std::hint::black_box(result)
    }
    fn setup_native_6c435379b7377dde(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_6C435379B7377DDE,
        GROUP_NAME,
        "count_pcre_0_2_excite_ice_6c435379b7377dde"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_6c435379b7377dde)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_6c435379b7377dde)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_6c435379b7377dde)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_6c435379b7377dde)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_6c435379b7377dde)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_6c435379b7377dde)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_6c435379b7377dde)]
    #[bench::zero_run(args = (7usize), setup = setup_native_6c435379b7377dde)]
    #[bench::space_run(args = (8usize), setup = setup_native_6c435379b7377dde)]
    #[bench::newline_run(args = (9usize), setup = setup_native_6c435379b7377dde)]
    #[bench::alternating(args = (10usize), setup = setup_native_6c435379b7377dde)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_6c435379b7377dde)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_6c435379b7377dde)]
    fn native_6c435379b7377dde(input: support::Input) -> usize {
        let result = native_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_6c435379b7377dde"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6c435379b7377dde(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6C435379B7377DDE,
        GROUP_NAME,
        "count_rust_0_2_excite_ice_6c435379b7377dde"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6c435379b7377dde)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6c435379b7377dde)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6c435379b7377dde)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6c435379b7377dde)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6c435379b7377dde)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6c435379b7377dde)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6c435379b7377dde)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6c435379b7377dde)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6c435379b7377dde)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6c435379b7377dde)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6c435379b7377dde)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6c435379b7377dde)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6c435379b7377dde)]
    fn rust_6c435379b7377dde(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6c435379b7377dde"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6c435379b7377dde(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6C435379B7377DDE,
        GROUP_NAME,
        "count_rust_0_2_excite_ice_6c435379b7377dde"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6c435379b7377dde)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6c435379b7377dde)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6c435379b7377dde)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6c435379b7377dde)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6c435379b7377dde)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6c435379b7377dde)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6c435379b7377dde)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6c435379b7377dde)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6c435379b7377dde)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6c435379b7377dde)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6c435379b7377dde)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6c435379b7377dde)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6c435379b7377dde)]
    fn reference_6c435379b7377dde(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6c435379b7377dde"
        );
        std::hint::black_box(result)
    }
    fn setup_native_09097b4a07eb1146(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_09097B4A07EB1146,
        GROUP_NAME,
        "count_pcre_0_2_cloudfone_cloudpad_09097b4a07eb1146"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_09097b4a07eb1146)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_09097b4a07eb1146)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_09097b4a07eb1146)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_09097b4a07eb1146)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_09097b4a07eb1146)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_09097b4a07eb1146)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_09097b4a07eb1146)]
    #[bench::zero_run(args = (7usize), setup = setup_native_09097b4a07eb1146)]
    #[bench::space_run(args = (8usize), setup = setup_native_09097b4a07eb1146)]
    #[bench::newline_run(args = (9usize), setup = setup_native_09097b4a07eb1146)]
    #[bench::alternating(args = (10usize), setup = setup_native_09097b4a07eb1146)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_09097b4a07eb1146)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_09097b4a07eb1146)]
    fn native_09097b4a07eb1146(input: support::Input) -> usize {
        let result = native_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_09097b4a07eb1146"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_09097b4a07eb1146(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_09097B4A07EB1146,
        GROUP_NAME,
        "count_rust_0_2_cloudfone_cloudpad_09097b4a07eb1146"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_09097b4a07eb1146)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_09097b4a07eb1146)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_09097b4a07eb1146)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_09097b4a07eb1146)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_09097b4a07eb1146)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_09097b4a07eb1146)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_09097b4a07eb1146)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_09097b4a07eb1146)]
    #[bench::space_run(args = (8usize), setup = setup_rust_09097b4a07eb1146)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_09097b4a07eb1146)]
    #[bench::alternating(args = (10usize), setup = setup_rust_09097b4a07eb1146)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_09097b4a07eb1146)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_09097b4a07eb1146)]
    fn rust_09097b4a07eb1146(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_09097b4a07eb1146"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_09097b4a07eb1146(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_09097B4A07EB1146,
        GROUP_NAME,
        "count_rust_0_2_cloudfone_cloudpad_09097b4a07eb1146"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_09097b4a07eb1146)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_09097b4a07eb1146)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_09097b4a07eb1146)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_09097b4a07eb1146)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_09097b4a07eb1146)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_09097b4a07eb1146)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_09097b4a07eb1146)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_09097b4a07eb1146)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_09097b4a07eb1146)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_09097b4a07eb1146)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_09097b4a07eb1146)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_09097b4a07eb1146)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_09097b4a07eb1146)]
    fn reference_09097b4a07eb1146(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_09097b4a07eb1146"
        );
        std::hint::black_box(result)
    }
    fn setup_native_1db1311855f10935(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_1DB1311855F10935,
        GROUP_NAME,
        "count_pcre_0_2_joypad_joypad_1db1311855f10935"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_1db1311855f10935)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_1db1311855f10935)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_1db1311855f10935)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_1db1311855f10935)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_1db1311855f10935)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_1db1311855f10935)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_1db1311855f10935)]
    #[bench::zero_run(args = (7usize), setup = setup_native_1db1311855f10935)]
    #[bench::space_run(args = (8usize), setup = setup_native_1db1311855f10935)]
    #[bench::newline_run(args = (9usize), setup = setup_native_1db1311855f10935)]
    #[bench::alternating(args = (10usize), setup = setup_native_1db1311855f10935)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_1db1311855f10935)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_1db1311855f10935)]
    fn native_1db1311855f10935(input: support::Input) -> usize {
        let result = native_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_1db1311855f10935"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1db1311855f10935(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1DB1311855F10935,
        GROUP_NAME,
        "count_rust_0_2_joypad_joypad_1db1311855f10935"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1db1311855f10935)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1db1311855f10935)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1db1311855f10935)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1db1311855f10935)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1db1311855f10935)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1db1311855f10935)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1db1311855f10935)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1db1311855f10935)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1db1311855f10935)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1db1311855f10935)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1db1311855f10935)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1db1311855f10935)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1db1311855f10935)]
    fn rust_1db1311855f10935(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1db1311855f10935"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1db1311855f10935(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1DB1311855F10935,
        GROUP_NAME,
        "count_rust_0_2_joypad_joypad_1db1311855f10935"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1db1311855f10935)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1db1311855f10935)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1db1311855f10935)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1db1311855f10935)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1db1311855f10935)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1db1311855f10935)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1db1311855f10935)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1db1311855f10935)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1db1311855f10935)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1db1311855f10935)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1db1311855f10935)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1db1311855f10935)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1db1311855f10935)]
    fn reference_1db1311855f10935(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1db1311855f10935"
        );
        std::hint::black_box(result)
    }
    fn setup_native_604888438e206de6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_604888438E206DE6,
        GROUP_NAME,
        "count_pcre_0_2_cross_cross_604888438e206de6"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_604888438e206de6)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_604888438e206de6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_604888438e206de6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_604888438e206de6)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_604888438e206de6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_604888438e206de6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_604888438e206de6)]
    #[bench::zero_run(args = (7usize), setup = setup_native_604888438e206de6)]
    #[bench::space_run(args = (8usize), setup = setup_native_604888438e206de6)]
    #[bench::newline_run(args = (9usize), setup = setup_native_604888438e206de6)]
    #[bench::alternating(args = (10usize), setup = setup_native_604888438e206de6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_604888438e206de6)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_604888438e206de6)]
    fn native_604888438e206de6(input: support::Input) -> usize {
        let result = native_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_604888438e206de6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_604888438e206de6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_604888438E206DE6,
        GROUP_NAME,
        "count_rust_0_2_cross_cross_604888438e206de6"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_604888438e206de6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_604888438e206de6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_604888438e206de6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_604888438e206de6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_604888438e206de6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_604888438e206de6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_604888438e206de6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_604888438e206de6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_604888438e206de6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_604888438e206de6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_604888438e206de6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_604888438e206de6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_604888438e206de6)]
    fn rust_604888438e206de6(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_604888438e206de6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_604888438e206de6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_604888438E206DE6,
        GROUP_NAME,
        "count_rust_0_2_cross_cross_604888438e206de6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_604888438e206de6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_604888438e206de6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_604888438e206de6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_604888438e206de6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_604888438e206de6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_604888438e206de6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_604888438e206de6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_604888438e206de6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_604888438e206de6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_604888438e206de6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_604888438e206de6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_604888438e206de6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_604888438e206de6)]
    fn reference_604888438e206de6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_604888438e206de6"
        );
        std::hint::black_box(result)
    }
    fn setup_native_542df06bda6c449d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_542DF06BDA6C449D,
        GROUP_NAME,
        "count_pcre_0_2_fly_fly_542df06bda6c449d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_542df06bda6c449d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_542df06bda6c449d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_542df06bda6c449d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_542df06bda6c449d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_542df06bda6c449d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_542df06bda6c449d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_542df06bda6c449d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_542df06bda6c449d)]
    #[bench::space_run(args = (8usize), setup = setup_native_542df06bda6c449d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_542df06bda6c449d)]
    #[bench::alternating(args = (10usize), setup = setup_native_542df06bda6c449d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_542df06bda6c449d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_542df06bda6c449d)]
    fn native_542df06bda6c449d(input: support::Input) -> usize {
        let result = native_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_542df06bda6c449d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_542df06bda6c449d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_542DF06BDA6C449D,
        GROUP_NAME,
        "count_rust_0_2_fly_fly_542df06bda6c449d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_542df06bda6c449d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_542df06bda6c449d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_542df06bda6c449d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_542df06bda6c449d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_542df06bda6c449d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_542df06bda6c449d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_542df06bda6c449d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_542df06bda6c449d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_542df06bda6c449d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_542df06bda6c449d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_542df06bda6c449d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_542df06bda6c449d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_542df06bda6c449d)]
    fn rust_542df06bda6c449d(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_542df06bda6c449d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_542df06bda6c449d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_542DF06BDA6C449D,
        GROUP_NAME,
        "count_rust_0_2_fly_fly_542df06bda6c449d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_542df06bda6c449d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_542df06bda6c449d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_542df06bda6c449d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_542df06bda6c449d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_542df06bda6c449d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_542df06bda6c449d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_542df06bda6c449d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_542df06bda6c449d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_542df06bda6c449d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_542df06bda6c449d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_542df06bda6c449d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_542df06bda6c449d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_542df06bda6c449d)]
    fn reference_542df06bda6c449d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_542df06bda6c449d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_9783e97bfb90b628(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_9783E97BFB90B628,
        GROUP_NAME,
        "count_pcre_0_2_enot_enot_9783e97bfb90b628"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_9783e97bfb90b628)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_9783e97bfb90b628)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_9783e97bfb90b628)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_9783e97bfb90b628)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_9783e97bfb90b628)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_9783e97bfb90b628)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_9783e97bfb90b628)]
    #[bench::zero_run(args = (7usize), setup = setup_native_9783e97bfb90b628)]
    #[bench::space_run(args = (8usize), setup = setup_native_9783e97bfb90b628)]
    #[bench::newline_run(args = (9usize), setup = setup_native_9783e97bfb90b628)]
    #[bench::alternating(args = (10usize), setup = setup_native_9783e97bfb90b628)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_9783e97bfb90b628)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_9783e97bfb90b628)]
    fn native_9783e97bfb90b628(input: support::Input) -> usize {
        let result = native_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_9783e97bfb90b628"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9783e97bfb90b628(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9783E97BFB90B628,
        GROUP_NAME,
        "count_rust_0_2_enot_enot_9783e97bfb90b628"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9783e97bfb90b628)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9783e97bfb90b628)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9783e97bfb90b628)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9783e97bfb90b628)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9783e97bfb90b628)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9783e97bfb90b628)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9783e97bfb90b628)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9783e97bfb90b628)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9783e97bfb90b628)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9783e97bfb90b628)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9783e97bfb90b628)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9783e97bfb90b628)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9783e97bfb90b628)]
    fn rust_9783e97bfb90b628(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9783e97bfb90b628"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9783e97bfb90b628(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9783E97BFB90B628,
        GROUP_NAME,
        "count_rust_0_2_enot_enot_9783e97bfb90b628"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9783e97bfb90b628)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9783e97bfb90b628)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9783e97bfb90b628)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9783e97bfb90b628)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9783e97bfb90b628)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9783e97bfb90b628)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9783e97bfb90b628)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9783e97bfb90b628)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9783e97bfb90b628)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9783e97bfb90b628)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9783e97bfb90b628)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9783e97bfb90b628)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9783e97bfb90b628)]
    fn reference_9783e97bfb90b628(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9783e97bfb90b628"
        );
        std::hint::black_box(result)
    }
    fn setup_native_2d671b25118ac3f0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_2D671B25118AC3F0,
        GROUP_NAME,
        "count_pcre_mobile_alcatel_one_one_2d671b25118ac3f0"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_2d671b25118ac3f0)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_2d671b25118ac3f0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_2d671b25118ac3f0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_2d671b25118ac3f0)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_2d671b25118ac3f0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_2d671b25118ac3f0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_2d671b25118ac3f0)]
    #[bench::zero_run(args = (7usize), setup = setup_native_2d671b25118ac3f0)]
    #[bench::space_run(args = (8usize), setup = setup_native_2d671b25118ac3f0)]
    #[bench::newline_run(args = (9usize), setup = setup_native_2d671b25118ac3f0)]
    #[bench::alternating(args = (10usize), setup = setup_native_2d671b25118ac3f0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_2d671b25118ac3f0)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_2d671b25118ac3f0)]
    fn native_2d671b25118ac3f0(input: support::Input) -> usize {
        let result = native_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_2d671b25118ac3f0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2d671b25118ac3f0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2D671B25118AC3F0,
        GROUP_NAME,
        "count_rust_mobile_alcatel_one_one_2d671b25118ac3f0"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2d671b25118ac3f0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2d671b25118ac3f0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2d671b25118ac3f0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2d671b25118ac3f0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2d671b25118ac3f0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2d671b25118ac3f0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2d671b25118ac3f0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2d671b25118ac3f0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2d671b25118ac3f0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2d671b25118ac3f0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2d671b25118ac3f0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2d671b25118ac3f0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2d671b25118ac3f0)]
    fn rust_2d671b25118ac3f0(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2d671b25118ac3f0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2d671b25118ac3f0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2D671B25118AC3F0,
        GROUP_NAME,
        "count_rust_mobile_alcatel_one_one_2d671b25118ac3f0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2d671b25118ac3f0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2d671b25118ac3f0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2d671b25118ac3f0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2d671b25118ac3f0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2d671b25118ac3f0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2d671b25118ac3f0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2d671b25118ac3f0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2d671b25118ac3f0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2d671b25118ac3f0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2d671b25118ac3f0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2d671b25118ac3f0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2d671b25118ac3f0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2d671b25118ac3f0)]
    fn reference_2d671b25118ac3f0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2d671b25118ac3f0"
        );
        std::hint::black_box(result)
    }
    fn setup_native_2ade146dfc86353e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_2ADE146DFC86353E,
        GROUP_NAME,
        "count_pcre_arcgis_ios_android_d_2ade146dfc86353e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_2ade146dfc86353e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_2ade146dfc86353e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_2ade146dfc86353e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_2ade146dfc86353e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_2ade146dfc86353e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_2ade146dfc86353e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_2ade146dfc86353e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_2ade146dfc86353e)]
    #[bench::space_run(args = (8usize), setup = setup_native_2ade146dfc86353e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_2ade146dfc86353e)]
    #[bench::alternating(args = (10usize), setup = setup_native_2ade146dfc86353e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_2ade146dfc86353e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_2ade146dfc86353e)]
    fn native_2ade146dfc86353e(input: support::Input) -> usize {
        let result = native_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_2ade146dfc86353e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2ade146dfc86353e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2ADE146DFC86353E,
        GROUP_NAME,
        "count_rust_arcgis_ios_android_d_2ade146dfc86353e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2ade146dfc86353e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2ade146dfc86353e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2ade146dfc86353e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2ade146dfc86353e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2ade146dfc86353e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2ade146dfc86353e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2ade146dfc86353e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2ade146dfc86353e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2ade146dfc86353e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2ade146dfc86353e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2ade146dfc86353e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2ade146dfc86353e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2ade146dfc86353e)]
    fn rust_2ade146dfc86353e(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2ade146dfc86353e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2ade146dfc86353e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2ADE146DFC86353E,
        GROUP_NAME,
        "count_rust_arcgis_ios_android_d_2ade146dfc86353e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2ade146dfc86353e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2ade146dfc86353e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2ade146dfc86353e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2ade146dfc86353e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2ade146dfc86353e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2ade146dfc86353e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2ade146dfc86353e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2ade146dfc86353e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2ade146dfc86353e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2ade146dfc86353e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2ade146dfc86353e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2ade146dfc86353e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2ade146dfc86353e)]
    fn reference_2ade146dfc86353e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2ade146dfc86353e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_bbdf5a99ea595ed0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_BBDF5A99EA595ED0,
        GROUP_NAME,
        "count_pcre_0_2_wf7c_wf10c_bbdf5a99ea595ed0"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_bbdf5a99ea595ed0)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_bbdf5a99ea595ed0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_bbdf5a99ea595ed0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_bbdf5a99ea595ed0)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_bbdf5a99ea595ed0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_bbdf5a99ea595ed0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_bbdf5a99ea595ed0)]
    #[bench::zero_run(args = (7usize), setup = setup_native_bbdf5a99ea595ed0)]
    #[bench::space_run(args = (8usize), setup = setup_native_bbdf5a99ea595ed0)]
    #[bench::newline_run(args = (9usize), setup = setup_native_bbdf5a99ea595ed0)]
    #[bench::alternating(args = (10usize), setup = setup_native_bbdf5a99ea595ed0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_bbdf5a99ea595ed0)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_bbdf5a99ea595ed0)]
    fn native_bbdf5a99ea595ed0(input: support::Input) -> usize {
        let result = native_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_bbdf5a99ea595ed0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_bbdf5a99ea595ed0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_BBDF5A99EA595ED0,
        GROUP_NAME,
        "count_rust_0_2_wf7c_wf10c_bbdf5a99ea595ed0"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_bbdf5a99ea595ed0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_bbdf5a99ea595ed0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_bbdf5a99ea595ed0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_bbdf5a99ea595ed0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_bbdf5a99ea595ed0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_bbdf5a99ea595ed0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_bbdf5a99ea595ed0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_bbdf5a99ea595ed0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_bbdf5a99ea595ed0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_bbdf5a99ea595ed0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_bbdf5a99ea595ed0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_bbdf5a99ea595ed0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_bbdf5a99ea595ed0)]
    fn rust_bbdf5a99ea595ed0(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_bbdf5a99ea595ed0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_bbdf5a99ea595ed0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BBDF5A99EA595ED0,
        GROUP_NAME,
        "count_rust_0_2_wf7c_wf10c_bbdf5a99ea595ed0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_bbdf5a99ea595ed0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_bbdf5a99ea595ed0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_bbdf5a99ea595ed0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_bbdf5a99ea595ed0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_bbdf5a99ea595ed0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_bbdf5a99ea595ed0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_bbdf5a99ea595ed0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_bbdf5a99ea595ed0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_bbdf5a99ea595ed0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_bbdf5a99ea595ed0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_bbdf5a99ea595ed0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_bbdf5a99ea595ed0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_bbdf5a99ea595ed0)]
    fn reference_bbdf5a99ea595ed0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_bbdf5a99ea595ed0"
        );
        std::hint::black_box(result)
    }
    fn setup_native_75860da86d853f85(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_75860DA86D853F85,
        GROUP_NAME,
        "count_pcre_0_2_101dl_gs01_75860da86d853f85"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_75860da86d853f85)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_75860da86d853f85)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_75860da86d853f85)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_75860da86d853f85)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_75860da86d853f85)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_75860da86d853f85)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_75860da86d853f85)]
    #[bench::zero_run(args = (7usize), setup = setup_native_75860da86d853f85)]
    #[bench::space_run(args = (8usize), setup = setup_native_75860da86d853f85)]
    #[bench::newline_run(args = (9usize), setup = setup_native_75860da86d853f85)]
    #[bench::alternating(args = (10usize), setup = setup_native_75860da86d853f85)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_75860da86d853f85)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_75860da86d853f85)]
    fn native_75860da86d853f85(input: support::Input) -> usize {
        let result = native_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_75860da86d853f85"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_75860da86d853f85(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_75860DA86D853F85,
        GROUP_NAME,
        "count_rust_0_2_101dl_gs01_75860da86d853f85"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_75860da86d853f85)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_75860da86d853f85)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_75860da86d853f85)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_75860da86d853f85)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_75860da86d853f85)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_75860da86d853f85)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_75860da86d853f85)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_75860da86d853f85)]
    #[bench::space_run(args = (8usize), setup = setup_rust_75860da86d853f85)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_75860da86d853f85)]
    #[bench::alternating(args = (10usize), setup = setup_rust_75860da86d853f85)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_75860da86d853f85)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_75860da86d853f85)]
    fn rust_75860da86d853f85(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_75860da86d853f85"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_75860da86d853f85(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_75860DA86D853F85,
        GROUP_NAME,
        "count_rust_0_2_101dl_gs01_75860da86d853f85"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_75860da86d853f85)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_75860da86d853f85)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_75860da86d853f85)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_75860da86d853f85)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_75860da86d853f85)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_75860da86d853f85)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_75860da86d853f85)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_75860da86d853f85)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_75860da86d853f85)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_75860da86d853f85)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_75860da86d853f85)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_75860da86d853f85)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_75860da86d853f85)]
    fn reference_75860da86d853f85(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_75860da86d853f85"
        );
        std::hint::black_box(result)
    }
    fn setup_native_861b76399bac5d17(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_861B76399BAC5D17,
        GROUP_NAME,
        "count_pcre_0_2_huawei_huawei_861b76399bac5d17"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_861b76399bac5d17)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_861b76399bac5d17)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_861b76399bac5d17)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_861b76399bac5d17)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_861b76399bac5d17)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_861b76399bac5d17)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_861b76399bac5d17)]
    #[bench::zero_run(args = (7usize), setup = setup_native_861b76399bac5d17)]
    #[bench::space_run(args = (8usize), setup = setup_native_861b76399bac5d17)]
    #[bench::newline_run(args = (9usize), setup = setup_native_861b76399bac5d17)]
    #[bench::alternating(args = (10usize), setup = setup_native_861b76399bac5d17)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_861b76399bac5d17)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_861b76399bac5d17)]
    fn native_861b76399bac5d17(input: support::Input) -> usize {
        let result = native_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_861b76399bac5d17"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_861b76399bac5d17(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_861B76399BAC5D17,
        GROUP_NAME,
        "count_rust_0_2_huawei_huawei_861b76399bac5d17"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_861b76399bac5d17)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_861b76399bac5d17)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_861b76399bac5d17)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_861b76399bac5d17)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_861b76399bac5d17)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_861b76399bac5d17)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_861b76399bac5d17)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_861b76399bac5d17)]
    #[bench::space_run(args = (8usize), setup = setup_rust_861b76399bac5d17)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_861b76399bac5d17)]
    #[bench::alternating(args = (10usize), setup = setup_rust_861b76399bac5d17)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_861b76399bac5d17)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_861b76399bac5d17)]
    fn rust_861b76399bac5d17(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_861b76399bac5d17"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_861b76399bac5d17(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_861B76399BAC5D17,
        GROUP_NAME,
        "count_rust_0_2_huawei_huawei_861b76399bac5d17"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_861b76399bac5d17)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_861b76399bac5d17)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_861b76399bac5d17)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_861b76399bac5d17)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_861b76399bac5d17)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_861b76399bac5d17)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_861b76399bac5d17)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_861b76399bac5d17)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_861b76399bac5d17)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_861b76399bac5d17)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_861b76399bac5d17)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_861b76399bac5d17)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_861b76399bac5d17)]
    fn reference_861b76399bac5d17(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_861b76399bac5d17"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f3169971211d9976(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F3169971211D9976,
        GROUP_NAME,
        "count_pcre_0_2_samsung_samsung_f3169971211d9976"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f3169971211d9976)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f3169971211d9976)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f3169971211d9976)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f3169971211d9976)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f3169971211d9976)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f3169971211d9976)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f3169971211d9976)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f3169971211d9976)]
    #[bench::space_run(args = (8usize), setup = setup_native_f3169971211d9976)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f3169971211d9976)]
    #[bench::alternating(args = (10usize), setup = setup_native_f3169971211d9976)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f3169971211d9976)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f3169971211d9976)]
    fn native_f3169971211d9976(input: support::Input) -> usize {
        let result = native_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f3169971211d9976"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f3169971211d9976(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F3169971211D9976,
        GROUP_NAME,
        "count_rust_0_2_samsung_samsung_f3169971211d9976"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f3169971211d9976)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f3169971211d9976)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f3169971211d9976)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f3169971211d9976)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f3169971211d9976)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f3169971211d9976)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f3169971211d9976)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f3169971211d9976)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f3169971211d9976)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f3169971211d9976)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f3169971211d9976)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f3169971211d9976)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f3169971211d9976)]
    fn rust_f3169971211d9976(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f3169971211d9976"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f3169971211d9976(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F3169971211D9976,
        GROUP_NAME,
        "count_rust_0_2_samsung_samsung_f3169971211d9976"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f3169971211d9976)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f3169971211d9976)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f3169971211d9976)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f3169971211d9976)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f3169971211d9976)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f3169971211d9976)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f3169971211d9976)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f3169971211d9976)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f3169971211d9976)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f3169971211d9976)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f3169971211d9976)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f3169971211d9976)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f3169971211d9976)]
    fn reference_f3169971211d9976(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f3169971211d9976"
        );
        std::hint::black_box(result)
    }
    fn setup_native_35607e1e938edb02(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_35607E1E938EDB02,
        GROUP_NAME,
        "count_pcre_0_2_is01_is03_35607e1e938edb02"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_35607e1e938edb02)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_35607e1e938edb02)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_35607e1e938edb02)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_35607e1e938edb02)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_35607e1e938edb02)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_35607e1e938edb02)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_35607e1e938edb02)]
    #[bench::zero_run(args = (7usize), setup = setup_native_35607e1e938edb02)]
    #[bench::space_run(args = (8usize), setup = setup_native_35607e1e938edb02)]
    #[bench::newline_run(args = (9usize), setup = setup_native_35607e1e938edb02)]
    #[bench::alternating(args = (10usize), setup = setup_native_35607e1e938edb02)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_35607e1e938edb02)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_35607e1e938edb02)]
    fn native_35607e1e938edb02(input: support::Input) -> usize {
        let result = native_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_35607e1e938edb02"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_35607e1e938edb02(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_35607E1E938EDB02,
        GROUP_NAME,
        "count_rust_0_2_is01_is03_35607e1e938edb02"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_35607e1e938edb02)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_35607e1e938edb02)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_35607e1e938edb02)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_35607e1e938edb02)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_35607e1e938edb02)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_35607e1e938edb02)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_35607e1e938edb02)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_35607e1e938edb02)]
    #[bench::space_run(args = (8usize), setup = setup_rust_35607e1e938edb02)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_35607e1e938edb02)]
    #[bench::alternating(args = (10usize), setup = setup_rust_35607e1e938edb02)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_35607e1e938edb02)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_35607e1e938edb02)]
    fn rust_35607e1e938edb02(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_35607e1e938edb02"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_35607e1e938edb02(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_35607E1E938EDB02,
        GROUP_NAME,
        "count_rust_0_2_is01_is03_35607e1e938edb02"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_35607e1e938edb02)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_35607e1e938edb02)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_35607e1e938edb02)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_35607e1e938edb02)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_35607e1e938edb02)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_35607e1e938edb02)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_35607e1e938edb02)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_35607e1e938edb02)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_35607e1e938edb02)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_35607e1e938edb02)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_35607e1e938edb02)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_35607e1e938edb02)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_35607e1e938edb02)]
    fn reference_35607e1e938edb02(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_35607e1e938edb02"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c444cc8c8a166964(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_C444CC8C8A166964,
        GROUP_NAME,
        "count_pcre_0_2_a19_a19q_c444cc8c8a166964"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_c444cc8c8a166964)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c444cc8c8a166964)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c444cc8c8a166964)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c444cc8c8a166964)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c444cc8c8a166964)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c444cc8c8a166964)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c444cc8c8a166964)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c444cc8c8a166964)]
    #[bench::space_run(args = (8usize), setup = setup_native_c444cc8c8a166964)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c444cc8c8a166964)]
    #[bench::alternating(args = (10usize), setup = setup_native_c444cc8c8a166964)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c444cc8c8a166964)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c444cc8c8a166964)]
    fn native_c444cc8c8a166964(input: support::Input) -> usize {
        let result = native_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c444cc8c8a166964"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c444cc8c8a166964(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C444CC8C8A166964,
        GROUP_NAME,
        "count_rust_0_2_a19_a19q_c444cc8c8a166964"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c444cc8c8a166964)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c444cc8c8a166964)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c444cc8c8a166964)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c444cc8c8a166964)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c444cc8c8a166964)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c444cc8c8a166964)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c444cc8c8a166964)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c444cc8c8a166964)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c444cc8c8a166964)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c444cc8c8a166964)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c444cc8c8a166964)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c444cc8c8a166964)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c444cc8c8a166964)]
    fn rust_c444cc8c8a166964(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c444cc8c8a166964"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c444cc8c8a166964(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C444CC8C8A166964,
        GROUP_NAME,
        "count_rust_0_2_a19_a19q_c444cc8c8a166964"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c444cc8c8a166964)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c444cc8c8a166964)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c444cc8c8a166964)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c444cc8c8a166964)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c444cc8c8a166964)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c444cc8c8a166964)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c444cc8c8a166964)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c444cc8c8a166964)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c444cc8c8a166964)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c444cc8c8a166964)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c444cc8c8a166964)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c444cc8c8a166964)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c444cc8c8a166964)]
    fn reference_c444cc8c8a166964(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c444cc8c8a166964"
        );
        std::hint::black_box(result)
    }
    fn setup_native_3f4ca55a2a95ab7b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_3F4CA55A2A95AB7B,
        GROUP_NAME,
        "count_pcre_arcgis_ios_android_net_3f4ca55a2a95ab7b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_3f4ca55a2a95ab7b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_3f4ca55a2a95ab7b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_3f4ca55a2a95ab7b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_3f4ca55a2a95ab7b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_3f4ca55a2a95ab7b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_3f4ca55a2a95ab7b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_3f4ca55a2a95ab7b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_3f4ca55a2a95ab7b)]
    #[bench::space_run(args = (8usize), setup = setup_native_3f4ca55a2a95ab7b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_3f4ca55a2a95ab7b)]
    #[bench::alternating(args = (10usize), setup = setup_native_3f4ca55a2a95ab7b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_3f4ca55a2a95ab7b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_3f4ca55a2a95ab7b)]
    fn native_3f4ca55a2a95ab7b(input: support::Input) -> usize {
        let result = native_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_3f4ca55a2a95ab7b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3f4ca55a2a95ab7b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3F4CA55A2A95AB7B,
        GROUP_NAME,
        "count_rust_arcgis_ios_android_net_3f4ca55a2a95ab7b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3f4ca55a2a95ab7b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3f4ca55a2a95ab7b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3f4ca55a2a95ab7b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3f4ca55a2a95ab7b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3f4ca55a2a95ab7b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3f4ca55a2a95ab7b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3f4ca55a2a95ab7b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3f4ca55a2a95ab7b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3f4ca55a2a95ab7b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3f4ca55a2a95ab7b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3f4ca55a2a95ab7b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3f4ca55a2a95ab7b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3f4ca55a2a95ab7b)]
    fn rust_3f4ca55a2a95ab7b(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3f4ca55a2a95ab7b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3f4ca55a2a95ab7b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3F4CA55A2A95AB7B,
        GROUP_NAME,
        "count_rust_arcgis_ios_android_net_3f4ca55a2a95ab7b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3f4ca55a2a95ab7b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3f4ca55a2a95ab7b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3f4ca55a2a95ab7b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3f4ca55a2a95ab7b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3f4ca55a2a95ab7b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3f4ca55a2a95ab7b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3f4ca55a2a95ab7b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3f4ca55a2a95ab7b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3f4ca55a2a95ab7b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3f4ca55a2a95ab7b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3f4ca55a2a95ab7b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3f4ca55a2a95ab7b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3f4ca55a2a95ab7b)]
    fn reference_3f4ca55a2a95ab7b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3f4ca55a2a95ab7b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b045721c1016c4ea(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B045721C1016C4EA,
        GROUP_NAME,
        "count_pcre_0_2_a6277_adr6200_b045721c1016c4ea"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b045721c1016c4ea)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b045721c1016c4ea)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b045721c1016c4ea)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b045721c1016c4ea)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b045721c1016c4ea)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b045721c1016c4ea)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b045721c1016c4ea)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b045721c1016c4ea)]
    #[bench::space_run(args = (8usize), setup = setup_native_b045721c1016c4ea)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b045721c1016c4ea)]
    #[bench::alternating(args = (10usize), setup = setup_native_b045721c1016c4ea)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b045721c1016c4ea)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b045721c1016c4ea)]
    fn native_b045721c1016c4ea(input: support::Input) -> usize {
        let result = native_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b045721c1016c4ea"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b045721c1016c4ea(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B045721C1016C4EA,
        GROUP_NAME,
        "count_rust_0_2_a6277_adr6200_b045721c1016c4ea"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b045721c1016c4ea)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b045721c1016c4ea)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b045721c1016c4ea)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b045721c1016c4ea)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b045721c1016c4ea)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b045721c1016c4ea)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b045721c1016c4ea)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b045721c1016c4ea)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b045721c1016c4ea)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b045721c1016c4ea)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b045721c1016c4ea)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b045721c1016c4ea)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b045721c1016c4ea)]
    fn rust_b045721c1016c4ea(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b045721c1016c4ea"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b045721c1016c4ea(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B045721C1016C4EA,
        GROUP_NAME,
        "count_rust_0_2_a6277_adr6200_b045721c1016c4ea"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b045721c1016c4ea)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b045721c1016c4ea)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b045721c1016c4ea)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b045721c1016c4ea)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b045721c1016c4ea)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b045721c1016c4ea)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b045721c1016c4ea)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b045721c1016c4ea)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b045721c1016c4ea)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b045721c1016c4ea)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b045721c1016c4ea)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b045721c1016c4ea)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b045721c1016c4ea)]
    fn reference_b045721c1016c4ea(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b045721c1016c4ea"
        );
        std::hint::black_box(result)
    }
    fn setup_native_43168a49f0da2b31(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_43168A49F0DA2B31,
        GROUP_NAME,
        "count_pcre_0_2_adr6200_adr6400l_43168a49f0da2b31"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_43168a49f0da2b31)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_43168a49f0da2b31)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_43168a49f0da2b31)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_43168a49f0da2b31)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_43168a49f0da2b31)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_43168a49f0da2b31)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_43168a49f0da2b31)]
    #[bench::zero_run(args = (7usize), setup = setup_native_43168a49f0da2b31)]
    #[bench::space_run(args = (8usize), setup = setup_native_43168a49f0da2b31)]
    #[bench::newline_run(args = (9usize), setup = setup_native_43168a49f0da2b31)]
    #[bench::alternating(args = (10usize), setup = setup_native_43168a49f0da2b31)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_43168a49f0da2b31)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_43168a49f0da2b31)]
    fn native_43168a49f0da2b31(input: support::Input) -> usize {
        let result = native_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_43168a49f0da2b31"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_43168a49f0da2b31(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_43168A49F0DA2B31,
        GROUP_NAME,
        "count_rust_0_2_adr6200_adr6400l_43168a49f0da2b31"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_43168a49f0da2b31)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_43168a49f0da2b31)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_43168a49f0da2b31)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_43168a49f0da2b31)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_43168a49f0da2b31)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_43168a49f0da2b31)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_43168a49f0da2b31)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_43168a49f0da2b31)]
    #[bench::space_run(args = (8usize), setup = setup_rust_43168a49f0da2b31)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_43168a49f0da2b31)]
    #[bench::alternating(args = (10usize), setup = setup_rust_43168a49f0da2b31)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_43168a49f0da2b31)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_43168a49f0da2b31)]
    fn rust_43168a49f0da2b31(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_43168a49f0da2b31"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_43168a49f0da2b31(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_43168A49F0DA2B31,
        GROUP_NAME,
        "count_rust_0_2_adr6200_adr6400l_43168a49f0da2b31"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_43168a49f0da2b31)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_43168a49f0da2b31)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_43168a49f0da2b31)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_43168a49f0da2b31)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_43168a49f0da2b31)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_43168a49f0da2b31)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_43168a49f0da2b31)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_43168a49f0da2b31)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_43168a49f0da2b31)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_43168a49f0da2b31)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_43168a49f0da2b31)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_43168a49f0da2b31)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_43168a49f0da2b31)]
    fn reference_43168a49f0da2b31(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_43168a49f0da2b31"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a4051bd6143bf5f6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A4051BD6143BF5F6,
        GROUP_NAME,
        "count_rust_body_header_fields_from_a4051bd6143bf5f6"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a4051bd6143bf5f6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a4051bd6143bf5f6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a4051bd6143bf5f6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a4051bd6143bf5f6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a4051bd6143bf5f6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a4051bd6143bf5f6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a4051bd6143bf5f6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a4051bd6143bf5f6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a4051bd6143bf5f6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a4051bd6143bf5f6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a4051bd6143bf5f6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a4051bd6143bf5f6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a4051bd6143bf5f6)]
    fn rust_a4051bd6143bf5f6(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a4051bd6143bf5f6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a4051bd6143bf5f6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A4051BD6143BF5F6,
        GROUP_NAME,
        "count_rust_body_header_fields_from_a4051bd6143bf5f6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a4051bd6143bf5f6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a4051bd6143bf5f6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a4051bd6143bf5f6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a4051bd6143bf5f6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a4051bd6143bf5f6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a4051bd6143bf5f6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a4051bd6143bf5f6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a4051bd6143bf5f6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a4051bd6143bf5f6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a4051bd6143bf5f6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a4051bd6143bf5f6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a4051bd6143bf5f6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a4051bd6143bf5f6)]
    fn reference_a4051bd6143bf5f6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a4051bd6143bf5f6"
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
                criterion::BenchmarkId::new(NATIVE_4774C1FBD0EAE476.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_4774c1fbd0eae476(regime);
                    bencher.iter(|| native_4774c1fbd0eae476(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4774C1FBD0EAE476.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4774c1fbd0eae476(regime);
                    bencher.iter(|| rust_4774c1fbd0eae476(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4774C1FBD0EAE476.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4774c1fbd0eae476(regime);
                    bencher.iter(|| reference_4774c1fbd0eae476(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D188034C7E127272.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d188034c7e127272(regime);
                    bencher.iter(|| native_d188034c7e127272(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D188034C7E127272.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d188034c7e127272(regime);
                    bencher.iter(|| rust_d188034c7e127272(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D188034C7E127272.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d188034c7e127272(regime);
                    bencher.iter(|| reference_d188034c7e127272(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_91774B260AEF4786.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_91774b260aef4786(regime);
                    bencher.iter(|| native_91774b260aef4786(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_91774B260AEF4786.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_91774b260aef4786(regime);
                    bencher.iter(|| rust_91774b260aef4786(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_91774B260AEF4786.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_91774b260aef4786(regime);
                    bencher.iter(|| reference_91774b260aef4786(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_17322805BF2AA759.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_17322805bf2aa759(regime);
                    bencher.iter(|| native_17322805bf2aa759(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_17322805BF2AA759.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_17322805bf2aa759(regime);
                    bencher.iter(|| rust_17322805bf2aa759(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_17322805BF2AA759.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_17322805bf2aa759(regime);
                    bencher.iter(|| reference_17322805bf2aa759(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_7A07971A6C540E32.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_7a07971a6c540e32(regime);
                    bencher.iter(|| native_7a07971a6c540e32(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7A07971A6C540E32.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7a07971a6c540e32(regime);
                    bencher.iter(|| rust_7a07971a6c540e32(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7A07971A6C540E32.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7a07971a6c540e32(regime);
                    bencher.iter(|| reference_7a07971a6c540e32(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E84DF81A0547D685.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e84df81a0547d685(regime);
                    bencher.iter(|| native_e84df81a0547d685(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E84DF81A0547D685.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e84df81a0547d685(regime);
                    bencher.iter(|| rust_e84df81a0547d685(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E84DF81A0547D685.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e84df81a0547d685(regime);
                    bencher.iter(|| reference_e84df81a0547d685(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_8DE52455148148C0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_8de52455148148c0(regime);
                    bencher.iter(|| native_8de52455148148c0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8DE52455148148C0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8de52455148148c0(regime);
                    bencher.iter(|| rust_8de52455148148c0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8DE52455148148C0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8de52455148148c0(regime);
                    bencher.iter(|| reference_8de52455148148c0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B3B8A16331232744.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b3b8a16331232744(regime);
                    bencher.iter(|| native_b3b8a16331232744(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B3B8A16331232744.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b3b8a16331232744(regime);
                    bencher.iter(|| rust_b3b8a16331232744(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B3B8A16331232744.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b3b8a16331232744(regime);
                    bencher.iter(|| reference_b3b8a16331232744(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B54F064E72402AAE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b54f064e72402aae(regime);
                    bencher.iter(|| native_b54f064e72402aae(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B54F064E72402AAE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b54f064e72402aae(regime);
                    bencher.iter(|| rust_b54f064e72402aae(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B54F064E72402AAE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b54f064e72402aae(regime);
                    bencher.iter(|| reference_b54f064e72402aae(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_03F8D6E1F7A57DC2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_03f8d6e1f7a57dc2(regime);
                    bencher.iter(|| native_03f8d6e1f7a57dc2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_03F8D6E1F7A57DC2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_03f8d6e1f7a57dc2(regime);
                    bencher.iter(|| rust_03f8d6e1f7a57dc2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_03F8D6E1F7A57DC2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_03f8d6e1f7a57dc2(regime);
                    bencher.iter(|| reference_03f8d6e1f7a57dc2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_6485FC6D8BC16E83.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_6485fc6d8bc16e83(regime);
                    bencher.iter(|| native_6485fc6d8bc16e83(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6485FC6D8BC16E83.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6485fc6d8bc16e83(regime);
                    bencher.iter(|| rust_6485fc6d8bc16e83(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6485FC6D8BC16E83.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6485fc6d8bc16e83(regime);
                    bencher.iter(|| reference_6485fc6d8bc16e83(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_7B6FD485F34B3C0F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_7b6fd485f34b3c0f(regime);
                    bencher.iter(|| native_7b6fd485f34b3c0f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7B6FD485F34B3C0F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7b6fd485f34b3c0f(regime);
                    bencher.iter(|| rust_7b6fd485f34b3c0f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7B6FD485F34B3C0F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7b6fd485f34b3c0f(regime);
                    bencher.iter(|| reference_7b6fd485f34b3c0f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_CB2A04F80863928C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_cb2a04f80863928c(regime);
                    bencher.iter(|| native_cb2a04f80863928c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CB2A04F80863928C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_cb2a04f80863928c(regime);
                    bencher.iter(|| rust_cb2a04f80863928c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CB2A04F80863928C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_cb2a04f80863928c(regime);
                    bencher.iter(|| reference_cb2a04f80863928c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_588687EA6809C049.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_588687ea6809c049(regime);
                    bencher.iter(|| native_588687ea6809c049(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_588687EA6809C049.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_588687ea6809c049(regime);
                    bencher.iter(|| rust_588687ea6809c049(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_588687EA6809C049.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_588687ea6809c049(regime);
                    bencher.iter(|| reference_588687ea6809c049(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_6C435379B7377DDE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_6c435379b7377dde(regime);
                    bencher.iter(|| native_6c435379b7377dde(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6C435379B7377DDE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6c435379b7377dde(regime);
                    bencher.iter(|| rust_6c435379b7377dde(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6C435379B7377DDE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6c435379b7377dde(regime);
                    bencher.iter(|| reference_6c435379b7377dde(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_09097B4A07EB1146.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_09097b4a07eb1146(regime);
                    bencher.iter(|| native_09097b4a07eb1146(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_09097B4A07EB1146.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_09097b4a07eb1146(regime);
                    bencher.iter(|| rust_09097b4a07eb1146(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_09097B4A07EB1146.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_09097b4a07eb1146(regime);
                    bencher.iter(|| reference_09097b4a07eb1146(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_1DB1311855F10935.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_1db1311855f10935(regime);
                    bencher.iter(|| native_1db1311855f10935(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1DB1311855F10935.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1db1311855f10935(regime);
                    bencher.iter(|| rust_1db1311855f10935(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1DB1311855F10935.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1db1311855f10935(regime);
                    bencher.iter(|| reference_1db1311855f10935(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_604888438E206DE6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_604888438e206de6(regime);
                    bencher.iter(|| native_604888438e206de6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_604888438E206DE6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_604888438e206de6(regime);
                    bencher.iter(|| rust_604888438e206de6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_604888438E206DE6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_604888438e206de6(regime);
                    bencher.iter(|| reference_604888438e206de6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_542DF06BDA6C449D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_542df06bda6c449d(regime);
                    bencher.iter(|| native_542df06bda6c449d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_542DF06BDA6C449D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_542df06bda6c449d(regime);
                    bencher.iter(|| rust_542df06bda6c449d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_542DF06BDA6C449D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_542df06bda6c449d(regime);
                    bencher.iter(|| reference_542df06bda6c449d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_9783E97BFB90B628.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_9783e97bfb90b628(regime);
                    bencher.iter(|| native_9783e97bfb90b628(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9783E97BFB90B628.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9783e97bfb90b628(regime);
                    bencher.iter(|| rust_9783e97bfb90b628(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9783E97BFB90B628.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9783e97bfb90b628(regime);
                    bencher.iter(|| reference_9783e97bfb90b628(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_2D671B25118AC3F0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_2d671b25118ac3f0(regime);
                    bencher.iter(|| native_2d671b25118ac3f0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2D671B25118AC3F0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2d671b25118ac3f0(regime);
                    bencher.iter(|| rust_2d671b25118ac3f0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2D671B25118AC3F0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2d671b25118ac3f0(regime);
                    bencher.iter(|| reference_2d671b25118ac3f0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_2ADE146DFC86353E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_2ade146dfc86353e(regime);
                    bencher.iter(|| native_2ade146dfc86353e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2ADE146DFC86353E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2ade146dfc86353e(regime);
                    bencher.iter(|| rust_2ade146dfc86353e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2ADE146DFC86353E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2ade146dfc86353e(regime);
                    bencher.iter(|| reference_2ade146dfc86353e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_BBDF5A99EA595ED0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_bbdf5a99ea595ed0(regime);
                    bencher.iter(|| native_bbdf5a99ea595ed0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BBDF5A99EA595ED0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_bbdf5a99ea595ed0(regime);
                    bencher.iter(|| rust_bbdf5a99ea595ed0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BBDF5A99EA595ED0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_bbdf5a99ea595ed0(regime);
                    bencher.iter(|| reference_bbdf5a99ea595ed0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_75860DA86D853F85.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_75860da86d853f85(regime);
                    bencher.iter(|| native_75860da86d853f85(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_75860DA86D853F85.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_75860da86d853f85(regime);
                    bencher.iter(|| rust_75860da86d853f85(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_75860DA86D853F85.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_75860da86d853f85(regime);
                    bencher.iter(|| reference_75860da86d853f85(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_861B76399BAC5D17.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_861b76399bac5d17(regime);
                    bencher.iter(|| native_861b76399bac5d17(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_861B76399BAC5D17.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_861b76399bac5d17(regime);
                    bencher.iter(|| rust_861b76399bac5d17(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_861B76399BAC5D17.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_861b76399bac5d17(regime);
                    bencher.iter(|| reference_861b76399bac5d17(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F3169971211D9976.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f3169971211d9976(regime);
                    bencher.iter(|| native_f3169971211d9976(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F3169971211D9976.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f3169971211d9976(regime);
                    bencher.iter(|| rust_f3169971211d9976(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F3169971211D9976.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f3169971211d9976(regime);
                    bencher.iter(|| reference_f3169971211d9976(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_35607E1E938EDB02.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_35607e1e938edb02(regime);
                    bencher.iter(|| native_35607e1e938edb02(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_35607E1E938EDB02.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_35607e1e938edb02(regime);
                    bencher.iter(|| rust_35607e1e938edb02(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_35607E1E938EDB02.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_35607e1e938edb02(regime);
                    bencher.iter(|| reference_35607e1e938edb02(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C444CC8C8A166964.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c444cc8c8a166964(regime);
                    bencher.iter(|| native_c444cc8c8a166964(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C444CC8C8A166964.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c444cc8c8a166964(regime);
                    bencher.iter(|| rust_c444cc8c8a166964(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C444CC8C8A166964.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c444cc8c8a166964(regime);
                    bencher.iter(|| reference_c444cc8c8a166964(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_3F4CA55A2A95AB7B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_3f4ca55a2a95ab7b(regime);
                    bencher.iter(|| native_3f4ca55a2a95ab7b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3F4CA55A2A95AB7B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3f4ca55a2a95ab7b(regime);
                    bencher.iter(|| rust_3f4ca55a2a95ab7b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3F4CA55A2A95AB7B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3f4ca55a2a95ab7b(regime);
                    bencher.iter(|| reference_3f4ca55a2a95ab7b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B045721C1016C4EA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b045721c1016c4ea(regime);
                    bencher.iter(|| native_b045721c1016c4ea(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B045721C1016C4EA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b045721c1016c4ea(regime);
                    bencher.iter(|| rust_b045721c1016c4ea(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B045721C1016C4EA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b045721c1016c4ea(regime);
                    bencher.iter(|| reference_b045721c1016c4ea(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_43168A49F0DA2B31.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_43168a49f0da2b31(regime);
                    bencher.iter(|| native_43168a49f0da2b31(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_43168A49F0DA2B31.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_43168a49f0da2b31(regime);
                    bencher.iter(|| rust_43168a49f0da2b31(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_43168A49F0DA2B31.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_43168a49f0da2b31(regime);
                    bencher.iter(|| reference_43168a49f0da2b31(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A4051BD6143BF5F6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a4051bd6143bf5f6(regime);
                    bencher.iter(|| rust_a4051bd6143bf5f6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A4051BD6143BF5F6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a4051bd6143bf5f6(regime);
                    bencher.iter(|| reference_a4051bd6143bf5f6(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_4774C1FBD0EAE476 , RUST_4774C1FBD0EAE476 , REFERENCE_4774C1FBD0EAE476 , NATIVE_D188034C7E127272 , RUST_D188034C7E127272 , REFERENCE_D188034C7E127272 , NATIVE_91774B260AEF4786 , RUST_91774B260AEF4786 , REFERENCE_91774B260AEF4786 , NATIVE_17322805BF2AA759 , RUST_17322805BF2AA759 , REFERENCE_17322805BF2AA759 , NATIVE_7A07971A6C540E32 , RUST_7A07971A6C540E32 , REFERENCE_7A07971A6C540E32 , NATIVE_E84DF81A0547D685 , RUST_E84DF81A0547D685 , REFERENCE_E84DF81A0547D685 , NATIVE_8DE52455148148C0 , RUST_8DE52455148148C0 , REFERENCE_8DE52455148148C0 , NATIVE_B3B8A16331232744 , RUST_B3B8A16331232744 , REFERENCE_B3B8A16331232744 , NATIVE_B54F064E72402AAE , RUST_B54F064E72402AAE , REFERENCE_B54F064E72402AAE , NATIVE_03F8D6E1F7A57DC2 , RUST_03F8D6E1F7A57DC2 , REFERENCE_03F8D6E1F7A57DC2 , NATIVE_6485FC6D8BC16E83 , RUST_6485FC6D8BC16E83 , REFERENCE_6485FC6D8BC16E83 , NATIVE_7B6FD485F34B3C0F , RUST_7B6FD485F34B3C0F , REFERENCE_7B6FD485F34B3C0F , NATIVE_CB2A04F80863928C , RUST_CB2A04F80863928C , REFERENCE_CB2A04F80863928C , NATIVE_588687EA6809C049 , RUST_588687EA6809C049 , REFERENCE_588687EA6809C049 , NATIVE_6C435379B7377DDE , RUST_6C435379B7377DDE , REFERENCE_6C435379B7377DDE , NATIVE_09097B4A07EB1146 , RUST_09097B4A07EB1146 , REFERENCE_09097B4A07EB1146 , NATIVE_1DB1311855F10935 , RUST_1DB1311855F10935 , REFERENCE_1DB1311855F10935 , NATIVE_604888438E206DE6 , RUST_604888438E206DE6 , REFERENCE_604888438E206DE6 , NATIVE_542DF06BDA6C449D , RUST_542DF06BDA6C449D , REFERENCE_542DF06BDA6C449D , NATIVE_9783E97BFB90B628 , RUST_9783E97BFB90B628 , REFERENCE_9783E97BFB90B628 , NATIVE_2D671B25118AC3F0 , RUST_2D671B25118AC3F0 , REFERENCE_2D671B25118AC3F0 , NATIVE_2ADE146DFC86353E , RUST_2ADE146DFC86353E , REFERENCE_2ADE146DFC86353E , NATIVE_BBDF5A99EA595ED0 , RUST_BBDF5A99EA595ED0 , REFERENCE_BBDF5A99EA595ED0 , NATIVE_75860DA86D853F85 , RUST_75860DA86D853F85 , REFERENCE_75860DA86D853F85 , NATIVE_861B76399BAC5D17 , RUST_861B76399BAC5D17 , REFERENCE_861B76399BAC5D17 , NATIVE_F3169971211D9976 , RUST_F3169971211D9976 , REFERENCE_F3169971211D9976 , NATIVE_35607E1E938EDB02 , RUST_35607E1E938EDB02 , REFERENCE_35607E1E938EDB02 , NATIVE_C444CC8C8A166964 , RUST_C444CC8C8A166964 , REFERENCE_C444CC8C8A166964 , NATIVE_3F4CA55A2A95AB7B , RUST_3F4CA55A2A95AB7B , REFERENCE_3F4CA55A2A95AB7B , NATIVE_B045721C1016C4EA , RUST_B045721C1016C4EA , REFERENCE_B045721C1016C4EA , NATIVE_43168A49F0DA2B31 , RUST_43168A49F0DA2B31 , REFERENCE_43168A49F0DA2B31 , RUST_A4051BD6143BF5F6 , REFERENCE_A4051BD6143BF5F6] , } , } ,);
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
