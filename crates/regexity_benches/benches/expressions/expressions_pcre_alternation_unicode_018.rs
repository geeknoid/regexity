//! Count workloads for related pcre expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_pcre_alternation_unicode_018";
regexity::regex!(
    Native0,
    "; {0,2}(AEON|BRAVIO|FUSION|FUSION2IN1|Genio|EOS10|IEOS[^;/]*|IRON|Loox|LOOX|LOOX Plus|Motion|NOON|NOON_PRO|NEXT|OPOS|PEDI[^;/]*|PRIME[^;/]*|STUDYTAB|TABLO|Tablet-PC-4|UNO_X8|XELIO[^;/]*|Xelio ?\\d+ ?[Pp]ro|XENO10|XPRESS PRO)(?: Build|\\) AppleWebKit)",
    dialect = Pcre
);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(
    Rust0,
    "; {0,2}(AEON|BRAVIO|FUSION|FUSION2IN1|Genio|EOS10|IEOS[^;/]*|IRON|Loox|LOOX|LOOX Plus|Motion|NOON|NOON_PRO|NEXT|OPOS|PEDI[^;/]*|PRIME[^;/]*|STUDYTAB|TABLO|Tablet-PC-4|UNO_X8|XELIO[^;/]*|Xelio ?\\d+ ?[Pp]ro|XENO10|XPRESS PRO)(?: Build|\\) AppleWebKit)",
    dialect = Rust
);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(
    Native1,
    "; {0,2}(Orange Daytona|Pulse|Pulse Mini|Vodafone 858|C8500|C8600|C8650|C8660|Nexus 6P|ATH-.{1,200}?) Build[/ ]",
    dialect = Pcre
);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(
    Rust1,
    "; {0,2}(Orange Daytona|Pulse|Pulse Mini|Vodafone 858|C8500|C8600|C8650|C8660|Nexus 6P|ATH-.{1,200}?) Build[/ ]",
    dialect = Rust
);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(
    Native2,
    "; {0,2}(A11|A39|A37|A34|ST8|ST10|ST7|Smart Tab3|Smart Tab2|Titanium S\\d) +Build",
    dialect = Pcre
);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(
    Rust2,
    "; {0,2}(A11|A39|A37|A34|ST8|ST10|ST7|Smart Tab3|Smart Tab2|Titanium S\\d) +Build",
    dialect = Rust
);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(
    Native3,
    "; {0,2}(Zio|Hydro|Torque|Event|EVENT|Echo|Milano|Rise|URBANO PROGRESSO|WX04K|WX06K|WX10K|KYL21|101K|C5[12]\\d{2})(?: Build|\\) AppleWebKit)",
    dialect = Pcre
);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(
    Rust3,
    "; {0,2}(Zio|Hydro|Torque|Event|EVENT|Echo|Milano|Rise|URBANO PROGRESSO|WX04K|WX06K|WX10K|KYL21|101K|C5[12]\\d{2})(?: Build|\\) AppleWebKit)",
    dialect = Rust
);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(
    Native4,
    "; {0,2}[Aa]panda[ _\\-]([^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
    dialect = Pcre
);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(
    Rust4,
    "; {0,2}[Aa]panda[ _\\-]([^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
    dialect = Rust
);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(
    Native5,
    "; {0,2}(?:HTC[ _/])+([^ _/]+)(?:[ _/]([^ _/]+)|)(?:[/\\\\]1\\.0 | V|/| +)\\d+\\.\\d[\\d\\.]*(?: {0,2}Build|\\))",
    dialect = Pcre
);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(
    Rust5,
    "; {0,2}(?:HTC[ _/])+([^ _/]+)(?:[ _/]([^ _/]+)|)(?:[/\\\\]1\\.0 | V|/| +)\\d+\\.\\d[\\d\\.]*(?: {0,2}Build|\\))",
    dialect = Rust
);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(
    Native6,
    "; {0,2}(?:HTC[ _/])+([^ _/]+)(?:[ _/]([^ _/]+)(?:[ _/]([^ _/]+)|)|)(?:[/\\\\]1\\.0 | V|/| +)\\d+\\.\\d[\\d\\.]*(?: {0,2}Build|\\))",
    dialect = Pcre
);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(
    Rust6,
    "; {0,2}(?:HTC[ _/])+([^ _/]+)(?:[ _/]([^ _/]+)(?:[ _/]([^ _/]+)|)|)(?:[/\\\\]1\\.0 | V|/| +)\\d+\\.\\d[\\d\\.]*(?: {0,2}Build|\\))",
    dialect = Rust
);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(
    Native7,
    "; {0,2}(?:HTC[ _/])+([^ _/]+)(?:[ _/]([^ _/]+)(?:[ _/]([^ _/]+)(?:[ _/]([^ _/]+)|)|)|)(?:[/\\\\]1\\.0 | V|/| +)\\d+\\.\\d[\\d\\.]*(?: {0,2}Build|\\))",
    dialect = Pcre
);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(
    Rust7,
    "; {0,2}(?:HTC[ _/])+([^ _/]+)(?:[ _/]([^ _/]+)(?:[ _/]([^ _/]+)(?:[ _/]([^ _/]+)|)|)|)(?:[/\\\\]1\\.0 | V|/| +)\\d+\\.\\d[\\d\\.]*(?: {0,2}Build|\\))",
    dialect = Rust
);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(
    Native8,
    "; {0,2}(?:HTC[ _/])+([^ _/]+)(?:[/\\\\]1\\.0 | V|/| +)\\d+\\.\\d[\\d\\.]*(?: {0,2}Build|\\))",
    dialect = Pcre
);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(
    Rust8,
    "; {0,2}(?:HTC[ _/])+([^ _/]+)(?:[/\\\\]1\\.0 | V|/| +)\\d+\\.\\d[\\d\\.]*(?: {0,2}Build|\\))",
    dialect = Rust
);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(
    Native9,
    "; {0,2}(?:(?:HTC|htc)(?:_blocked|)[ _/])+([^ _/]+)(?:[ _/]([^ _/;\\)]+)|)(?: {0,2}Build|[;\\)]| - )",
    dialect = Pcre
);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(
    Rust9,
    "; {0,2}(?:(?:HTC|htc)(?:_blocked|)[ _/])+([^ _/]+)(?:[ _/]([^ _/;\\)]+)|)(?: {0,2}Build|[;\\)]| - )",
    dialect = Rust
);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(
    Native10,
    "; {0,2}(?:(?:HTC|htc)(?:_blocked|)[ _/])+([^ _/]+)(?:[ _/]([^ _/]+)(?:[ _/]([^ _/;\\)]+)|)|)(?: {0,2}Build|[;\\)]| - )",
    dialect = Pcre
);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(
    Rust10,
    "; {0,2}(?:(?:HTC|htc)(?:_blocked|)[ _/])+([^ _/]+)(?:[ _/]([^ _/]+)(?:[ _/]([^ _/;\\)]+)|)|)(?: {0,2}Build|[;\\)]| - )",
    dialect = Rust
);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(
    Native11,
    "; {0,2}(?:(?:HTC|htc)(?:_blocked|)[ _/])+([^ _/]+)(?:[ _/]([^ _/]+)(?:[ _/]([^ _/]+)(?:[ _/]([^ /;]+)|)|)|)(?: {0,2}Build|[;\\)]| - )",
    dialect = Pcre
);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(
    Rust11,
    "; {0,2}(?:(?:HTC|htc)(?:_blocked|)[ _/])+([^ _/]+)(?:[ _/]([^ _/]+)(?:[ _/]([^ _/]+)(?:[ _/]([^ /;]+)|)|)|)(?: {0,2}Build|[;\\)]| - )",
    dialect = Rust
);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(
    Native12,
    "; {0,2}(?:(?:HTC|htc)(?:_blocked|)[ _/])+([^ _/;]+)(?: {0,2}Build|[;\\)]| - )",
    dialect = Pcre
);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(
    Rust12,
    "; {0,2}(?:(?:HTC|htc)(?:_blocked|)[ _/])+([^ _/;]+)(?: {0,2}Build|[;\\)]| - )",
    dialect = Rust
);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(
    Native13,
    "; {0,2}[^;/]{1,100} Build/(?:CROSS|Cross)+[ _\\-]([^\\)]+)",
    dialect = Pcre
);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(
    Rust13,
    "; {0,2}[^;/]{1,100} Build/(?:CROSS|Cross)+[ _\\-]([^\\)]+)",
    dialect = Rust
);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(
    Native14,
    "; {0,2}([g|G]oogle)? (Pixel[ a-zA-z0-9]{1,100});(?: Build|.{0,50}\\) AppleWebKit)",
    dialect = Pcre
);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(
    Rust14,
    "; {0,2}([g|G]oogle)? (Pixel[ a-zA-z0-9]{1,100});(?: Build|.{0,50}\\) AppleWebKit)",
    dialect = Rust
);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(
    Native15,
    "; {0,2}([g|G]oogle)? (Pixel.{0,200}?)(?: Build|\\) AppleWebKit)",
    dialect = Pcre
);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(
    Rust15,
    "; {0,2}([g|G]oogle)? (Pixel.{0,200}?)(?: Build|\\) AppleWebKit)",
    dialect = Rust
);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(
    Native16,
    "; {0,2}(CUBE[ _])?([KU][0-9]+ ?GT.{0,200}?|A5300)(?: Build|\\) AppleWebKit)",
    dialect = Pcre
);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(
    Rust16,
    "; {0,2}(CUBE[ _])?([KU][0-9]+ ?GT.{0,200}?|A5300)(?: Build|\\) AppleWebKit)",
    dialect = Rust
);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(
    Native17,
    "; {0,2}(?:CJ[ -])?(ThL|THL)[ -]([^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
    dialect = Pcre
);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(
    Rust17,
    "; {0,2}(?:CJ[ -])?(ThL|THL)[ -]([^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
    dialect = Rust
);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(
    Native18,
    "; {0,2}(?:Touchlet )?(X10\\.[^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
    dialect = Pcre
);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(
    Rust18,
    "; {0,2}(?:Touchlet )?(X10\\.[^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
    dialect = Rust
);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(
    Native19,
    "; {0,2}(?:BMOBILE )?(Blu|BLU|DASH [^;/]{1,100}|VIVO 4\\.3|TANK 4\\.5)(?: Build|\\) AppleWebKit)",
    dialect = Pcre
);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(
    Rust19,
    "; {0,2}(?:BMOBILE )?(Blu|BLU|DASH [^;/]{1,100}|VIVO 4\\.3|TANK 4\\.5)(?: Build|\\) AppleWebKit)",
    dialect = Rust
);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(
    Native20,
    "Win(?:dows)? ?(95|98|3.1|NT|ME|2000|XP|Vista|7|CE)",
    dialect = Pcre
);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(
    Rust20,
    "Win(?:dows)? ?(95|98|3.1|NT|ME|2000|XP|Vista|7|CE)",
    dialect = Rust
);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(
    Native21,
    "; {0,2}(?:Cat)(Nova.{0,200}?)(?: Build|\\) AppleWebKit)",
    dialect = Pcre
);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(
    Rust21,
    "; {0,2}(?:Cat)(Nova.{0,200}?)(?: Build|\\) AppleWebKit)",
    dialect = Rust
);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(
    Native22,
    "; {0,2}HYUNDAI (T\\d[^/]{0,10})(?: Build|\\) AppleWebKit)",
    dialect = Pcre
);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(
    Rust22,
    "; {0,2}HYUNDAI (T\\d[^/]{0,10})(?: Build|\\) AppleWebKit)",
    dialect = Rust
);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(
    Native23,
    "https?://patch-diff\\.githubusercontent\\.com/raw/(.+)/(.+)/pull/(.+)\\.(?:diff|patch)",
    dialect = Pcre
);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(
    Rust23,
    "https?://patch-diff\\.githubusercontent\\.com/raw/(.+)/(.+)/pull/(.+)\\.(?:diff|patch)",
    dialect = Rust
);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(
    Native24,
    "https?://codeload\\.github\\.com/(.+)/(.+)/(?:tar\\.gz|zip)/(.+)",
    dialect = Pcre
);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(
    Rust24,
    "https?://codeload\\.github\\.com/(.+)/(.+)/(?:tar\\.gz|zip)/(.+)",
    dialect = Rust
);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(
    Native25,
    "; {0,2}(?:3Q_)([^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
    dialect = Pcre
);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(
    Rust25,
    "; {0,2}(?:3Q_)([^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
    dialect = Rust
);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(
    Native26,
    "; {0,2}Acer Iconia Tab ([^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
    dialect = Pcre
);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(
    Rust26,
    "; {0,2}Acer Iconia Tab ([^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
    dialect = Rust
);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(
    Native27,
    "; {0,2}HYUNDAI ([^;/]{1,10}?)(?: Build|\\) AppleWebKit)",
    dialect = Pcre
);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(
    Rust27,
    "; {0,2}HYUNDAI ([^;/]{1,10}?)(?: Build|\\) AppleWebKit)",
    dialect = Rust
);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(
    Native28,
    "; {0,2}MEDION ([^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
    dialect = Pcre
);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(
    Rust28,
    "; {0,2}MEDION ([^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
    dialect = Rust
);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(
    Native29,
    "; {0,2}GOCLEVER ([^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
    dialect = Pcre
);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(
    Rust29,
    "; {0,2}GOCLEVER ([^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
    dialect = Rust
);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(
    Native30,
    "; {0,2}CAPTIVA ([^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
    dialect = Pcre
);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(
    Rust30,
    "; {0,2}CAPTIVA ([^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
    dialect = Rust
);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(
    Native31,
    "; {0,2}Aoson ([^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
    dialect = Pcre
);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(
    Rust31,
    "; {0,2}Aoson ([^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
    dialect = Rust
);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 3878usize,
        id: "b9dc92ea1132bf36",
        pattern: "; {0,2}(AEON|BRAVIO|FUSION|FUSION2IN1|Genio|EOS10|IEOS[^;/]*|IRON|Loox|LOOX|LOOX Plus|Motion|NOON|NOON_PRO|NEXT|OPOS|PEDI[^;/]*|PRIME[^;/]*|STUDYTAB|TABLO|Tablet-PC-4|UNO_X8|XELIO[^;/]*|Xelio ?\\d+ ?[Pp]ro|XENO10|XPRESS PRO)(?: Build|\\) AppleWebKit)",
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
        index: 4026usize,
        id: "a5853a8c9b21ba6f",
        pattern: "; {0,2}(Orange Daytona|Pulse|Pulse Mini|Vodafone 858|C8500|C8600|C8650|C8660|Nexus 6P|ATH-.{1,200}?) Build[/ ]",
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
        index: 3866usize,
        id: "7944a6a9f584f899",
        pattern: "; {0,2}(A11|A39|A37|A34|ST8|ST10|ST7|Smart Tab3|Smart Tab2|Titanium S\\d) +Build",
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
        index: 4114usize,
        id: "7e337b5c3123ee03",
        pattern: "; {0,2}(Zio|Hydro|Torque|Event|EVENT|Echo|Milano|Rise|URBANO PROGRESSO|WX04K|WX06K|WX10K|KYL21|101K|C5[12]\\d{2})(?: Build|\\) AppleWebKit)",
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
        index: 4183usize,
        id: "b22b02887cec89c3",
        pattern: "; {0,2}[Aa]panda[ _\\-]([^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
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
        index: 3834usize,
        id: "1f4db62e62465628",
        pattern: "; {0,2}(?:HTC[ _/])+([^ _/]+)(?:[ _/]([^ _/]+)|)(?:[/\\\\]1\\.0 | V|/| +)\\d+\\.\\d[\\d\\.]*(?: {0,2}Build|\\))",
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
        index: 3833usize,
        id: "8d4a75bb9be625b4",
        pattern: "; {0,2}(?:HTC[ _/])+([^ _/]+)(?:[ _/]([^ _/]+)(?:[ _/]([^ _/]+)|)|)(?:[/\\\\]1\\.0 | V|/| +)\\d+\\.\\d[\\d\\.]*(?: {0,2}Build|\\))",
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
        index: 3832usize,
        id: "6836b8112e229486",
        pattern: "; {0,2}(?:HTC[ _/])+([^ _/]+)(?:[ _/]([^ _/]+)(?:[ _/]([^ _/]+)(?:[ _/]([^ _/]+)|)|)|)(?:[/\\\\]1\\.0 | V|/| +)\\d+\\.\\d[\\d\\.]*(?: {0,2}Build|\\))",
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
        index: 3835usize,
        id: "a7c9017c0d08bc7a",
        pattern: "; {0,2}(?:HTC[ _/])+([^ _/]+)(?:[/\\\\]1\\.0 | V|/| +)\\d+\\.\\d[\\d\\.]*(?: {0,2}Build|\\))",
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
        index: 3812usize,
        id: "b06572ff85bc39c1",
        pattern: "; {0,2}(?:(?:HTC|htc)(?:_blocked|)[ _/])+([^ _/]+)(?:[ _/]([^ _/;\\)]+)|)(?: {0,2}Build|[;\\)]| - )",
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
        index: 3813usize,
        id: "c915a11b320e55df",
        pattern: "; {0,2}(?:(?:HTC|htc)(?:_blocked|)[ _/])+([^ _/]+)(?:[ _/]([^ _/]+)(?:[ _/]([^ _/;\\)]+)|)|)(?: {0,2}Build|[;\\)]| - )",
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
        index: 3814usize,
        id: "b27362a133d43be9",
        pattern: "; {0,2}(?:(?:HTC|htc)(?:_blocked|)[ _/])+([^ _/]+)(?:[ _/]([^ _/]+)(?:[ _/]([^ _/]+)(?:[ _/]([^ /;]+)|)|)|)(?: {0,2}Build|[;\\)]| - )",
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
        index: 3811usize,
        id: "304f53a7b11f082e",
        pattern: "; {0,2}(?:(?:HTC|htc)(?:_blocked|)[ _/])+([^ _/;]+)(?: {0,2}Build|[;\\)]| - )",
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
        index: 4184usize,
        id: "b43c890717ed9853",
        pattern: "; {0,2}[^;/]{1,100} Build/(?:CROSS|Cross)+[ _\\-]([^\\)]+)",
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
        index: 4132usize,
        id: "cf5986f014f89148",
        pattern: "; {0,2}([g|G]oogle)? (Pixel[ a-zA-z0-9]{1,100});(?: Build|.{0,50}\\) AppleWebKit)",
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
        index: 4131usize,
        id: "6a02876ddefa595f",
        pattern: "; {0,2}([g|G]oogle)? (Pixel.{0,200}?)(?: Build|\\) AppleWebKit)",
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
        index: 3907usize,
        id: "124efe9f5fef30b9",
        pattern: "; {0,2}(CUBE[ _])?([KU][0-9]+ ?GT.{0,200}?|A5300)(?: Build|\\) AppleWebKit)",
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
        index: 3827usize,
        id: "bb5f9bc8ae843b3e",
        pattern: "; {0,2}(?:CJ[ -])?(ThL|THL)[ -]([^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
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
        index: 3855usize,
        id: "0c5e4252ede377cb",
        pattern: "; {0,2}(?:Touchlet )?(X10\\.[^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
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
        index: 3824usize,
        id: "3911987c29feb283",
        pattern: "; {0,2}(?:BMOBILE )?(Blu|BLU|DASH [^;/]{1,100}|VIVO 4\\.3|TANK 4\\.5)(?: Build|\\) AppleWebKit)",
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
        index: 5243usize,
        id: "2091b865eccc343a",
        pattern: "Win(?:dows)? ?(95|98|3.1|NT|ME|2000|XP|Vista|7|CE)",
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
        index: 3828usize,
        id: "1138327be0e71fb5",
        pattern: "; {0,2}(?:Cat)(Nova.{0,200}?)(?: Build|\\) AppleWebKit)",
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
        index: 4166usize,
        id: "611a12d4a0fd5972",
        pattern: "; {0,2}HYUNDAI (T\\d[^/]{0,10})(?: Build|\\) AppleWebKit)",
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
        index: 13437usize,
        id: "75e9ffa3f770b8f6",
        pattern: "https?://patch-diff\\.githubusercontent\\.com/raw/(.+)/(.+)/pull/(.+)\\.(?:diff|patch)",
        engine: "Ruby Onigmo",
        url: "https://github.com/Homebrew/brew/blob/129222b69eba9db6099742c4d1fd3ff49866b452/Library/Homebrew/rubocops/patches.rb",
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
        index: 13431usize,
        id: "061ceb95fe5aea3d",
        pattern: "https?://codeload\\.github\\.com/(.+)/(.+)/(?:tar\\.gz|zip)/(.+)",
        engine: "Ruby Onigmo",
        url: "https://github.com/Homebrew/brew/blob/129222b69eba9db6099742c4d1fd3ff49866b452/Library/Homebrew/rubocops/shared/url_helper.rb",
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
        index: 3817usize,
        id: "241eb43ece45c646",
        pattern: "; {0,2}(?:3Q_)([^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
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
        index: 4151usize,
        id: "25d90a79ac2a1154",
        pattern: "; {0,2}Acer Iconia Tab ([^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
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
        index: 4167usize,
        id: "7385f7924bfecce3",
        pattern: "; {0,2}HYUNDAI ([^;/]{1,10}?)(?: Build|\\) AppleWebKit)",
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
        index: 4172usize,
        id: "931e8bac85da51db",
        pattern: "; {0,2}MEDION ([^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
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
        index: 4162usize,
        id: "ba0abe1ca69041bc",
        pattern: "; {0,2}GOCLEVER ([^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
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
        index: 4158usize,
        id: "bad20a882f2334e9",
        pattern: "; {0,2}CAPTIVA ([^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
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
        index: 4154usize,
        id: "bd81855bca317ce7",
        pattern: "; {0,2}Aoson ([^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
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
    fn setup_native_b9dc92ea1132bf36(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B9DC92EA1132BF36,
        GROUP_NAME,
        "count_pcre_0_2_aeon_bravio_b9dc92ea1132bf36"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b9dc92ea1132bf36)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b9dc92ea1132bf36)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b9dc92ea1132bf36)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b9dc92ea1132bf36)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b9dc92ea1132bf36)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b9dc92ea1132bf36)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b9dc92ea1132bf36)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b9dc92ea1132bf36)]
    #[bench::space_run(args = (8usize), setup = setup_native_b9dc92ea1132bf36)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b9dc92ea1132bf36)]
    #[bench::alternating(args = (10usize), setup = setup_native_b9dc92ea1132bf36)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b9dc92ea1132bf36)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b9dc92ea1132bf36)]
    fn native_b9dc92ea1132bf36(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b9dc92ea1132bf36"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b9dc92ea1132bf36(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B9DC92EA1132BF36,
        GROUP_NAME,
        "count_rust_0_2_aeon_bravio_b9dc92ea1132bf36"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b9dc92ea1132bf36)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b9dc92ea1132bf36)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b9dc92ea1132bf36)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b9dc92ea1132bf36)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b9dc92ea1132bf36)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b9dc92ea1132bf36)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b9dc92ea1132bf36)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b9dc92ea1132bf36)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b9dc92ea1132bf36)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b9dc92ea1132bf36)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b9dc92ea1132bf36)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b9dc92ea1132bf36)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b9dc92ea1132bf36)]
    fn rust_b9dc92ea1132bf36(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b9dc92ea1132bf36"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b9dc92ea1132bf36(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B9DC92EA1132BF36,
        GROUP_NAME,
        "count_rust_0_2_aeon_bravio_b9dc92ea1132bf36"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b9dc92ea1132bf36)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b9dc92ea1132bf36)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b9dc92ea1132bf36)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b9dc92ea1132bf36)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b9dc92ea1132bf36)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b9dc92ea1132bf36)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b9dc92ea1132bf36)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b9dc92ea1132bf36)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b9dc92ea1132bf36)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b9dc92ea1132bf36)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b9dc92ea1132bf36)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b9dc92ea1132bf36)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b9dc92ea1132bf36)]
    fn reference_b9dc92ea1132bf36(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b9dc92ea1132bf36"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a5853a8c9b21ba6f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A5853A8C9B21BA6F,
        GROUP_NAME,
        "count_pcre_0_2_orange_daytona_a5853a8c9b21ba6f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a5853a8c9b21ba6f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a5853a8c9b21ba6f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a5853a8c9b21ba6f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a5853a8c9b21ba6f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a5853a8c9b21ba6f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a5853a8c9b21ba6f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a5853a8c9b21ba6f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a5853a8c9b21ba6f)]
    #[bench::space_run(args = (8usize), setup = setup_native_a5853a8c9b21ba6f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a5853a8c9b21ba6f)]
    #[bench::alternating(args = (10usize), setup = setup_native_a5853a8c9b21ba6f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a5853a8c9b21ba6f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a5853a8c9b21ba6f)]
    fn native_a5853a8c9b21ba6f(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a5853a8c9b21ba6f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a5853a8c9b21ba6f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A5853A8C9B21BA6F,
        GROUP_NAME,
        "count_rust_0_2_orange_daytona_a5853a8c9b21ba6f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a5853a8c9b21ba6f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a5853a8c9b21ba6f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a5853a8c9b21ba6f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a5853a8c9b21ba6f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a5853a8c9b21ba6f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a5853a8c9b21ba6f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a5853a8c9b21ba6f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a5853a8c9b21ba6f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a5853a8c9b21ba6f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a5853a8c9b21ba6f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a5853a8c9b21ba6f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a5853a8c9b21ba6f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a5853a8c9b21ba6f)]
    fn rust_a5853a8c9b21ba6f(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a5853a8c9b21ba6f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a5853a8c9b21ba6f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A5853A8C9B21BA6F,
        GROUP_NAME,
        "count_rust_0_2_orange_daytona_a5853a8c9b21ba6f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a5853a8c9b21ba6f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a5853a8c9b21ba6f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a5853a8c9b21ba6f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a5853a8c9b21ba6f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a5853a8c9b21ba6f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a5853a8c9b21ba6f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a5853a8c9b21ba6f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a5853a8c9b21ba6f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a5853a8c9b21ba6f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a5853a8c9b21ba6f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a5853a8c9b21ba6f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a5853a8c9b21ba6f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a5853a8c9b21ba6f)]
    fn reference_a5853a8c9b21ba6f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a5853a8c9b21ba6f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_7944a6a9f584f899(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_7944A6A9F584F899,
        GROUP_NAME,
        "count_pcre_0_2_a11_a39_7944a6a9f584f899"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_7944a6a9f584f899)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_7944a6a9f584f899)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_7944a6a9f584f899)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_7944a6a9f584f899)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_7944a6a9f584f899)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_7944a6a9f584f899)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_7944a6a9f584f899)]
    #[bench::zero_run(args = (7usize), setup = setup_native_7944a6a9f584f899)]
    #[bench::space_run(args = (8usize), setup = setup_native_7944a6a9f584f899)]
    #[bench::newline_run(args = (9usize), setup = setup_native_7944a6a9f584f899)]
    #[bench::alternating(args = (10usize), setup = setup_native_7944a6a9f584f899)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_7944a6a9f584f899)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_7944a6a9f584f899)]
    fn native_7944a6a9f584f899(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_7944a6a9f584f899"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7944a6a9f584f899(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7944A6A9F584F899,
        GROUP_NAME,
        "count_rust_0_2_a11_a39_7944a6a9f584f899"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7944a6a9f584f899)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7944a6a9f584f899)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7944a6a9f584f899)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7944a6a9f584f899)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7944a6a9f584f899)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7944a6a9f584f899)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7944a6a9f584f899)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7944a6a9f584f899)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7944a6a9f584f899)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7944a6a9f584f899)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7944a6a9f584f899)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7944a6a9f584f899)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7944a6a9f584f899)]
    fn rust_7944a6a9f584f899(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7944a6a9f584f899"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7944a6a9f584f899(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7944A6A9F584F899,
        GROUP_NAME,
        "count_rust_0_2_a11_a39_7944a6a9f584f899"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7944a6a9f584f899)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7944a6a9f584f899)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7944a6a9f584f899)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7944a6a9f584f899)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7944a6a9f584f899)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7944a6a9f584f899)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7944a6a9f584f899)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7944a6a9f584f899)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7944a6a9f584f899)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7944a6a9f584f899)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7944a6a9f584f899)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7944a6a9f584f899)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7944a6a9f584f899)]
    fn reference_7944a6a9f584f899(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7944a6a9f584f899"
        );
        std::hint::black_box(result)
    }
    fn setup_native_7e337b5c3123ee03(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_7E337B5C3123EE03,
        GROUP_NAME,
        "count_pcre_0_2_zio_hydro_7e337b5c3123ee03"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_7e337b5c3123ee03)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_7e337b5c3123ee03)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_7e337b5c3123ee03)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_7e337b5c3123ee03)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_7e337b5c3123ee03)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_7e337b5c3123ee03)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_7e337b5c3123ee03)]
    #[bench::zero_run(args = (7usize), setup = setup_native_7e337b5c3123ee03)]
    #[bench::space_run(args = (8usize), setup = setup_native_7e337b5c3123ee03)]
    #[bench::newline_run(args = (9usize), setup = setup_native_7e337b5c3123ee03)]
    #[bench::alternating(args = (10usize), setup = setup_native_7e337b5c3123ee03)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_7e337b5c3123ee03)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_7e337b5c3123ee03)]
    fn native_7e337b5c3123ee03(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_7e337b5c3123ee03"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7e337b5c3123ee03(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7E337B5C3123EE03,
        GROUP_NAME,
        "count_rust_0_2_zio_hydro_7e337b5c3123ee03"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7e337b5c3123ee03)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7e337b5c3123ee03)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7e337b5c3123ee03)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7e337b5c3123ee03)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7e337b5c3123ee03)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7e337b5c3123ee03)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7e337b5c3123ee03)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7e337b5c3123ee03)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7e337b5c3123ee03)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7e337b5c3123ee03)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7e337b5c3123ee03)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7e337b5c3123ee03)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7e337b5c3123ee03)]
    fn rust_7e337b5c3123ee03(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7e337b5c3123ee03"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7e337b5c3123ee03(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7E337B5C3123EE03,
        GROUP_NAME,
        "count_rust_0_2_zio_hydro_7e337b5c3123ee03"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7e337b5c3123ee03)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7e337b5c3123ee03)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7e337b5c3123ee03)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7e337b5c3123ee03)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7e337b5c3123ee03)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7e337b5c3123ee03)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7e337b5c3123ee03)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7e337b5c3123ee03)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7e337b5c3123ee03)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7e337b5c3123ee03)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7e337b5c3123ee03)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7e337b5c3123ee03)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7e337b5c3123ee03)]
    fn reference_7e337b5c3123ee03(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7e337b5c3123ee03"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b22b02887cec89c3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B22B02887CEC89C3,
        GROUP_NAME,
        "count_pcre_0_2_aa_panda_b22b02887cec89c3"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b22b02887cec89c3)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b22b02887cec89c3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b22b02887cec89c3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b22b02887cec89c3)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b22b02887cec89c3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b22b02887cec89c3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b22b02887cec89c3)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b22b02887cec89c3)]
    #[bench::space_run(args = (8usize), setup = setup_native_b22b02887cec89c3)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b22b02887cec89c3)]
    #[bench::alternating(args = (10usize), setup = setup_native_b22b02887cec89c3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b22b02887cec89c3)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b22b02887cec89c3)]
    fn native_b22b02887cec89c3(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b22b02887cec89c3"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b22b02887cec89c3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B22B02887CEC89C3,
        GROUP_NAME,
        "count_rust_0_2_aa_panda_b22b02887cec89c3"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b22b02887cec89c3)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b22b02887cec89c3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b22b02887cec89c3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b22b02887cec89c3)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b22b02887cec89c3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b22b02887cec89c3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b22b02887cec89c3)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b22b02887cec89c3)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b22b02887cec89c3)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b22b02887cec89c3)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b22b02887cec89c3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b22b02887cec89c3)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b22b02887cec89c3)]
    fn rust_b22b02887cec89c3(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b22b02887cec89c3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b22b02887cec89c3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B22B02887CEC89C3,
        GROUP_NAME,
        "count_rust_0_2_aa_panda_b22b02887cec89c3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b22b02887cec89c3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b22b02887cec89c3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b22b02887cec89c3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b22b02887cec89c3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b22b02887cec89c3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b22b02887cec89c3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b22b02887cec89c3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b22b02887cec89c3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b22b02887cec89c3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b22b02887cec89c3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b22b02887cec89c3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b22b02887cec89c3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b22b02887cec89c3)]
    fn reference_b22b02887cec89c3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b22b02887cec89c3"
        );
        std::hint::black_box(result)
    }
    fn setup_native_1f4db62e62465628(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_1F4DB62E62465628,
        GROUP_NAME,
        "count_pcre_0_2_htc_1_1f4db62e62465628"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_1f4db62e62465628)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_1f4db62e62465628)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_1f4db62e62465628)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_1f4db62e62465628)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_1f4db62e62465628)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_1f4db62e62465628)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_1f4db62e62465628)]
    #[bench::zero_run(args = (7usize), setup = setup_native_1f4db62e62465628)]
    #[bench::space_run(args = (8usize), setup = setup_native_1f4db62e62465628)]
    #[bench::newline_run(args = (9usize), setup = setup_native_1f4db62e62465628)]
    #[bench::alternating(args = (10usize), setup = setup_native_1f4db62e62465628)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_1f4db62e62465628)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_1f4db62e62465628)]
    fn native_1f4db62e62465628(input: support::Input) -> usize {
        let result = native_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_1f4db62e62465628"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1f4db62e62465628(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1F4DB62E62465628,
        GROUP_NAME,
        "count_rust_0_2_htc_1_1f4db62e62465628"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1f4db62e62465628)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1f4db62e62465628)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1f4db62e62465628)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1f4db62e62465628)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1f4db62e62465628)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1f4db62e62465628)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1f4db62e62465628)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1f4db62e62465628)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1f4db62e62465628)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1f4db62e62465628)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1f4db62e62465628)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1f4db62e62465628)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1f4db62e62465628)]
    fn rust_1f4db62e62465628(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1f4db62e62465628"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1f4db62e62465628(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1F4DB62E62465628,
        GROUP_NAME,
        "count_rust_0_2_htc_1_1f4db62e62465628"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1f4db62e62465628)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1f4db62e62465628)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1f4db62e62465628)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1f4db62e62465628)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1f4db62e62465628)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1f4db62e62465628)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1f4db62e62465628)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1f4db62e62465628)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1f4db62e62465628)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1f4db62e62465628)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1f4db62e62465628)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1f4db62e62465628)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1f4db62e62465628)]
    fn reference_1f4db62e62465628(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1f4db62e62465628"
        );
        std::hint::black_box(result)
    }
    fn setup_native_8d4a75bb9be625b4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_8D4A75BB9BE625B4,
        GROUP_NAME,
        "count_pcre_0_2_htc_1_8d4a75bb9be625b4"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_8d4a75bb9be625b4)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_8d4a75bb9be625b4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_8d4a75bb9be625b4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_8d4a75bb9be625b4)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_8d4a75bb9be625b4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_8d4a75bb9be625b4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_8d4a75bb9be625b4)]
    #[bench::zero_run(args = (7usize), setup = setup_native_8d4a75bb9be625b4)]
    #[bench::space_run(args = (8usize), setup = setup_native_8d4a75bb9be625b4)]
    #[bench::newline_run(args = (9usize), setup = setup_native_8d4a75bb9be625b4)]
    #[bench::alternating(args = (10usize), setup = setup_native_8d4a75bb9be625b4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_8d4a75bb9be625b4)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_8d4a75bb9be625b4)]
    fn native_8d4a75bb9be625b4(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_8d4a75bb9be625b4"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8d4a75bb9be625b4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8D4A75BB9BE625B4,
        GROUP_NAME,
        "count_rust_0_2_htc_1_8d4a75bb9be625b4"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8d4a75bb9be625b4)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8d4a75bb9be625b4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8d4a75bb9be625b4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8d4a75bb9be625b4)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8d4a75bb9be625b4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8d4a75bb9be625b4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8d4a75bb9be625b4)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8d4a75bb9be625b4)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8d4a75bb9be625b4)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8d4a75bb9be625b4)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8d4a75bb9be625b4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8d4a75bb9be625b4)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8d4a75bb9be625b4)]
    fn rust_8d4a75bb9be625b4(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8d4a75bb9be625b4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8d4a75bb9be625b4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8D4A75BB9BE625B4,
        GROUP_NAME,
        "count_rust_0_2_htc_1_8d4a75bb9be625b4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8d4a75bb9be625b4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8d4a75bb9be625b4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8d4a75bb9be625b4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8d4a75bb9be625b4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8d4a75bb9be625b4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8d4a75bb9be625b4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8d4a75bb9be625b4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8d4a75bb9be625b4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8d4a75bb9be625b4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8d4a75bb9be625b4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8d4a75bb9be625b4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8d4a75bb9be625b4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8d4a75bb9be625b4)]
    fn reference_8d4a75bb9be625b4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8d4a75bb9be625b4"
        );
        std::hint::black_box(result)
    }
    fn setup_native_6836b8112e229486(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_6836B8112E229486,
        GROUP_NAME,
        "count_pcre_0_2_htc_1_6836b8112e229486"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_6836b8112e229486)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_6836b8112e229486)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_6836b8112e229486)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_6836b8112e229486)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_6836b8112e229486)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_6836b8112e229486)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_6836b8112e229486)]
    #[bench::zero_run(args = (7usize), setup = setup_native_6836b8112e229486)]
    #[bench::space_run(args = (8usize), setup = setup_native_6836b8112e229486)]
    #[bench::newline_run(args = (9usize), setup = setup_native_6836b8112e229486)]
    #[bench::alternating(args = (10usize), setup = setup_native_6836b8112e229486)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_6836b8112e229486)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_6836b8112e229486)]
    fn native_6836b8112e229486(input: support::Input) -> usize {
        let result = native_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_6836b8112e229486"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6836b8112e229486(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6836B8112E229486,
        GROUP_NAME,
        "count_rust_0_2_htc_1_6836b8112e229486"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6836b8112e229486)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6836b8112e229486)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6836b8112e229486)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6836b8112e229486)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6836b8112e229486)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6836b8112e229486)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6836b8112e229486)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6836b8112e229486)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6836b8112e229486)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6836b8112e229486)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6836b8112e229486)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6836b8112e229486)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6836b8112e229486)]
    fn rust_6836b8112e229486(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6836b8112e229486"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6836b8112e229486(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6836B8112E229486,
        GROUP_NAME,
        "count_rust_0_2_htc_1_6836b8112e229486"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6836b8112e229486)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6836b8112e229486)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6836b8112e229486)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6836b8112e229486)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6836b8112e229486)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6836b8112e229486)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6836b8112e229486)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6836b8112e229486)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6836b8112e229486)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6836b8112e229486)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6836b8112e229486)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6836b8112e229486)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6836b8112e229486)]
    fn reference_6836b8112e229486(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6836b8112e229486"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a7c9017c0d08bc7a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A7C9017C0D08BC7A,
        GROUP_NAME,
        "count_pcre_0_2_htc_1_a7c9017c0d08bc7a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a7c9017c0d08bc7a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a7c9017c0d08bc7a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a7c9017c0d08bc7a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a7c9017c0d08bc7a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a7c9017c0d08bc7a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a7c9017c0d08bc7a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a7c9017c0d08bc7a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a7c9017c0d08bc7a)]
    #[bench::space_run(args = (8usize), setup = setup_native_a7c9017c0d08bc7a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a7c9017c0d08bc7a)]
    #[bench::alternating(args = (10usize), setup = setup_native_a7c9017c0d08bc7a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a7c9017c0d08bc7a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a7c9017c0d08bc7a)]
    fn native_a7c9017c0d08bc7a(input: support::Input) -> usize {
        let result = native_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a7c9017c0d08bc7a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a7c9017c0d08bc7a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A7C9017C0D08BC7A,
        GROUP_NAME,
        "count_rust_0_2_htc_1_a7c9017c0d08bc7a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a7c9017c0d08bc7a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a7c9017c0d08bc7a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a7c9017c0d08bc7a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a7c9017c0d08bc7a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a7c9017c0d08bc7a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a7c9017c0d08bc7a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a7c9017c0d08bc7a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a7c9017c0d08bc7a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a7c9017c0d08bc7a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a7c9017c0d08bc7a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a7c9017c0d08bc7a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a7c9017c0d08bc7a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a7c9017c0d08bc7a)]
    fn rust_a7c9017c0d08bc7a(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a7c9017c0d08bc7a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a7c9017c0d08bc7a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A7C9017C0D08BC7A,
        GROUP_NAME,
        "count_rust_0_2_htc_1_a7c9017c0d08bc7a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a7c9017c0d08bc7a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a7c9017c0d08bc7a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a7c9017c0d08bc7a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a7c9017c0d08bc7a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a7c9017c0d08bc7a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a7c9017c0d08bc7a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a7c9017c0d08bc7a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a7c9017c0d08bc7a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a7c9017c0d08bc7a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a7c9017c0d08bc7a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a7c9017c0d08bc7a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a7c9017c0d08bc7a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a7c9017c0d08bc7a)]
    fn reference_a7c9017c0d08bc7a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a7c9017c0d08bc7a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b06572ff85bc39c1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B06572FF85BC39C1,
        GROUP_NAME,
        "count_pcre_0_2_htc_htc_b06572ff85bc39c1"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b06572ff85bc39c1)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b06572ff85bc39c1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b06572ff85bc39c1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b06572ff85bc39c1)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b06572ff85bc39c1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b06572ff85bc39c1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b06572ff85bc39c1)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b06572ff85bc39c1)]
    #[bench::space_run(args = (8usize), setup = setup_native_b06572ff85bc39c1)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b06572ff85bc39c1)]
    #[bench::alternating(args = (10usize), setup = setup_native_b06572ff85bc39c1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b06572ff85bc39c1)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b06572ff85bc39c1)]
    fn native_b06572ff85bc39c1(input: support::Input) -> usize {
        let result = native_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b06572ff85bc39c1"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b06572ff85bc39c1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B06572FF85BC39C1,
        GROUP_NAME,
        "count_rust_0_2_htc_htc_b06572ff85bc39c1"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b06572ff85bc39c1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b06572ff85bc39c1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b06572ff85bc39c1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b06572ff85bc39c1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b06572ff85bc39c1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b06572ff85bc39c1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b06572ff85bc39c1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b06572ff85bc39c1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b06572ff85bc39c1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b06572ff85bc39c1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b06572ff85bc39c1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b06572ff85bc39c1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b06572ff85bc39c1)]
    fn rust_b06572ff85bc39c1(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b06572ff85bc39c1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b06572ff85bc39c1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B06572FF85BC39C1,
        GROUP_NAME,
        "count_rust_0_2_htc_htc_b06572ff85bc39c1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b06572ff85bc39c1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b06572ff85bc39c1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b06572ff85bc39c1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b06572ff85bc39c1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b06572ff85bc39c1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b06572ff85bc39c1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b06572ff85bc39c1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b06572ff85bc39c1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b06572ff85bc39c1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b06572ff85bc39c1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b06572ff85bc39c1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b06572ff85bc39c1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b06572ff85bc39c1)]
    fn reference_b06572ff85bc39c1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b06572ff85bc39c1"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c915a11b320e55df(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_C915A11B320E55DF,
        GROUP_NAME,
        "count_pcre_0_2_htc_htc_c915a11b320e55df"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_c915a11b320e55df)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c915a11b320e55df)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c915a11b320e55df)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c915a11b320e55df)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c915a11b320e55df)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c915a11b320e55df)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c915a11b320e55df)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c915a11b320e55df)]
    #[bench::space_run(args = (8usize), setup = setup_native_c915a11b320e55df)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c915a11b320e55df)]
    #[bench::alternating(args = (10usize), setup = setup_native_c915a11b320e55df)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c915a11b320e55df)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c915a11b320e55df)]
    fn native_c915a11b320e55df(input: support::Input) -> usize {
        let result = native_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c915a11b320e55df"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c915a11b320e55df(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C915A11B320E55DF,
        GROUP_NAME,
        "count_rust_0_2_htc_htc_c915a11b320e55df"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c915a11b320e55df)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c915a11b320e55df)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c915a11b320e55df)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c915a11b320e55df)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c915a11b320e55df)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c915a11b320e55df)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c915a11b320e55df)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c915a11b320e55df)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c915a11b320e55df)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c915a11b320e55df)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c915a11b320e55df)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c915a11b320e55df)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c915a11b320e55df)]
    fn rust_c915a11b320e55df(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c915a11b320e55df"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c915a11b320e55df(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C915A11B320E55DF,
        GROUP_NAME,
        "count_rust_0_2_htc_htc_c915a11b320e55df"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c915a11b320e55df)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c915a11b320e55df)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c915a11b320e55df)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c915a11b320e55df)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c915a11b320e55df)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c915a11b320e55df)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c915a11b320e55df)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c915a11b320e55df)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c915a11b320e55df)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c915a11b320e55df)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c915a11b320e55df)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c915a11b320e55df)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c915a11b320e55df)]
    fn reference_c915a11b320e55df(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c915a11b320e55df"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b27362a133d43be9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B27362A133D43BE9,
        GROUP_NAME,
        "count_pcre_0_2_htc_htc_b27362a133d43be9"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b27362a133d43be9)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b27362a133d43be9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b27362a133d43be9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b27362a133d43be9)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b27362a133d43be9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b27362a133d43be9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b27362a133d43be9)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b27362a133d43be9)]
    #[bench::space_run(args = (8usize), setup = setup_native_b27362a133d43be9)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b27362a133d43be9)]
    #[bench::alternating(args = (10usize), setup = setup_native_b27362a133d43be9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b27362a133d43be9)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b27362a133d43be9)]
    fn native_b27362a133d43be9(input: support::Input) -> usize {
        let result = native_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b27362a133d43be9"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b27362a133d43be9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B27362A133D43BE9,
        GROUP_NAME,
        "count_rust_0_2_htc_htc_b27362a133d43be9"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b27362a133d43be9)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b27362a133d43be9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b27362a133d43be9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b27362a133d43be9)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b27362a133d43be9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b27362a133d43be9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b27362a133d43be9)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b27362a133d43be9)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b27362a133d43be9)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b27362a133d43be9)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b27362a133d43be9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b27362a133d43be9)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b27362a133d43be9)]
    fn rust_b27362a133d43be9(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b27362a133d43be9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b27362a133d43be9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B27362A133D43BE9,
        GROUP_NAME,
        "count_rust_0_2_htc_htc_b27362a133d43be9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b27362a133d43be9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b27362a133d43be9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b27362a133d43be9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b27362a133d43be9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b27362a133d43be9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b27362a133d43be9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b27362a133d43be9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b27362a133d43be9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b27362a133d43be9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b27362a133d43be9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b27362a133d43be9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b27362a133d43be9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b27362a133d43be9)]
    fn reference_b27362a133d43be9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b27362a133d43be9"
        );
        std::hint::black_box(result)
    }
    fn setup_native_304f53a7b11f082e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_304F53A7B11F082E,
        GROUP_NAME,
        "count_pcre_0_2_htc_htc_304f53a7b11f082e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_304f53a7b11f082e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_304f53a7b11f082e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_304f53a7b11f082e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_304f53a7b11f082e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_304f53a7b11f082e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_304f53a7b11f082e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_304f53a7b11f082e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_304f53a7b11f082e)]
    #[bench::space_run(args = (8usize), setup = setup_native_304f53a7b11f082e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_304f53a7b11f082e)]
    #[bench::alternating(args = (10usize), setup = setup_native_304f53a7b11f082e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_304f53a7b11f082e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_304f53a7b11f082e)]
    fn native_304f53a7b11f082e(input: support::Input) -> usize {
        let result = native_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_304f53a7b11f082e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_304f53a7b11f082e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_304F53A7B11F082E,
        GROUP_NAME,
        "count_rust_0_2_htc_htc_304f53a7b11f082e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_304f53a7b11f082e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_304f53a7b11f082e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_304f53a7b11f082e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_304f53a7b11f082e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_304f53a7b11f082e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_304f53a7b11f082e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_304f53a7b11f082e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_304f53a7b11f082e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_304f53a7b11f082e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_304f53a7b11f082e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_304f53a7b11f082e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_304f53a7b11f082e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_304f53a7b11f082e)]
    fn rust_304f53a7b11f082e(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_304f53a7b11f082e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_304f53a7b11f082e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_304F53A7B11F082E,
        GROUP_NAME,
        "count_rust_0_2_htc_htc_304f53a7b11f082e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_304f53a7b11f082e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_304f53a7b11f082e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_304f53a7b11f082e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_304f53a7b11f082e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_304f53a7b11f082e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_304f53a7b11f082e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_304f53a7b11f082e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_304f53a7b11f082e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_304f53a7b11f082e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_304f53a7b11f082e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_304f53a7b11f082e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_304f53a7b11f082e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_304f53a7b11f082e)]
    fn reference_304f53a7b11f082e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_304f53a7b11f082e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b43c890717ed9853(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B43C890717ED9853,
        GROUP_NAME,
        "count_pcre_0_2_1_100_b43c890717ed9853"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b43c890717ed9853)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b43c890717ed9853)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b43c890717ed9853)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b43c890717ed9853)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b43c890717ed9853)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b43c890717ed9853)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b43c890717ed9853)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b43c890717ed9853)]
    #[bench::space_run(args = (8usize), setup = setup_native_b43c890717ed9853)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b43c890717ed9853)]
    #[bench::alternating(args = (10usize), setup = setup_native_b43c890717ed9853)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b43c890717ed9853)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b43c890717ed9853)]
    fn native_b43c890717ed9853(input: support::Input) -> usize {
        let result = native_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b43c890717ed9853"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b43c890717ed9853(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B43C890717ED9853,
        GROUP_NAME,
        "count_rust_0_2_1_100_b43c890717ed9853"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b43c890717ed9853)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b43c890717ed9853)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b43c890717ed9853)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b43c890717ed9853)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b43c890717ed9853)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b43c890717ed9853)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b43c890717ed9853)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b43c890717ed9853)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b43c890717ed9853)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b43c890717ed9853)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b43c890717ed9853)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b43c890717ed9853)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b43c890717ed9853)]
    fn rust_b43c890717ed9853(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b43c890717ed9853"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b43c890717ed9853(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B43C890717ED9853,
        GROUP_NAME,
        "count_rust_0_2_1_100_b43c890717ed9853"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b43c890717ed9853)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b43c890717ed9853)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b43c890717ed9853)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b43c890717ed9853)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b43c890717ed9853)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b43c890717ed9853)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b43c890717ed9853)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b43c890717ed9853)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b43c890717ed9853)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b43c890717ed9853)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b43c890717ed9853)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b43c890717ed9853)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b43c890717ed9853)]
    fn reference_b43c890717ed9853(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b43c890717ed9853"
        );
        std::hint::black_box(result)
    }
    fn setup_native_cf5986f014f89148(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_CF5986F014F89148,
        GROUP_NAME,
        "count_pcre_0_2_g_g_cf5986f014f89148"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_cf5986f014f89148)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_cf5986f014f89148)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_cf5986f014f89148)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_cf5986f014f89148)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_cf5986f014f89148)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_cf5986f014f89148)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_cf5986f014f89148)]
    #[bench::zero_run(args = (7usize), setup = setup_native_cf5986f014f89148)]
    #[bench::space_run(args = (8usize), setup = setup_native_cf5986f014f89148)]
    #[bench::newline_run(args = (9usize), setup = setup_native_cf5986f014f89148)]
    #[bench::alternating(args = (10usize), setup = setup_native_cf5986f014f89148)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_cf5986f014f89148)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_cf5986f014f89148)]
    fn native_cf5986f014f89148(input: support::Input) -> usize {
        let result = native_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_cf5986f014f89148"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_cf5986f014f89148(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_CF5986F014F89148,
        GROUP_NAME,
        "count_rust_0_2_g_g_cf5986f014f89148"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_cf5986f014f89148)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_cf5986f014f89148)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_cf5986f014f89148)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_cf5986f014f89148)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_cf5986f014f89148)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_cf5986f014f89148)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_cf5986f014f89148)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_cf5986f014f89148)]
    #[bench::space_run(args = (8usize), setup = setup_rust_cf5986f014f89148)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_cf5986f014f89148)]
    #[bench::alternating(args = (10usize), setup = setup_rust_cf5986f014f89148)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_cf5986f014f89148)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_cf5986f014f89148)]
    fn rust_cf5986f014f89148(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_cf5986f014f89148"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_cf5986f014f89148(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CF5986F014F89148,
        GROUP_NAME,
        "count_rust_0_2_g_g_cf5986f014f89148"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_cf5986f014f89148)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_cf5986f014f89148)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_cf5986f014f89148)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_cf5986f014f89148)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_cf5986f014f89148)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_cf5986f014f89148)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_cf5986f014f89148)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_cf5986f014f89148)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_cf5986f014f89148)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_cf5986f014f89148)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_cf5986f014f89148)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_cf5986f014f89148)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_cf5986f014f89148)]
    fn reference_cf5986f014f89148(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_cf5986f014f89148"
        );
        std::hint::black_box(result)
    }
    fn setup_native_6a02876ddefa595f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_6A02876DDEFA595F,
        GROUP_NAME,
        "count_pcre_0_2_g_g_6a02876ddefa595f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_6a02876ddefa595f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_6a02876ddefa595f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_6a02876ddefa595f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_6a02876ddefa595f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_6a02876ddefa595f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_6a02876ddefa595f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_6a02876ddefa595f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_6a02876ddefa595f)]
    #[bench::space_run(args = (8usize), setup = setup_native_6a02876ddefa595f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_6a02876ddefa595f)]
    #[bench::alternating(args = (10usize), setup = setup_native_6a02876ddefa595f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_6a02876ddefa595f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_6a02876ddefa595f)]
    fn native_6a02876ddefa595f(input: support::Input) -> usize {
        let result = native_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_6a02876ddefa595f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6a02876ddefa595f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6A02876DDEFA595F,
        GROUP_NAME,
        "count_rust_0_2_g_g_6a02876ddefa595f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6a02876ddefa595f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6a02876ddefa595f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6a02876ddefa595f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6a02876ddefa595f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6a02876ddefa595f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6a02876ddefa595f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6a02876ddefa595f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6a02876ddefa595f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6a02876ddefa595f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6a02876ddefa595f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6a02876ddefa595f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6a02876ddefa595f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6a02876ddefa595f)]
    fn rust_6a02876ddefa595f(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6a02876ddefa595f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6a02876ddefa595f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6A02876DDEFA595F,
        GROUP_NAME,
        "count_rust_0_2_g_g_6a02876ddefa595f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6a02876ddefa595f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6a02876ddefa595f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6a02876ddefa595f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6a02876ddefa595f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6a02876ddefa595f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6a02876ddefa595f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6a02876ddefa595f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6a02876ddefa595f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6a02876ddefa595f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6a02876ddefa595f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6a02876ddefa595f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6a02876ddefa595f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6a02876ddefa595f)]
    fn reference_6a02876ddefa595f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6a02876ddefa595f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_124efe9f5fef30b9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_124EFE9F5FEF30B9,
        GROUP_NAME,
        "count_pcre_0_2_cube_ku_124efe9f5fef30b9"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_124efe9f5fef30b9)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_124efe9f5fef30b9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_124efe9f5fef30b9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_124efe9f5fef30b9)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_124efe9f5fef30b9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_124efe9f5fef30b9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_124efe9f5fef30b9)]
    #[bench::zero_run(args = (7usize), setup = setup_native_124efe9f5fef30b9)]
    #[bench::space_run(args = (8usize), setup = setup_native_124efe9f5fef30b9)]
    #[bench::newline_run(args = (9usize), setup = setup_native_124efe9f5fef30b9)]
    #[bench::alternating(args = (10usize), setup = setup_native_124efe9f5fef30b9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_124efe9f5fef30b9)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_124efe9f5fef30b9)]
    fn native_124efe9f5fef30b9(input: support::Input) -> usize {
        let result = native_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_124efe9f5fef30b9"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_124efe9f5fef30b9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_124EFE9F5FEF30B9,
        GROUP_NAME,
        "count_rust_0_2_cube_ku_124efe9f5fef30b9"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_124efe9f5fef30b9)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_124efe9f5fef30b9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_124efe9f5fef30b9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_124efe9f5fef30b9)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_124efe9f5fef30b9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_124efe9f5fef30b9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_124efe9f5fef30b9)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_124efe9f5fef30b9)]
    #[bench::space_run(args = (8usize), setup = setup_rust_124efe9f5fef30b9)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_124efe9f5fef30b9)]
    #[bench::alternating(args = (10usize), setup = setup_rust_124efe9f5fef30b9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_124efe9f5fef30b9)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_124efe9f5fef30b9)]
    fn rust_124efe9f5fef30b9(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_124efe9f5fef30b9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_124efe9f5fef30b9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_124EFE9F5FEF30B9,
        GROUP_NAME,
        "count_rust_0_2_cube_ku_124efe9f5fef30b9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_124efe9f5fef30b9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_124efe9f5fef30b9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_124efe9f5fef30b9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_124efe9f5fef30b9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_124efe9f5fef30b9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_124efe9f5fef30b9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_124efe9f5fef30b9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_124efe9f5fef30b9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_124efe9f5fef30b9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_124efe9f5fef30b9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_124efe9f5fef30b9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_124efe9f5fef30b9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_124efe9f5fef30b9)]
    fn reference_124efe9f5fef30b9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_124efe9f5fef30b9"
        );
        std::hint::black_box(result)
    }
    fn setup_native_bb5f9bc8ae843b3e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_BB5F9BC8AE843B3E,
        GROUP_NAME,
        "count_pcre_0_2_cj_thl_bb5f9bc8ae843b3e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_bb5f9bc8ae843b3e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_bb5f9bc8ae843b3e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_bb5f9bc8ae843b3e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_bb5f9bc8ae843b3e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_bb5f9bc8ae843b3e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_bb5f9bc8ae843b3e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_bb5f9bc8ae843b3e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_bb5f9bc8ae843b3e)]
    #[bench::space_run(args = (8usize), setup = setup_native_bb5f9bc8ae843b3e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_bb5f9bc8ae843b3e)]
    #[bench::alternating(args = (10usize), setup = setup_native_bb5f9bc8ae843b3e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_bb5f9bc8ae843b3e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_bb5f9bc8ae843b3e)]
    fn native_bb5f9bc8ae843b3e(input: support::Input) -> usize {
        let result = native_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_bb5f9bc8ae843b3e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_bb5f9bc8ae843b3e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_BB5F9BC8AE843B3E,
        GROUP_NAME,
        "count_rust_0_2_cj_thl_bb5f9bc8ae843b3e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_bb5f9bc8ae843b3e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_bb5f9bc8ae843b3e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_bb5f9bc8ae843b3e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_bb5f9bc8ae843b3e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_bb5f9bc8ae843b3e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_bb5f9bc8ae843b3e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_bb5f9bc8ae843b3e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_bb5f9bc8ae843b3e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_bb5f9bc8ae843b3e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_bb5f9bc8ae843b3e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_bb5f9bc8ae843b3e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_bb5f9bc8ae843b3e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_bb5f9bc8ae843b3e)]
    fn rust_bb5f9bc8ae843b3e(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_bb5f9bc8ae843b3e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_bb5f9bc8ae843b3e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BB5F9BC8AE843B3E,
        GROUP_NAME,
        "count_rust_0_2_cj_thl_bb5f9bc8ae843b3e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_bb5f9bc8ae843b3e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_bb5f9bc8ae843b3e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_bb5f9bc8ae843b3e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_bb5f9bc8ae843b3e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_bb5f9bc8ae843b3e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_bb5f9bc8ae843b3e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_bb5f9bc8ae843b3e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_bb5f9bc8ae843b3e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_bb5f9bc8ae843b3e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_bb5f9bc8ae843b3e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_bb5f9bc8ae843b3e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_bb5f9bc8ae843b3e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_bb5f9bc8ae843b3e)]
    fn reference_bb5f9bc8ae843b3e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_bb5f9bc8ae843b3e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_0c5e4252ede377cb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_0C5E4252EDE377CB,
        GROUP_NAME,
        "count_pcre_0_2_touchlet_x10_0c5e4252ede377cb"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_0c5e4252ede377cb)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_0c5e4252ede377cb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_0c5e4252ede377cb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_0c5e4252ede377cb)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_0c5e4252ede377cb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_0c5e4252ede377cb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_0c5e4252ede377cb)]
    #[bench::zero_run(args = (7usize), setup = setup_native_0c5e4252ede377cb)]
    #[bench::space_run(args = (8usize), setup = setup_native_0c5e4252ede377cb)]
    #[bench::newline_run(args = (9usize), setup = setup_native_0c5e4252ede377cb)]
    #[bench::alternating(args = (10usize), setup = setup_native_0c5e4252ede377cb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_0c5e4252ede377cb)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_0c5e4252ede377cb)]
    fn native_0c5e4252ede377cb(input: support::Input) -> usize {
        let result = native_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_0c5e4252ede377cb"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0c5e4252ede377cb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0C5E4252EDE377CB,
        GROUP_NAME,
        "count_rust_0_2_touchlet_x10_0c5e4252ede377cb"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0c5e4252ede377cb)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0c5e4252ede377cb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0c5e4252ede377cb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0c5e4252ede377cb)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0c5e4252ede377cb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0c5e4252ede377cb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0c5e4252ede377cb)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0c5e4252ede377cb)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0c5e4252ede377cb)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0c5e4252ede377cb)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0c5e4252ede377cb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0c5e4252ede377cb)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0c5e4252ede377cb)]
    fn rust_0c5e4252ede377cb(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0c5e4252ede377cb"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0c5e4252ede377cb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0C5E4252EDE377CB,
        GROUP_NAME,
        "count_rust_0_2_touchlet_x10_0c5e4252ede377cb"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0c5e4252ede377cb)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0c5e4252ede377cb)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0c5e4252ede377cb)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0c5e4252ede377cb)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0c5e4252ede377cb)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0c5e4252ede377cb)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0c5e4252ede377cb)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0c5e4252ede377cb)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0c5e4252ede377cb)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0c5e4252ede377cb)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0c5e4252ede377cb)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0c5e4252ede377cb)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0c5e4252ede377cb)]
    fn reference_0c5e4252ede377cb(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0c5e4252ede377cb"
        );
        std::hint::black_box(result)
    }
    fn setup_native_3911987c29feb283(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_3911987C29FEB283,
        GROUP_NAME,
        "count_pcre_0_2_bmobile_blu_3911987c29feb283"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_3911987c29feb283)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_3911987c29feb283)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_3911987c29feb283)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_3911987c29feb283)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_3911987c29feb283)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_3911987c29feb283)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_3911987c29feb283)]
    #[bench::zero_run(args = (7usize), setup = setup_native_3911987c29feb283)]
    #[bench::space_run(args = (8usize), setup = setup_native_3911987c29feb283)]
    #[bench::newline_run(args = (9usize), setup = setup_native_3911987c29feb283)]
    #[bench::alternating(args = (10usize), setup = setup_native_3911987c29feb283)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_3911987c29feb283)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_3911987c29feb283)]
    fn native_3911987c29feb283(input: support::Input) -> usize {
        let result = native_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_3911987c29feb283"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3911987c29feb283(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3911987C29FEB283,
        GROUP_NAME,
        "count_rust_0_2_bmobile_blu_3911987c29feb283"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3911987c29feb283)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3911987c29feb283)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3911987c29feb283)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3911987c29feb283)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3911987c29feb283)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3911987c29feb283)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3911987c29feb283)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3911987c29feb283)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3911987c29feb283)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3911987c29feb283)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3911987c29feb283)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3911987c29feb283)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3911987c29feb283)]
    fn rust_3911987c29feb283(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3911987c29feb283"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3911987c29feb283(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3911987C29FEB283,
        GROUP_NAME,
        "count_rust_0_2_bmobile_blu_3911987c29feb283"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3911987c29feb283)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3911987c29feb283)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3911987c29feb283)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3911987c29feb283)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3911987c29feb283)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3911987c29feb283)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3911987c29feb283)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3911987c29feb283)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3911987c29feb283)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3911987c29feb283)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3911987c29feb283)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3911987c29feb283)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3911987c29feb283)]
    fn reference_3911987c29feb283(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3911987c29feb283"
        );
        std::hint::black_box(result)
    }
    fn setup_native_2091b865eccc343a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_2091B865ECCC343A,
        GROUP_NAME,
        "count_pcre_win_dows_95_98_2091b865eccc343a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_2091b865eccc343a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_2091b865eccc343a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_2091b865eccc343a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_2091b865eccc343a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_2091b865eccc343a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_2091b865eccc343a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_2091b865eccc343a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_2091b865eccc343a)]
    #[bench::space_run(args = (8usize), setup = setup_native_2091b865eccc343a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_2091b865eccc343a)]
    #[bench::alternating(args = (10usize), setup = setup_native_2091b865eccc343a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_2091b865eccc343a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_2091b865eccc343a)]
    fn native_2091b865eccc343a(input: support::Input) -> usize {
        let result = native_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_2091b865eccc343a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2091b865eccc343a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2091B865ECCC343A,
        GROUP_NAME,
        "count_rust_win_dows_95_98_2091b865eccc343a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2091b865eccc343a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2091b865eccc343a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2091b865eccc343a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2091b865eccc343a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2091b865eccc343a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2091b865eccc343a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2091b865eccc343a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2091b865eccc343a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2091b865eccc343a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2091b865eccc343a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2091b865eccc343a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2091b865eccc343a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2091b865eccc343a)]
    fn rust_2091b865eccc343a(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2091b865eccc343a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2091b865eccc343a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2091B865ECCC343A,
        GROUP_NAME,
        "count_rust_win_dows_95_98_2091b865eccc343a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2091b865eccc343a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2091b865eccc343a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2091b865eccc343a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2091b865eccc343a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2091b865eccc343a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2091b865eccc343a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2091b865eccc343a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2091b865eccc343a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2091b865eccc343a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2091b865eccc343a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2091b865eccc343a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2091b865eccc343a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2091b865eccc343a)]
    fn reference_2091b865eccc343a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2091b865eccc343a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_1138327be0e71fb5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_1138327BE0E71FB5,
        GROUP_NAME,
        "count_pcre_0_2_cat_nova_1138327be0e71fb5"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_1138327be0e71fb5)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_1138327be0e71fb5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_1138327be0e71fb5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_1138327be0e71fb5)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_1138327be0e71fb5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_1138327be0e71fb5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_1138327be0e71fb5)]
    #[bench::zero_run(args = (7usize), setup = setup_native_1138327be0e71fb5)]
    #[bench::space_run(args = (8usize), setup = setup_native_1138327be0e71fb5)]
    #[bench::newline_run(args = (9usize), setup = setup_native_1138327be0e71fb5)]
    #[bench::alternating(args = (10usize), setup = setup_native_1138327be0e71fb5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_1138327be0e71fb5)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_1138327be0e71fb5)]
    fn native_1138327be0e71fb5(input: support::Input) -> usize {
        let result = native_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_1138327be0e71fb5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1138327be0e71fb5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1138327BE0E71FB5,
        GROUP_NAME,
        "count_rust_0_2_cat_nova_1138327be0e71fb5"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1138327be0e71fb5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1138327be0e71fb5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1138327be0e71fb5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1138327be0e71fb5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1138327be0e71fb5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1138327be0e71fb5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1138327be0e71fb5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1138327be0e71fb5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1138327be0e71fb5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1138327be0e71fb5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1138327be0e71fb5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1138327be0e71fb5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1138327be0e71fb5)]
    fn rust_1138327be0e71fb5(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1138327be0e71fb5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1138327be0e71fb5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1138327BE0E71FB5,
        GROUP_NAME,
        "count_rust_0_2_cat_nova_1138327be0e71fb5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1138327be0e71fb5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1138327be0e71fb5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1138327be0e71fb5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1138327be0e71fb5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1138327be0e71fb5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1138327be0e71fb5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1138327be0e71fb5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1138327be0e71fb5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1138327be0e71fb5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1138327be0e71fb5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1138327be0e71fb5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1138327be0e71fb5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1138327be0e71fb5)]
    fn reference_1138327be0e71fb5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1138327be0e71fb5"
        );
        std::hint::black_box(result)
    }
    fn setup_native_611a12d4a0fd5972(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_611A12D4A0FD5972,
        GROUP_NAME,
        "count_pcre_0_2_hyundai_t_611a12d4a0fd5972"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_611a12d4a0fd5972)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_611a12d4a0fd5972)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_611a12d4a0fd5972)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_611a12d4a0fd5972)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_611a12d4a0fd5972)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_611a12d4a0fd5972)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_611a12d4a0fd5972)]
    #[bench::zero_run(args = (7usize), setup = setup_native_611a12d4a0fd5972)]
    #[bench::space_run(args = (8usize), setup = setup_native_611a12d4a0fd5972)]
    #[bench::newline_run(args = (9usize), setup = setup_native_611a12d4a0fd5972)]
    #[bench::alternating(args = (10usize), setup = setup_native_611a12d4a0fd5972)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_611a12d4a0fd5972)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_611a12d4a0fd5972)]
    fn native_611a12d4a0fd5972(input: support::Input) -> usize {
        let result = native_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_611a12d4a0fd5972"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_611a12d4a0fd5972(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_611A12D4A0FD5972,
        GROUP_NAME,
        "count_rust_0_2_hyundai_t_611a12d4a0fd5972"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_611a12d4a0fd5972)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_611a12d4a0fd5972)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_611a12d4a0fd5972)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_611a12d4a0fd5972)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_611a12d4a0fd5972)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_611a12d4a0fd5972)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_611a12d4a0fd5972)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_611a12d4a0fd5972)]
    #[bench::space_run(args = (8usize), setup = setup_rust_611a12d4a0fd5972)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_611a12d4a0fd5972)]
    #[bench::alternating(args = (10usize), setup = setup_rust_611a12d4a0fd5972)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_611a12d4a0fd5972)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_611a12d4a0fd5972)]
    fn rust_611a12d4a0fd5972(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_611a12d4a0fd5972"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_611a12d4a0fd5972(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_611A12D4A0FD5972,
        GROUP_NAME,
        "count_rust_0_2_hyundai_t_611a12d4a0fd5972"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_611a12d4a0fd5972)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_611a12d4a0fd5972)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_611a12d4a0fd5972)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_611a12d4a0fd5972)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_611a12d4a0fd5972)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_611a12d4a0fd5972)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_611a12d4a0fd5972)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_611a12d4a0fd5972)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_611a12d4a0fd5972)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_611a12d4a0fd5972)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_611a12d4a0fd5972)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_611a12d4a0fd5972)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_611a12d4a0fd5972)]
    fn reference_611a12d4a0fd5972(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_611a12d4a0fd5972"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_75e9ffa3f770b8f6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_75E9FFA3F770B8F6,
        GROUP_NAME,
        "count_rust_https_patch_diff_githubuserc_75e9ffa3f770b8f6"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_75e9ffa3f770b8f6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_75e9ffa3f770b8f6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_75e9ffa3f770b8f6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_75e9ffa3f770b8f6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_75e9ffa3f770b8f6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_75e9ffa3f770b8f6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_75e9ffa3f770b8f6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_75e9ffa3f770b8f6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_75e9ffa3f770b8f6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_75e9ffa3f770b8f6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_75e9ffa3f770b8f6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_75e9ffa3f770b8f6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_75e9ffa3f770b8f6)]
    fn rust_75e9ffa3f770b8f6(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_75e9ffa3f770b8f6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_75e9ffa3f770b8f6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_75E9FFA3F770B8F6,
        GROUP_NAME,
        "count_rust_https_patch_diff_githubuserc_75e9ffa3f770b8f6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_75e9ffa3f770b8f6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_75e9ffa3f770b8f6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_75e9ffa3f770b8f6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_75e9ffa3f770b8f6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_75e9ffa3f770b8f6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_75e9ffa3f770b8f6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_75e9ffa3f770b8f6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_75e9ffa3f770b8f6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_75e9ffa3f770b8f6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_75e9ffa3f770b8f6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_75e9ffa3f770b8f6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_75e9ffa3f770b8f6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_75e9ffa3f770b8f6)]
    fn reference_75e9ffa3f770b8f6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_75e9ffa3f770b8f6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_061ceb95fe5aea3d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_061CEB95FE5AEA3D,
        GROUP_NAME,
        "count_rust_https_codeload_github_com_061ceb95fe5aea3d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_061ceb95fe5aea3d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_061ceb95fe5aea3d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_061ceb95fe5aea3d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_061ceb95fe5aea3d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_061ceb95fe5aea3d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_061ceb95fe5aea3d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_061ceb95fe5aea3d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_061ceb95fe5aea3d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_061ceb95fe5aea3d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_061ceb95fe5aea3d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_061ceb95fe5aea3d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_061ceb95fe5aea3d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_061ceb95fe5aea3d)]
    fn rust_061ceb95fe5aea3d(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_061ceb95fe5aea3d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_061ceb95fe5aea3d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_061CEB95FE5AEA3D,
        GROUP_NAME,
        "count_rust_https_codeload_github_com_061ceb95fe5aea3d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_061ceb95fe5aea3d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_061ceb95fe5aea3d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_061ceb95fe5aea3d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_061ceb95fe5aea3d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_061ceb95fe5aea3d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_061ceb95fe5aea3d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_061ceb95fe5aea3d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_061ceb95fe5aea3d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_061ceb95fe5aea3d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_061ceb95fe5aea3d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_061ceb95fe5aea3d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_061ceb95fe5aea3d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_061ceb95fe5aea3d)]
    fn reference_061ceb95fe5aea3d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_061ceb95fe5aea3d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_241eb43ece45c646(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_241EB43ECE45C646,
        GROUP_NAME,
        "count_pcre_0_2_3q_1_241eb43ece45c646"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_241eb43ece45c646)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_241eb43ece45c646)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_241eb43ece45c646)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_241eb43ece45c646)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_241eb43ece45c646)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_241eb43ece45c646)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_241eb43ece45c646)]
    #[bench::zero_run(args = (7usize), setup = setup_native_241eb43ece45c646)]
    #[bench::space_run(args = (8usize), setup = setup_native_241eb43ece45c646)]
    #[bench::newline_run(args = (9usize), setup = setup_native_241eb43ece45c646)]
    #[bench::alternating(args = (10usize), setup = setup_native_241eb43ece45c646)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_241eb43ece45c646)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_241eb43ece45c646)]
    fn native_241eb43ece45c646(input: support::Input) -> usize {
        let result = native_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_241eb43ece45c646"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_241eb43ece45c646(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_241EB43ECE45C646,
        GROUP_NAME,
        "count_rust_0_2_3q_1_241eb43ece45c646"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_241eb43ece45c646)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_241eb43ece45c646)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_241eb43ece45c646)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_241eb43ece45c646)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_241eb43ece45c646)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_241eb43ece45c646)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_241eb43ece45c646)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_241eb43ece45c646)]
    #[bench::space_run(args = (8usize), setup = setup_rust_241eb43ece45c646)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_241eb43ece45c646)]
    #[bench::alternating(args = (10usize), setup = setup_rust_241eb43ece45c646)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_241eb43ece45c646)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_241eb43ece45c646)]
    fn rust_241eb43ece45c646(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_241eb43ece45c646"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_241eb43ece45c646(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_241EB43ECE45C646,
        GROUP_NAME,
        "count_rust_0_2_3q_1_241eb43ece45c646"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_241eb43ece45c646)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_241eb43ece45c646)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_241eb43ece45c646)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_241eb43ece45c646)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_241eb43ece45c646)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_241eb43ece45c646)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_241eb43ece45c646)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_241eb43ece45c646)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_241eb43ece45c646)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_241eb43ece45c646)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_241eb43ece45c646)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_241eb43ece45c646)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_241eb43ece45c646)]
    fn reference_241eb43ece45c646(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_241eb43ece45c646"
        );
        std::hint::black_box(result)
    }
    fn setup_native_25d90a79ac2a1154(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_25D90A79AC2A1154,
        GROUP_NAME,
        "count_pcre_0_2_acer_iconia_25d90a79ac2a1154"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_25d90a79ac2a1154)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_25d90a79ac2a1154)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_25d90a79ac2a1154)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_25d90a79ac2a1154)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_25d90a79ac2a1154)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_25d90a79ac2a1154)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_25d90a79ac2a1154)]
    #[bench::zero_run(args = (7usize), setup = setup_native_25d90a79ac2a1154)]
    #[bench::space_run(args = (8usize), setup = setup_native_25d90a79ac2a1154)]
    #[bench::newline_run(args = (9usize), setup = setup_native_25d90a79ac2a1154)]
    #[bench::alternating(args = (10usize), setup = setup_native_25d90a79ac2a1154)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_25d90a79ac2a1154)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_25d90a79ac2a1154)]
    fn native_25d90a79ac2a1154(input: support::Input) -> usize {
        let result = native_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_25d90a79ac2a1154"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_25d90a79ac2a1154(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_25D90A79AC2A1154,
        GROUP_NAME,
        "count_rust_0_2_acer_iconia_25d90a79ac2a1154"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_25d90a79ac2a1154)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_25d90a79ac2a1154)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_25d90a79ac2a1154)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_25d90a79ac2a1154)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_25d90a79ac2a1154)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_25d90a79ac2a1154)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_25d90a79ac2a1154)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_25d90a79ac2a1154)]
    #[bench::space_run(args = (8usize), setup = setup_rust_25d90a79ac2a1154)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_25d90a79ac2a1154)]
    #[bench::alternating(args = (10usize), setup = setup_rust_25d90a79ac2a1154)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_25d90a79ac2a1154)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_25d90a79ac2a1154)]
    fn rust_25d90a79ac2a1154(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_25d90a79ac2a1154"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_25d90a79ac2a1154(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_25D90A79AC2A1154,
        GROUP_NAME,
        "count_rust_0_2_acer_iconia_25d90a79ac2a1154"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_25d90a79ac2a1154)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_25d90a79ac2a1154)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_25d90a79ac2a1154)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_25d90a79ac2a1154)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_25d90a79ac2a1154)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_25d90a79ac2a1154)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_25d90a79ac2a1154)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_25d90a79ac2a1154)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_25d90a79ac2a1154)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_25d90a79ac2a1154)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_25d90a79ac2a1154)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_25d90a79ac2a1154)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_25d90a79ac2a1154)]
    fn reference_25d90a79ac2a1154(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_25d90a79ac2a1154"
        );
        std::hint::black_box(result)
    }
    fn setup_native_7385f7924bfecce3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_7385F7924BFECCE3,
        GROUP_NAME,
        "count_pcre_0_2_hyundai_1_7385f7924bfecce3"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_7385f7924bfecce3)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_7385f7924bfecce3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_7385f7924bfecce3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_7385f7924bfecce3)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_7385f7924bfecce3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_7385f7924bfecce3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_7385f7924bfecce3)]
    #[bench::zero_run(args = (7usize), setup = setup_native_7385f7924bfecce3)]
    #[bench::space_run(args = (8usize), setup = setup_native_7385f7924bfecce3)]
    #[bench::newline_run(args = (9usize), setup = setup_native_7385f7924bfecce3)]
    #[bench::alternating(args = (10usize), setup = setup_native_7385f7924bfecce3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_7385f7924bfecce3)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_7385f7924bfecce3)]
    fn native_7385f7924bfecce3(input: support::Input) -> usize {
        let result = native_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_7385f7924bfecce3"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7385f7924bfecce3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7385F7924BFECCE3,
        GROUP_NAME,
        "count_rust_0_2_hyundai_1_7385f7924bfecce3"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7385f7924bfecce3)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7385f7924bfecce3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7385f7924bfecce3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7385f7924bfecce3)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7385f7924bfecce3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7385f7924bfecce3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7385f7924bfecce3)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7385f7924bfecce3)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7385f7924bfecce3)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7385f7924bfecce3)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7385f7924bfecce3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7385f7924bfecce3)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7385f7924bfecce3)]
    fn rust_7385f7924bfecce3(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7385f7924bfecce3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7385f7924bfecce3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7385F7924BFECCE3,
        GROUP_NAME,
        "count_rust_0_2_hyundai_1_7385f7924bfecce3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7385f7924bfecce3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7385f7924bfecce3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7385f7924bfecce3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7385f7924bfecce3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7385f7924bfecce3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7385f7924bfecce3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7385f7924bfecce3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7385f7924bfecce3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7385f7924bfecce3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7385f7924bfecce3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7385f7924bfecce3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7385f7924bfecce3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7385f7924bfecce3)]
    fn reference_7385f7924bfecce3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7385f7924bfecce3"
        );
        std::hint::black_box(result)
    }
    fn setup_native_931e8bac85da51db(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_931E8BAC85DA51DB,
        GROUP_NAME,
        "count_pcre_0_2_medion_1_931e8bac85da51db"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_931e8bac85da51db)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_931e8bac85da51db)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_931e8bac85da51db)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_931e8bac85da51db)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_931e8bac85da51db)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_931e8bac85da51db)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_931e8bac85da51db)]
    #[bench::zero_run(args = (7usize), setup = setup_native_931e8bac85da51db)]
    #[bench::space_run(args = (8usize), setup = setup_native_931e8bac85da51db)]
    #[bench::newline_run(args = (9usize), setup = setup_native_931e8bac85da51db)]
    #[bench::alternating(args = (10usize), setup = setup_native_931e8bac85da51db)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_931e8bac85da51db)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_931e8bac85da51db)]
    fn native_931e8bac85da51db(input: support::Input) -> usize {
        let result = native_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_931e8bac85da51db"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_931e8bac85da51db(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_931E8BAC85DA51DB,
        GROUP_NAME,
        "count_rust_0_2_medion_1_931e8bac85da51db"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_931e8bac85da51db)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_931e8bac85da51db)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_931e8bac85da51db)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_931e8bac85da51db)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_931e8bac85da51db)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_931e8bac85da51db)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_931e8bac85da51db)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_931e8bac85da51db)]
    #[bench::space_run(args = (8usize), setup = setup_rust_931e8bac85da51db)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_931e8bac85da51db)]
    #[bench::alternating(args = (10usize), setup = setup_rust_931e8bac85da51db)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_931e8bac85da51db)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_931e8bac85da51db)]
    fn rust_931e8bac85da51db(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_931e8bac85da51db"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_931e8bac85da51db(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_931E8BAC85DA51DB,
        GROUP_NAME,
        "count_rust_0_2_medion_1_931e8bac85da51db"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_931e8bac85da51db)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_931e8bac85da51db)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_931e8bac85da51db)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_931e8bac85da51db)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_931e8bac85da51db)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_931e8bac85da51db)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_931e8bac85da51db)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_931e8bac85da51db)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_931e8bac85da51db)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_931e8bac85da51db)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_931e8bac85da51db)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_931e8bac85da51db)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_931e8bac85da51db)]
    fn reference_931e8bac85da51db(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_931e8bac85da51db"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ba0abe1ca69041bc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_BA0ABE1CA69041BC,
        GROUP_NAME,
        "count_pcre_0_2_goclever_1_ba0abe1ca69041bc"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ba0abe1ca69041bc)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ba0abe1ca69041bc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ba0abe1ca69041bc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ba0abe1ca69041bc)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ba0abe1ca69041bc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ba0abe1ca69041bc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ba0abe1ca69041bc)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ba0abe1ca69041bc)]
    #[bench::space_run(args = (8usize), setup = setup_native_ba0abe1ca69041bc)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ba0abe1ca69041bc)]
    #[bench::alternating(args = (10usize), setup = setup_native_ba0abe1ca69041bc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ba0abe1ca69041bc)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ba0abe1ca69041bc)]
    fn native_ba0abe1ca69041bc(input: support::Input) -> usize {
        let result = native_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ba0abe1ca69041bc"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ba0abe1ca69041bc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_BA0ABE1CA69041BC,
        GROUP_NAME,
        "count_rust_0_2_goclever_1_ba0abe1ca69041bc"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ba0abe1ca69041bc)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ba0abe1ca69041bc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ba0abe1ca69041bc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ba0abe1ca69041bc)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ba0abe1ca69041bc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ba0abe1ca69041bc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ba0abe1ca69041bc)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ba0abe1ca69041bc)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ba0abe1ca69041bc)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ba0abe1ca69041bc)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ba0abe1ca69041bc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ba0abe1ca69041bc)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ba0abe1ca69041bc)]
    fn rust_ba0abe1ca69041bc(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ba0abe1ca69041bc"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ba0abe1ca69041bc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BA0ABE1CA69041BC,
        GROUP_NAME,
        "count_rust_0_2_goclever_1_ba0abe1ca69041bc"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ba0abe1ca69041bc)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ba0abe1ca69041bc)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ba0abe1ca69041bc)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ba0abe1ca69041bc)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ba0abe1ca69041bc)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ba0abe1ca69041bc)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ba0abe1ca69041bc)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ba0abe1ca69041bc)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ba0abe1ca69041bc)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ba0abe1ca69041bc)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ba0abe1ca69041bc)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ba0abe1ca69041bc)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ba0abe1ca69041bc)]
    fn reference_ba0abe1ca69041bc(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ba0abe1ca69041bc"
        );
        std::hint::black_box(result)
    }
    fn setup_native_bad20a882f2334e9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_BAD20A882F2334E9,
        GROUP_NAME,
        "count_pcre_0_2_captiva_1_bad20a882f2334e9"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_bad20a882f2334e9)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_bad20a882f2334e9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_bad20a882f2334e9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_bad20a882f2334e9)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_bad20a882f2334e9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_bad20a882f2334e9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_bad20a882f2334e9)]
    #[bench::zero_run(args = (7usize), setup = setup_native_bad20a882f2334e9)]
    #[bench::space_run(args = (8usize), setup = setup_native_bad20a882f2334e9)]
    #[bench::newline_run(args = (9usize), setup = setup_native_bad20a882f2334e9)]
    #[bench::alternating(args = (10usize), setup = setup_native_bad20a882f2334e9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_bad20a882f2334e9)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_bad20a882f2334e9)]
    fn native_bad20a882f2334e9(input: support::Input) -> usize {
        let result = native_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_bad20a882f2334e9"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_bad20a882f2334e9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_BAD20A882F2334E9,
        GROUP_NAME,
        "count_rust_0_2_captiva_1_bad20a882f2334e9"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_bad20a882f2334e9)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_bad20a882f2334e9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_bad20a882f2334e9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_bad20a882f2334e9)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_bad20a882f2334e9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_bad20a882f2334e9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_bad20a882f2334e9)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_bad20a882f2334e9)]
    #[bench::space_run(args = (8usize), setup = setup_rust_bad20a882f2334e9)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_bad20a882f2334e9)]
    #[bench::alternating(args = (10usize), setup = setup_rust_bad20a882f2334e9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_bad20a882f2334e9)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_bad20a882f2334e9)]
    fn rust_bad20a882f2334e9(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_bad20a882f2334e9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_bad20a882f2334e9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BAD20A882F2334E9,
        GROUP_NAME,
        "count_rust_0_2_captiva_1_bad20a882f2334e9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_bad20a882f2334e9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_bad20a882f2334e9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_bad20a882f2334e9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_bad20a882f2334e9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_bad20a882f2334e9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_bad20a882f2334e9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_bad20a882f2334e9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_bad20a882f2334e9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_bad20a882f2334e9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_bad20a882f2334e9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_bad20a882f2334e9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_bad20a882f2334e9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_bad20a882f2334e9)]
    fn reference_bad20a882f2334e9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_bad20a882f2334e9"
        );
        std::hint::black_box(result)
    }
    fn setup_native_bd81855bca317ce7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_BD81855BCA317CE7,
        GROUP_NAME,
        "count_pcre_0_2_aoson_1_bd81855bca317ce7"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_bd81855bca317ce7)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_bd81855bca317ce7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_bd81855bca317ce7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_bd81855bca317ce7)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_bd81855bca317ce7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_bd81855bca317ce7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_bd81855bca317ce7)]
    #[bench::zero_run(args = (7usize), setup = setup_native_bd81855bca317ce7)]
    #[bench::space_run(args = (8usize), setup = setup_native_bd81855bca317ce7)]
    #[bench::newline_run(args = (9usize), setup = setup_native_bd81855bca317ce7)]
    #[bench::alternating(args = (10usize), setup = setup_native_bd81855bca317ce7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_bd81855bca317ce7)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_bd81855bca317ce7)]
    fn native_bd81855bca317ce7(input: support::Input) -> usize {
        let result = native_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_bd81855bca317ce7"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_bd81855bca317ce7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_BD81855BCA317CE7,
        GROUP_NAME,
        "count_rust_0_2_aoson_1_bd81855bca317ce7"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_bd81855bca317ce7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_bd81855bca317ce7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_bd81855bca317ce7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_bd81855bca317ce7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_bd81855bca317ce7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_bd81855bca317ce7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_bd81855bca317ce7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_bd81855bca317ce7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_bd81855bca317ce7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_bd81855bca317ce7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_bd81855bca317ce7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_bd81855bca317ce7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_bd81855bca317ce7)]
    fn rust_bd81855bca317ce7(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_bd81855bca317ce7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_bd81855bca317ce7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BD81855BCA317CE7,
        GROUP_NAME,
        "count_rust_0_2_aoson_1_bd81855bca317ce7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_bd81855bca317ce7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_bd81855bca317ce7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_bd81855bca317ce7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_bd81855bca317ce7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_bd81855bca317ce7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_bd81855bca317ce7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_bd81855bca317ce7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_bd81855bca317ce7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_bd81855bca317ce7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_bd81855bca317ce7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_bd81855bca317ce7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_bd81855bca317ce7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_bd81855bca317ce7)]
    fn reference_bd81855bca317ce7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_bd81855bca317ce7"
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
                criterion::BenchmarkId::new(NATIVE_B9DC92EA1132BF36.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b9dc92ea1132bf36(regime);
                    bencher.iter(|| native_b9dc92ea1132bf36(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B9DC92EA1132BF36.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b9dc92ea1132bf36(regime);
                    bencher.iter(|| rust_b9dc92ea1132bf36(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B9DC92EA1132BF36.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b9dc92ea1132bf36(regime);
                    bencher.iter(|| reference_b9dc92ea1132bf36(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A5853A8C9B21BA6F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a5853a8c9b21ba6f(regime);
                    bencher.iter(|| native_a5853a8c9b21ba6f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A5853A8C9B21BA6F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a5853a8c9b21ba6f(regime);
                    bencher.iter(|| rust_a5853a8c9b21ba6f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A5853A8C9B21BA6F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a5853a8c9b21ba6f(regime);
                    bencher.iter(|| reference_a5853a8c9b21ba6f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_7944A6A9F584F899.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_7944a6a9f584f899(regime);
                    bencher.iter(|| native_7944a6a9f584f899(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7944A6A9F584F899.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7944a6a9f584f899(regime);
                    bencher.iter(|| rust_7944a6a9f584f899(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7944A6A9F584F899.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7944a6a9f584f899(regime);
                    bencher.iter(|| reference_7944a6a9f584f899(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_7E337B5C3123EE03.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_7e337b5c3123ee03(regime);
                    bencher.iter(|| native_7e337b5c3123ee03(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7E337B5C3123EE03.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7e337b5c3123ee03(regime);
                    bencher.iter(|| rust_7e337b5c3123ee03(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7E337B5C3123EE03.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7e337b5c3123ee03(regime);
                    bencher.iter(|| reference_7e337b5c3123ee03(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B22B02887CEC89C3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b22b02887cec89c3(regime);
                    bencher.iter(|| native_b22b02887cec89c3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B22B02887CEC89C3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b22b02887cec89c3(regime);
                    bencher.iter(|| rust_b22b02887cec89c3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B22B02887CEC89C3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b22b02887cec89c3(regime);
                    bencher.iter(|| reference_b22b02887cec89c3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_1F4DB62E62465628.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_1f4db62e62465628(regime);
                    bencher.iter(|| native_1f4db62e62465628(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1F4DB62E62465628.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1f4db62e62465628(regime);
                    bencher.iter(|| rust_1f4db62e62465628(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1F4DB62E62465628.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1f4db62e62465628(regime);
                    bencher.iter(|| reference_1f4db62e62465628(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_8D4A75BB9BE625B4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_8d4a75bb9be625b4(regime);
                    bencher.iter(|| native_8d4a75bb9be625b4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8D4A75BB9BE625B4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8d4a75bb9be625b4(regime);
                    bencher.iter(|| rust_8d4a75bb9be625b4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8D4A75BB9BE625B4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8d4a75bb9be625b4(regime);
                    bencher.iter(|| reference_8d4a75bb9be625b4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_6836B8112E229486.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_6836b8112e229486(regime);
                    bencher.iter(|| native_6836b8112e229486(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6836B8112E229486.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6836b8112e229486(regime);
                    bencher.iter(|| rust_6836b8112e229486(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6836B8112E229486.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6836b8112e229486(regime);
                    bencher.iter(|| reference_6836b8112e229486(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A7C9017C0D08BC7A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a7c9017c0d08bc7a(regime);
                    bencher.iter(|| native_a7c9017c0d08bc7a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A7C9017C0D08BC7A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a7c9017c0d08bc7a(regime);
                    bencher.iter(|| rust_a7c9017c0d08bc7a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A7C9017C0D08BC7A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a7c9017c0d08bc7a(regime);
                    bencher.iter(|| reference_a7c9017c0d08bc7a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B06572FF85BC39C1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b06572ff85bc39c1(regime);
                    bencher.iter(|| native_b06572ff85bc39c1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B06572FF85BC39C1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b06572ff85bc39c1(regime);
                    bencher.iter(|| rust_b06572ff85bc39c1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B06572FF85BC39C1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b06572ff85bc39c1(regime);
                    bencher.iter(|| reference_b06572ff85bc39c1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C915A11B320E55DF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c915a11b320e55df(regime);
                    bencher.iter(|| native_c915a11b320e55df(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C915A11B320E55DF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c915a11b320e55df(regime);
                    bencher.iter(|| rust_c915a11b320e55df(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C915A11B320E55DF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c915a11b320e55df(regime);
                    bencher.iter(|| reference_c915a11b320e55df(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B27362A133D43BE9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b27362a133d43be9(regime);
                    bencher.iter(|| native_b27362a133d43be9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B27362A133D43BE9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b27362a133d43be9(regime);
                    bencher.iter(|| rust_b27362a133d43be9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B27362A133D43BE9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b27362a133d43be9(regime);
                    bencher.iter(|| reference_b27362a133d43be9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_304F53A7B11F082E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_304f53a7b11f082e(regime);
                    bencher.iter(|| native_304f53a7b11f082e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_304F53A7B11F082E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_304f53a7b11f082e(regime);
                    bencher.iter(|| rust_304f53a7b11f082e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_304F53A7B11F082E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_304f53a7b11f082e(regime);
                    bencher.iter(|| reference_304f53a7b11f082e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B43C890717ED9853.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b43c890717ed9853(regime);
                    bencher.iter(|| native_b43c890717ed9853(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B43C890717ED9853.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b43c890717ed9853(regime);
                    bencher.iter(|| rust_b43c890717ed9853(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B43C890717ED9853.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b43c890717ed9853(regime);
                    bencher.iter(|| reference_b43c890717ed9853(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_CF5986F014F89148.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_cf5986f014f89148(regime);
                    bencher.iter(|| native_cf5986f014f89148(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CF5986F014F89148.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_cf5986f014f89148(regime);
                    bencher.iter(|| rust_cf5986f014f89148(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CF5986F014F89148.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_cf5986f014f89148(regime);
                    bencher.iter(|| reference_cf5986f014f89148(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_6A02876DDEFA595F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_6a02876ddefa595f(regime);
                    bencher.iter(|| native_6a02876ddefa595f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6A02876DDEFA595F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6a02876ddefa595f(regime);
                    bencher.iter(|| rust_6a02876ddefa595f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6A02876DDEFA595F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6a02876ddefa595f(regime);
                    bencher.iter(|| reference_6a02876ddefa595f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_124EFE9F5FEF30B9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_124efe9f5fef30b9(regime);
                    bencher.iter(|| native_124efe9f5fef30b9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_124EFE9F5FEF30B9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_124efe9f5fef30b9(regime);
                    bencher.iter(|| rust_124efe9f5fef30b9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_124EFE9F5FEF30B9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_124efe9f5fef30b9(regime);
                    bencher.iter(|| reference_124efe9f5fef30b9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_BB5F9BC8AE843B3E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_bb5f9bc8ae843b3e(regime);
                    bencher.iter(|| native_bb5f9bc8ae843b3e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BB5F9BC8AE843B3E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_bb5f9bc8ae843b3e(regime);
                    bencher.iter(|| rust_bb5f9bc8ae843b3e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BB5F9BC8AE843B3E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_bb5f9bc8ae843b3e(regime);
                    bencher.iter(|| reference_bb5f9bc8ae843b3e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_0C5E4252EDE377CB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_0c5e4252ede377cb(regime);
                    bencher.iter(|| native_0c5e4252ede377cb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0C5E4252EDE377CB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0c5e4252ede377cb(regime);
                    bencher.iter(|| rust_0c5e4252ede377cb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0C5E4252EDE377CB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0c5e4252ede377cb(regime);
                    bencher.iter(|| reference_0c5e4252ede377cb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_3911987C29FEB283.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_3911987c29feb283(regime);
                    bencher.iter(|| native_3911987c29feb283(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3911987C29FEB283.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3911987c29feb283(regime);
                    bencher.iter(|| rust_3911987c29feb283(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3911987C29FEB283.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3911987c29feb283(regime);
                    bencher.iter(|| reference_3911987c29feb283(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_2091B865ECCC343A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_2091b865eccc343a(regime);
                    bencher.iter(|| native_2091b865eccc343a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2091B865ECCC343A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2091b865eccc343a(regime);
                    bencher.iter(|| rust_2091b865eccc343a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2091B865ECCC343A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2091b865eccc343a(regime);
                    bencher.iter(|| reference_2091b865eccc343a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_1138327BE0E71FB5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_1138327be0e71fb5(regime);
                    bencher.iter(|| native_1138327be0e71fb5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1138327BE0E71FB5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1138327be0e71fb5(regime);
                    bencher.iter(|| rust_1138327be0e71fb5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1138327BE0E71FB5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1138327be0e71fb5(regime);
                    bencher.iter(|| reference_1138327be0e71fb5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_611A12D4A0FD5972.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_611a12d4a0fd5972(regime);
                    bencher.iter(|| native_611a12d4a0fd5972(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_611A12D4A0FD5972.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_611a12d4a0fd5972(regime);
                    bencher.iter(|| rust_611a12d4a0fd5972(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_611A12D4A0FD5972.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_611a12d4a0fd5972(regime);
                    bencher.iter(|| reference_611a12d4a0fd5972(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_75E9FFA3F770B8F6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_75e9ffa3f770b8f6(regime);
                    bencher.iter(|| rust_75e9ffa3f770b8f6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_75E9FFA3F770B8F6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_75e9ffa3f770b8f6(regime);
                    bencher.iter(|| reference_75e9ffa3f770b8f6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_061CEB95FE5AEA3D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_061ceb95fe5aea3d(regime);
                    bencher.iter(|| rust_061ceb95fe5aea3d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_061CEB95FE5AEA3D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_061ceb95fe5aea3d(regime);
                    bencher.iter(|| reference_061ceb95fe5aea3d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_241EB43ECE45C646.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_241eb43ece45c646(regime);
                    bencher.iter(|| native_241eb43ece45c646(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_241EB43ECE45C646.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_241eb43ece45c646(regime);
                    bencher.iter(|| rust_241eb43ece45c646(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_241EB43ECE45C646.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_241eb43ece45c646(regime);
                    bencher.iter(|| reference_241eb43ece45c646(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_25D90A79AC2A1154.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_25d90a79ac2a1154(regime);
                    bencher.iter(|| native_25d90a79ac2a1154(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_25D90A79AC2A1154.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_25d90a79ac2a1154(regime);
                    bencher.iter(|| rust_25d90a79ac2a1154(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_25D90A79AC2A1154.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_25d90a79ac2a1154(regime);
                    bencher.iter(|| reference_25d90a79ac2a1154(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_7385F7924BFECCE3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_7385f7924bfecce3(regime);
                    bencher.iter(|| native_7385f7924bfecce3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7385F7924BFECCE3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7385f7924bfecce3(regime);
                    bencher.iter(|| rust_7385f7924bfecce3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7385F7924BFECCE3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7385f7924bfecce3(regime);
                    bencher.iter(|| reference_7385f7924bfecce3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_931E8BAC85DA51DB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_931e8bac85da51db(regime);
                    bencher.iter(|| native_931e8bac85da51db(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_931E8BAC85DA51DB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_931e8bac85da51db(regime);
                    bencher.iter(|| rust_931e8bac85da51db(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_931E8BAC85DA51DB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_931e8bac85da51db(regime);
                    bencher.iter(|| reference_931e8bac85da51db(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_BA0ABE1CA69041BC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ba0abe1ca69041bc(regime);
                    bencher.iter(|| native_ba0abe1ca69041bc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BA0ABE1CA69041BC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ba0abe1ca69041bc(regime);
                    bencher.iter(|| rust_ba0abe1ca69041bc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BA0ABE1CA69041BC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ba0abe1ca69041bc(regime);
                    bencher.iter(|| reference_ba0abe1ca69041bc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_BAD20A882F2334E9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_bad20a882f2334e9(regime);
                    bencher.iter(|| native_bad20a882f2334e9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BAD20A882F2334E9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_bad20a882f2334e9(regime);
                    bencher.iter(|| rust_bad20a882f2334e9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BAD20A882F2334E9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_bad20a882f2334e9(regime);
                    bencher.iter(|| reference_bad20a882f2334e9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_BD81855BCA317CE7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_bd81855bca317ce7(regime);
                    bencher.iter(|| native_bd81855bca317ce7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BD81855BCA317CE7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_bd81855bca317ce7(regime);
                    bencher.iter(|| rust_bd81855bca317ce7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BD81855BCA317CE7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_bd81855bca317ce7(regime);
                    bencher.iter(|| reference_bd81855bca317ce7(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_B9DC92EA1132BF36 , RUST_B9DC92EA1132BF36 , REFERENCE_B9DC92EA1132BF36 , NATIVE_A5853A8C9B21BA6F , RUST_A5853A8C9B21BA6F , REFERENCE_A5853A8C9B21BA6F , NATIVE_7944A6A9F584F899 , RUST_7944A6A9F584F899 , REFERENCE_7944A6A9F584F899 , NATIVE_7E337B5C3123EE03 , RUST_7E337B5C3123EE03 , REFERENCE_7E337B5C3123EE03 , NATIVE_B22B02887CEC89C3 , RUST_B22B02887CEC89C3 , REFERENCE_B22B02887CEC89C3 , NATIVE_1F4DB62E62465628 , RUST_1F4DB62E62465628 , REFERENCE_1F4DB62E62465628 , NATIVE_8D4A75BB9BE625B4 , RUST_8D4A75BB9BE625B4 , REFERENCE_8D4A75BB9BE625B4 , NATIVE_6836B8112E229486 , RUST_6836B8112E229486 , REFERENCE_6836B8112E229486 , NATIVE_A7C9017C0D08BC7A , RUST_A7C9017C0D08BC7A , REFERENCE_A7C9017C0D08BC7A , NATIVE_B06572FF85BC39C1 , RUST_B06572FF85BC39C1 , REFERENCE_B06572FF85BC39C1 , NATIVE_C915A11B320E55DF , RUST_C915A11B320E55DF , REFERENCE_C915A11B320E55DF , NATIVE_B27362A133D43BE9 , RUST_B27362A133D43BE9 , REFERENCE_B27362A133D43BE9 , NATIVE_304F53A7B11F082E , RUST_304F53A7B11F082E , REFERENCE_304F53A7B11F082E , NATIVE_B43C890717ED9853 , RUST_B43C890717ED9853 , REFERENCE_B43C890717ED9853 , NATIVE_CF5986F014F89148 , RUST_CF5986F014F89148 , REFERENCE_CF5986F014F89148 , NATIVE_6A02876DDEFA595F , RUST_6A02876DDEFA595F , REFERENCE_6A02876DDEFA595F , NATIVE_124EFE9F5FEF30B9 , RUST_124EFE9F5FEF30B9 , REFERENCE_124EFE9F5FEF30B9 , NATIVE_BB5F9BC8AE843B3E , RUST_BB5F9BC8AE843B3E , REFERENCE_BB5F9BC8AE843B3E , NATIVE_0C5E4252EDE377CB , RUST_0C5E4252EDE377CB , REFERENCE_0C5E4252EDE377CB , NATIVE_3911987C29FEB283 , RUST_3911987C29FEB283 , REFERENCE_3911987C29FEB283 , NATIVE_2091B865ECCC343A , RUST_2091B865ECCC343A , REFERENCE_2091B865ECCC343A , NATIVE_1138327BE0E71FB5 , RUST_1138327BE0E71FB5 , REFERENCE_1138327BE0E71FB5 , NATIVE_611A12D4A0FD5972 , RUST_611A12D4A0FD5972 , REFERENCE_611A12D4A0FD5972 , RUST_75E9FFA3F770B8F6 , REFERENCE_75E9FFA3F770B8F6 , RUST_061CEB95FE5AEA3D , REFERENCE_061CEB95FE5AEA3D , NATIVE_241EB43ECE45C646 , RUST_241EB43ECE45C646 , REFERENCE_241EB43ECE45C646 , NATIVE_25D90A79AC2A1154 , RUST_25D90A79AC2A1154 , REFERENCE_25D90A79AC2A1154 , NATIVE_7385F7924BFECCE3 , RUST_7385F7924BFECCE3 , REFERENCE_7385F7924BFECCE3 , NATIVE_931E8BAC85DA51DB , RUST_931E8BAC85DA51DB , REFERENCE_931E8BAC85DA51DB , NATIVE_BA0ABE1CA69041BC , RUST_BA0ABE1CA69041BC , REFERENCE_BA0ABE1CA69041BC , NATIVE_BAD20A882F2334E9 , RUST_BAD20A882F2334E9 , REFERENCE_BAD20A882F2334E9 , NATIVE_BD81855BCA317CE7 , RUST_BD81855BCA317CE7 , REFERENCE_BD81855BCA317CE7] , } , } ,);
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
