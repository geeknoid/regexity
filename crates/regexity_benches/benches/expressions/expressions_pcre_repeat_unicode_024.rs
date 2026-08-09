//! Count workloads for related pcre expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_pcre_repeat_unicode_024";
regexity::regex!(Native0, "PLAYSTATION 3.{1,200}WebKit", dialect = Pcre);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "PLAYSTATION 3.{1,200}WebKit", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(Native1, "<SCRIPT\\s{1,30}RUNAT=", dialect = Pcre);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "<SCRIPT\\s{1,30}RUNAT=", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(
    Native2,
    "RSDS[\\x00-\\xFF]{20}q:\\\\objchk_win7_amd64\\\\amd64\\\\init\\.pdb\\x00",
    dialect = Pcre
);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(
    Rust2,
    "RSDS[\\x00-\\xFF]{20}q:\\\\objchk_win7_amd64\\\\amd64\\\\init\\.pdb\\x00",
    dialect = Rust
);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(Native3, "Y:\\\\PROGRAMS\\\\.{20,300}\\.pas", dialect = Pcre);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Rust3, "Y:\\\\PROGRAMS\\\\.{20,300}\\.pas", dialect = Rust);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(
    Native4,
    " \\/autodiscover\\/autodiscover\\.json[^\\n]{1,300}owershell",
    dialect = Pcre
);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(
    Rust4,
    " \\/autodiscover\\/autodiscover\\.json[^\\n]{1,300}owershell",
    dialect = Rust
);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(
    Native5,
    "Email=autodiscover\\/autodiscover\\.json[^\\n]{1,400}401 0 0",
    dialect = Pcre
);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(
    Rust5,
    "Email=autodiscover\\/autodiscover\\.json[^\\n]{1,400}401 0 0",
    dialect = Rust
);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(
    Native6,
    "URL=file:\\/\\/\\/C:\\\\[^\\n]{1,50}\\.exe",
    dialect = Pcre
);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(
    Rust6,
    "URL=file:\\/\\/\\/C:\\\\[^\\n]{1,50}\\.exe",
    dialect = Rust
);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(Native7, "<script\\s{1,30}runat=", dialect = Pcre);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Rust7, "<script\\s{1,30}runat=", dialect = Rust);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(Native8, "eval\\s{2,20}\\(", dialect = Pcre);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Rust8, "eval\\s{2,20}\\(", dialect = Rust);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(
    Native9,
    "Email=autodiscover\\/autodiscover\\.json[^\\n]{1,400}200 0 0",
    dialect = Pcre
);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(
    Rust9,
    "Email=autodiscover\\/autodiscover\\.json[^\\n]{1,400}200 0 0",
    dialect = Rust
);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(
    Native10,
    "isSafeExpression Unsafe clause found in \\['[^\\n]{1,64}\\\\u0027",
    dialect = Pcre
);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(
    Rust10,
    "isSafeExpression Unsafe clause found in \\['[^\\n]{1,64}\\\\u0027",
    dialect = Rust
);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(
    Native11,
    "\\/mifs\\/aad\\/api\\/v2\\/[^\\n]{1,300} 200 [1-9][0-9]{0,60} ",
    dialect = Pcre
);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(
    Rust11,
    "\\/mifs\\/aad\\/api\\/v2\\/[^\\n]{1,300} 200 [1-9][0-9]{0,60} ",
    dialect = Rust
);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(Native12, "bn1=.{32}&sk1=[0-9a-zA-Z]{32}", dialect = Pcre);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Rust12, "bn1=.{32}&sk1=[0-9a-zA-Z]{32}", dialect = Rust);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(
    Native13,
    "Mozilla.{1,200}Mobile.{1,100}(Instagram).(\\d+)\\.(\\d+)\\.(\\d+)",
    dialect = Pcre
);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(
    Rust13,
    "Mozilla.{1,200}Mobile.{1,100}(Instagram).(\\d+)\\.(\\d+)\\.(\\d+)",
    dialect = Rust
);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(
    Native14,
    "Mozilla.{1,200}Mobile.{1,100}(Flipboard).(\\d+)\\.(\\d+)\\.(\\d+)",
    dialect = Pcre
);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(
    Rust14,
    "Mozilla.{1,200}Mobile.{1,100}(Flipboard).(\\d+)\\.(\\d+)\\.(\\d+)",
    dialect = Rust
);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(
    Native15,
    "Mozilla.{1,200}Mobile.{1,100}(Flipboard-Briefing).(\\d+)\\.(\\d+)\\.(\\d+)",
    dialect = Pcre
);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(
    Rust15,
    "Mozilla.{1,200}Mobile.{1,100}(Flipboard-Briefing).(\\d+)\\.(\\d+)\\.(\\d+)",
    dialect = Rust
);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(
    Native16,
    "Mozilla.{1,200}Mobile.{1,100}(DuckDuckGo)/(\\d+)",
    dialect = Pcre
);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(
    Rust16,
    "Mozilla.{1,200}Mobile.{1,100}(DuckDuckGo)/(\\d+)",
    dialect = Rust
);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(
    Native17,
    "Mozilla.{1,200}Android.{1,200}(GSA)/(\\d+)\\.(\\d+)\\.(\\d+)",
    dialect = Pcre
);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(
    Rust17,
    "Mozilla.{1,200}Android.{1,200}(GSA)/(\\d+)\\.(\\d+)\\.(\\d+)",
    dialect = Rust
);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(
    Native18,
    "Mozilla.{1,200}Mobile.{1,100}(KAKAOTALK)/(\\d+)\\.(\\d+)\\.(\\d+)",
    dialect = Pcre
);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(
    Rust18,
    "Mozilla.{1,200}Mobile.{1,100}(KAKAOTALK)/(\\d+)\\.(\\d+)\\.(\\d+)",
    dialect = Rust
);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(
    Native19,
    "Mozilla.{1,200}Mobile.{1,100}(Onefootball)\\/Android.(\\d+)\\.(\\d+)\\.(\\d+)",
    dialect = Pcre
);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(
    Rust19,
    "Mozilla.{1,200}Mobile.{1,100}(Onefootball)\\/Android.(\\d+)\\.(\\d+)\\.(\\d+)",
    dialect = Rust
);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(
    Native20,
    "AppleWebKit/\\d{1,10}\\.\\d{1,10}.{0,200} Safari.{0,200} (CreativeCloud)/(\\d+)\\.(\\d+).(\\d+)",
    dialect = Pcre
);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(
    Rust20,
    "AppleWebKit/\\d{1,10}\\.\\d{1,10}.{0,200} Safari.{0,200} (CreativeCloud)/(\\d+)\\.(\\d+).(\\d+)",
    dialect = Rust
);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(
    Native21,
    "https://github\\.com/[\\w\\-.]{1,39}/[\\w\\-.]{1,39}/?",
    dialect = Pcre
);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(
    Rust21,
    "https://github\\.com/[\\w\\-.]{1,39}/[\\w\\-.]{1,39}/?",
    dialect = Rust
);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(Native22, "ajax.{1,6}render.{1,6}widget_php", dialect = Pcre);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(Rust22, "ajax.{1,6}render.{1,6}widget_php", dialect = Rust);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(
    Native23,
    "String \\w{1,10}=request\\.getParameter\\(\\\"\\w{1,15}\\\"\\);",
    dialect = Pcre
);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(
    Rust23,
    "String \\w{1,10}=request\\.getParameter\\(\\\"\\w{1,15}\\\"\\);",
    dialect = Rust
);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(Native24, "-\\d{4}-\\d{2}\\.", dialect = Pcre);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(Rust24, "-\\d{4}-\\d{2}\\.", dialect = Rust);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(
    Native25,
    "sed -i [^\\r\\n]{1,128}CGI::param\\([^\\r\\n]{1,128}print[\\x20\\x09]{1,32}[^\\r\\n]{1,128}Cache-Control: no-cache[^\\r\\n]{1,128}print[\\x20\\x09]{1,32}[^\\r\\n]{1,128}Content-type: text\\/html[^\\r\\n]{1,128}my [^\\r\\n]{1,128}=[\\x09\\x20]{0,32}CGI::param\\([^\\r\\n]{1,128}system\\(",
    dialect = Pcre
);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(
    Rust25,
    "sed -i [^\\r\\n]{1,128}CGI::param\\([^\\r\\n]{1,128}print[\\x20\\x09]{1,32}[^\\r\\n]{1,128}Cache-Control: no-cache[^\\r\\n]{1,128}print[\\x20\\x09]{1,32}[^\\r\\n]{1,128}Content-type: text\\/html[^\\r\\n]{1,128}my [^\\r\\n]{1,128}=[\\x09\\x20]{0,32}CGI::param\\([^\\r\\n]{1,128}system\\(",
    dialect = Rust
);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(
    Native26,
    "\\x63\\x74\\x00\\x00.{3,20}\\x72\\x6F\\x74\\x65.{3,20}\\x75\\x61\\x6C\\x50.{3,20}\\x56\\x69\\x72\\x74",
    dialect = Pcre
);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(
    Rust26,
    "\\x63\\x74\\x00\\x00.{3,20}\\x72\\x6F\\x74\\x65.{3,20}\\x75\\x61\\x6C\\x50.{3,20}\\x56\\x69\\x72\\x74",
    dialect = Rust
);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(
    Native27,
    "eval\\{my.{1,20}Crypt::RC4->new\\(\\\".{1,50}->RC4\\(decode_base64\\(CGI::param\\(\\'.{1,30};eval\\s\\$.{1,30}\\\"Compatibility\\scheck:\\s\\$@\\\";\\}",
    dialect = Pcre
);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(
    Rust27,
    "eval\\{my.{1,20}Crypt::RC4->new\\(\\\".{1,50}->RC4\\(decode_base64\\(CGI::param\\(\\'.{1,30};eval\\s\\$.{1,30}\\\"Compatibility\\scheck:\\s\\$@\\\";\\}",
    dialect = Rust
);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(
    Native28,
    "\\[byte\\[\\]\\]\\(\\$\\w{1,64}\\.padright\\(\\d{1,2}\\)\\.substring\\([\\x09\\x20]{0,32}0[\\x09\\x20]{0,32},[\\x09\\x20]{0,32}\\d{1,2}\\)\\.tochararray\\(\\)\\)",
    dialect = Pcre
);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(
    Rust28,
    "\\[byte\\[\\]\\]\\(\\$\\w{1,64}\\.padright\\(\\d{1,2}\\)\\.substring\\([\\x09\\x20]{0,32}0[\\x09\\x20]{0,32},[\\x09\\x20]{0,32}\\d{1,2}\\)\\.tochararray\\(\\)\\)",
    dialect = Rust
);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(Native29, "height=\\d{3,4}&(amp;)?", dialect = Pcre);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(Rust29, "height=\\d{3,4}&(amp;)?", dialect = Rust);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(
    Native30,
    "RSDS[\\x00-\\xFF]{20}c:\\\\source\\\\dllconfig-master\\\\dllsource[\\x00-\\xFF]{0,500}\\.pdb\\x00",
    dialect = Pcre
);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(
    Rust30,
    "RSDS[\\x00-\\xFF]{20}c:\\\\source\\\\dllconfig-master\\\\dllsource[\\x00-\\xFF]{0,500}\\.pdb\\x00",
    dialect = Rust
);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(
    Native31,
    "RSDS[\\x00-\\xFF]{20}C:\\\\Users\\\\Developer\\\\Source[\\x00-\\xFF]{0,500}\\\\Release\\\\DllSource\\.pdb\\x00",
    dialect = Pcre
);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(
    Rust31,
    "RSDS[\\x00-\\xFF]{20}C:\\\\Users\\\\Developer\\\\Source[\\x00-\\xFF]{0,500}\\\\Release\\\\DllSource\\.pdb\\x00",
    dialect = Rust
);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 5055usize,
        id: "47c83ed04d971ffd",
        pattern: "PLAYSTATION 3.{1,200}WebKit",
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
        index: 4298usize,
        id: "5835e4fa375e8200",
        pattern: "<SCRIPT\\s{1,30}RUNAT=",
        engine: "YARA regex",
        url: "https://github.com/Neo23x0/signature-base/blob/e737ebd96c27a52ee99485d4d3e02e9c256d1d3a/yara/gen_webshells.yar",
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
        index: 5110usize,
        id: "69cb773bb9839457",
        pattern: "RSDS[\\x00-\\xFF]{20}q:\\\\objchk_win7_amd64\\\\amd64\\\\init\\.pdb\\x00",
        engine: "YARA regex",
        url: "https://github.com/Neo23x0/signature-base/blob/e737ebd96c27a52ee99485d4d3e02e9c256d1d3a/yara/gen_fireeye_redteam_tools.yar",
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
        index: 5272usize,
        id: "a7f1cfe22f86c8e8",
        pattern: "Y:\\\\PROGRAMS\\\\.{20,300}\\.pas",
        engine: "YARA regex",
        url: "https://github.com/Yara-Rules/rules/blob/0f93570194a80d2f2032869055808b0ddcdfb360/malware/POS_MalumPOS.yar",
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
        index: 171usize,
        id: "aa3e9591bfa4175a",
        pattern: " \\/autodiscover\\/autodiscover\\.json[^\\n]{1,300}owershell",
        engine: "YARA regex",
        url: "https://github.com/Neo23x0/signature-base/blob/e737ebd96c27a52ee99485d4d3e02e9c256d1d3a/yara/expl_cve_2022_41040_proxynoshell.yar",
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
        index: 4821usize,
        id: "b146e9ee89895781",
        pattern: "Email=autodiscover\\/autodiscover\\.json[^\\n]{1,400}401 0 0",
        engine: "YARA regex",
        url: "https://github.com/Neo23x0/signature-base/blob/e737ebd96c27a52ee99485d4d3e02e9c256d1d3a/yara/expl_proxyshell.yar",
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
        index: 5206usize,
        id: "b856bd736827a0b7",
        pattern: "URL=file:\\/\\/\\/C:\\\\[^\\n]{1,50}\\.exe",
        engine: "YARA regex",
        url: "https://github.com/Neo23x0/signature-base/blob/e737ebd96c27a52ee99485d4d3e02e9c256d1d3a/yara/gen_url_to_local_exe.yar",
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
        index: 4457usize,
        id: "c6ad01fe973a8360",
        pattern: "<script\\s{1,30}runat=",
        engine: "YARA regex",
        url: "https://github.com/Neo23x0/signature-base/blob/e737ebd96c27a52ee99485d4d3e02e9c256d1d3a/yara/gen_webshells.yar",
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
        index: 13249usize,
        id: "cadbf1eefd3c7b16",
        pattern: "eval\\s{2,20}\\(",
        engine: "YARA regex",
        url: "https://github.com/Neo23x0/signature-base/blob/e737ebd96c27a52ee99485d4d3e02e9c256d1d3a/yara/gen_webshells.yar",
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
        index: 4820usize,
        id: "ce7aadf7bab5e574",
        pattern: "Email=autodiscover\\/autodiscover\\.json[^\\n]{1,400}200 0 0",
        engine: "YARA regex",
        url: "https://github.com/Neo23x0/signature-base/blob/e737ebd96c27a52ee99485d4d3e02e9c256d1d3a/yara/expl_proxyshell.yar",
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
        index: 13488usize,
        id: "e5572cb694e55713",
        pattern: "isSafeExpression Unsafe clause found in \\['[^\\n]{1,64}\\\\u0027",
        engine: "YARA regex",
        url: "https://github.com/Neo23x0/signature-base/blob/e737ebd96c27a52ee99485d4d3e02e9c256d1d3a/yara/expl_cve_2021_26084_confluence_log.yar",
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
        index: 6889usize,
        id: "741b7bed7ed6c702",
        pattern: "\\/mifs\\/aad\\/api\\/v2\\/[^\\n]{1,300} 200 [1-9][0-9]{0,60} ",
        engine: "YARA regex",
        url: "https://github.com/Neo23x0/signature-base/blob/e737ebd96c27a52ee99485d4d3e02e9c256d1d3a/yara/expl_ivanti_epmm_mobileiron_cve_2023_35078.yar",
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
        index: 13111usize,
        id: "f511fe08bf409395",
        pattern: "bn1=.{32}&sk1=[0-9a-zA-Z]{32}",
        engine: "YARA regex",
        url: "https://github.com/Yara-Rules/rules/blob/0f93570194a80d2f2032869055808b0ddcdfb360/malware/MALW_Miscelanea.yar",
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
        index: 4997usize,
        id: "0b2c793faa507383",
        pattern: "Mozilla.{1,200}Mobile.{1,100}(Instagram).(\\d+)\\.(\\d+)\\.(\\d+)",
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
        index: 4995usize,
        id: "3cee4ccdf6dfa548",
        pattern: "Mozilla.{1,200}Mobile.{1,100}(Flipboard).(\\d+)\\.(\\d+)\\.(\\d+)",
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
        index: 4996usize,
        id: "e202753adcbb6143",
        pattern: "Mozilla.{1,200}Mobile.{1,100}(Flipboard-Briefing).(\\d+)\\.(\\d+)\\.(\\d+)",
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
        index: 4994usize,
        id: "b6792d51b4a0981c",
        pattern: "Mozilla.{1,200}Mobile.{1,100}(DuckDuckGo)/(\\d+)",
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
        index: 4992usize,
        id: "26f0c10c80f1b857",
        pattern: "Mozilla.{1,200}Android.{1,200}(GSA)/(\\d+)\\.(\\d+)\\.(\\d+)",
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
        index: 4998usize,
        id: "f39fe6750e6be5f7",
        pattern: "Mozilla.{1,200}Mobile.{1,100}(KAKAOTALK)/(\\d+)\\.(\\d+)\\.(\\d+)",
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
        index: 4999usize,
        id: "f010f60eafb59650",
        pattern: "Mozilla.{1,200}Mobile.{1,100}(Onefootball)\\/Android.(\\d+)\\.(\\d+)\\.(\\d+)",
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
        index: 4630usize,
        id: "2595d0a43674abda",
        pattern: "AppleWebKit/\\d{1,10}\\.\\d{1,10}.{0,200} Safari.{0,200} (CreativeCloud)/(\\d+)\\.(\\d+).(\\d+)",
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
        index: 13398usize,
        id: "79144b3d45d9ddde",
        pattern: "https://github\\.com/[\\w\\-.]{1,39}/[\\w\\-.]{1,39}/?",
        engine: "Ruby Onigmo",
        url: "https://github.com/forem/forem/blob/e42bbe20603b18de948f38532650e7a11694af92/app/liquid_tags/github_tag/github_readme_tag.rb",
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
        index: 13054usize,
        id: "1489890d342465c0",
        pattern: "ajax.{1,6}render.{1,6}widget_php",
        engine: "Suricata PCRE",
        url: "https://github.com/ptresearch/AttackDetection/blob/c97fab325bba4baaf7a80d1c2e398ffe7161a163/vBulletin_5.x_rce/vbulletin_5.x_rce.rules",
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
        index: 5174usize,
        id: "57feacc975076b8c",
        pattern: "String \\w{1,10}=request\\.getParameter\\(\\\"\\w{1,15}\\\"\\);",
        engine: "YARA regex",
        url: "https://github.com/Neo23x0/signature-base/blob/e737ebd96c27a52ee99485d4d3e02e9c256d1d3a/yara/apt_cn_brickstorm_sep25.yar",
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
        index: 3382usize,
        id: "85844a0d3d87e791",
        pattern: "-\\d{4}-\\d{2}\\.",
        engine: "PHP PCRE2",
        url: "https://github.com/matomo-org/matomo/blob/0dc026007b69a7da2294e3f8ae51270937ec9206/plugins/GeoIp2/GeoIP2AutoUpdater.php",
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
        index: 13723usize,
        id: "4bb445cdf5819bce",
        pattern: "sed -i [^\\r\\n]{1,128}CGI::param\\([^\\r\\n]{1,128}print[\\x20\\x09]{1,32}[^\\r\\n]{1,128}Cache-Control: no-cache[^\\r\\n]{1,128}print[\\x20\\x09]{1,32}[^\\r\\n]{1,128}Content-type: text\\/html[^\\r\\n]{1,128}my [^\\r\\n]{1,128}=[\\x09\\x20]{0,32}CGI::param\\([^\\r\\n]{1,128}system\\(",
        engine: "YARA regex",
        url: "https://github.com/Neo23x0/signature-base/blob/e737ebd96c27a52ee99485d4d3e02e9c256d1d3a/yara/apt_pulsesecure.yar",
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
        index: 8420usize,
        id: "c92add21d2faa55a",
        pattern: "\\x63\\x74\\x00\\x00.{3,20}\\x72\\x6F\\x74\\x65.{3,20}\\x75\\x61\\x6C\\x50.{3,20}\\x56\\x69\\x72\\x74",
        engine: "YARA regex",
        url: "https://github.com/Yara-Rules/rules/blob/0f93570194a80d2f2032869055808b0ddcdfb360/malware/APT_Grizzlybear_uscert.yar",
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
        index: 13250usize,
        id: "16f081224268c116",
        pattern: "eval\\{my.{1,20}Crypt::RC4->new\\(\\\".{1,50}->RC4\\(decode_base64\\(CGI::param\\(\\'.{1,30};eval\\s\\$.{1,30}\\\"Compatibility\\scheck:\\s\\$@\\\";\\}",
        engine: "YARA regex",
        url: "https://github.com/Neo23x0/signature-base/blob/e737ebd96c27a52ee99485d4d3e02e9c256d1d3a/yara/apt_report_ivanti_mandiant_jan24.yar",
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
        index: 7435usize,
        id: "724b936755b750ed",
        pattern: "\\[byte\\[\\]\\]\\(\\$\\w{1,64}\\.padright\\(\\d{1,2}\\)\\.substring\\([\\x09\\x20]{0,32}0[\\x09\\x20]{0,32},[\\x09\\x20]{0,32}\\d{1,2}\\)\\.tochararray\\(\\)\\)",
        engine: "YARA regex",
        url: "https://github.com/Neo23x0/signature-base/blob/e737ebd96c27a52ee99485d4d3e02e9c256d1d3a/yara/apt_solarwinds_sunburst.yar",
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
        index: 13354usize,
        id: "dba5e679f18ca06b",
        pattern: "height=\\d{3,4}&(amp;)?",
        engine: "Ruby Onigmo",
        url: "https://github.com/forem/forem/blob/e42bbe20603b18de948f38532650e7a11694af92/app/liquid_tags/codepen_tag.rb",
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
        index: 5109usize,
        id: "65573102bc9a9f92",
        pattern: "RSDS[\\x00-\\xFF]{20}c:\\\\source\\\\dllconfig-master\\\\dllsource[\\x00-\\xFF]{0,500}\\.pdb\\x00",
        engine: "YARA regex",
        url: "https://github.com/Neo23x0/signature-base/blob/e737ebd96c27a52ee99485d4d3e02e9c256d1d3a/yara/gen_fireeye_redteam_tools.yar",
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
        index: 5108usize,
        id: "992fc1f74dda8746",
        pattern: "RSDS[\\x00-\\xFF]{20}C:\\\\Users\\\\Developer\\\\Source[\\x00-\\xFF]{0,500}\\\\Release\\\\DllSource\\.pdb\\x00",
        engine: "YARA regex",
        url: "https://github.com/Neo23x0/signature-base/blob/e737ebd96c27a52ee99485d4d3e02e9c256d1d3a/yara/gen_fireeye_redteam_tools.yar",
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
    fn setup_rust_47c83ed04d971ffd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_47C83ED04D971FFD,
        GROUP_NAME,
        "count_rust_playstation_3_1_200_47c83ed04d971ffd"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_47c83ed04d971ffd)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_47c83ed04d971ffd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_47c83ed04d971ffd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_47c83ed04d971ffd)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_47c83ed04d971ffd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_47c83ed04d971ffd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_47c83ed04d971ffd)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_47c83ed04d971ffd)]
    #[bench::space_run(args = (8usize), setup = setup_rust_47c83ed04d971ffd)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_47c83ed04d971ffd)]
    #[bench::alternating(args = (10usize), setup = setup_rust_47c83ed04d971ffd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_47c83ed04d971ffd)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_47c83ed04d971ffd)]
    fn rust_47c83ed04d971ffd(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_47c83ed04d971ffd"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_47c83ed04d971ffd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_47C83ED04D971FFD,
        GROUP_NAME,
        "count_rust_playstation_3_1_200_47c83ed04d971ffd"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_47c83ed04d971ffd)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_47c83ed04d971ffd)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_47c83ed04d971ffd)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_47c83ed04d971ffd)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_47c83ed04d971ffd)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_47c83ed04d971ffd)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_47c83ed04d971ffd)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_47c83ed04d971ffd)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_47c83ed04d971ffd)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_47c83ed04d971ffd)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_47c83ed04d971ffd)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_47c83ed04d971ffd)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_47c83ed04d971ffd)]
    fn reference_47c83ed04d971ffd(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_47c83ed04d971ffd"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5835e4fa375e8200(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5835E4FA375E8200,
        GROUP_NAME,
        "count_rust_script_s_1_30_5835e4fa375e8200"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5835e4fa375e8200)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5835e4fa375e8200)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5835e4fa375e8200)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5835e4fa375e8200)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5835e4fa375e8200)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5835e4fa375e8200)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5835e4fa375e8200)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5835e4fa375e8200)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5835e4fa375e8200)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5835e4fa375e8200)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5835e4fa375e8200)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5835e4fa375e8200)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5835e4fa375e8200)]
    fn rust_5835e4fa375e8200(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5835e4fa375e8200"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5835e4fa375e8200(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5835E4FA375E8200,
        GROUP_NAME,
        "count_rust_script_s_1_30_5835e4fa375e8200"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5835e4fa375e8200)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5835e4fa375e8200)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5835e4fa375e8200)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5835e4fa375e8200)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5835e4fa375e8200)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5835e4fa375e8200)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5835e4fa375e8200)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5835e4fa375e8200)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5835e4fa375e8200)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5835e4fa375e8200)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5835e4fa375e8200)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5835e4fa375e8200)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5835e4fa375e8200)]
    fn reference_5835e4fa375e8200(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5835e4fa375e8200"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_69cb773bb9839457(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_69CB773BB9839457,
        GROUP_NAME,
        "count_rust_rsds_x00_xff_20_69cb773bb9839457"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_69cb773bb9839457)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_69cb773bb9839457)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_69cb773bb9839457)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_69cb773bb9839457)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_69cb773bb9839457)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_69cb773bb9839457)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_69cb773bb9839457)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_69cb773bb9839457)]
    #[bench::space_run(args = (8usize), setup = setup_rust_69cb773bb9839457)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_69cb773bb9839457)]
    #[bench::alternating(args = (10usize), setup = setup_rust_69cb773bb9839457)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_69cb773bb9839457)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_69cb773bb9839457)]
    fn rust_69cb773bb9839457(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_69cb773bb9839457"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_69cb773bb9839457(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_69CB773BB9839457,
        GROUP_NAME,
        "count_rust_rsds_x00_xff_20_69cb773bb9839457"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_69cb773bb9839457)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_69cb773bb9839457)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_69cb773bb9839457)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_69cb773bb9839457)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_69cb773bb9839457)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_69cb773bb9839457)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_69cb773bb9839457)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_69cb773bb9839457)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_69cb773bb9839457)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_69cb773bb9839457)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_69cb773bb9839457)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_69cb773bb9839457)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_69cb773bb9839457)]
    fn reference_69cb773bb9839457(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_69cb773bb9839457"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a7f1cfe22f86c8e8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A7F1CFE22F86C8E8,
        GROUP_NAME,
        "count_rust_y_programs_20_300_a7f1cfe22f86c8e8"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a7f1cfe22f86c8e8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a7f1cfe22f86c8e8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a7f1cfe22f86c8e8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a7f1cfe22f86c8e8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a7f1cfe22f86c8e8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a7f1cfe22f86c8e8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a7f1cfe22f86c8e8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a7f1cfe22f86c8e8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a7f1cfe22f86c8e8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a7f1cfe22f86c8e8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a7f1cfe22f86c8e8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a7f1cfe22f86c8e8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a7f1cfe22f86c8e8)]
    fn rust_a7f1cfe22f86c8e8(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a7f1cfe22f86c8e8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a7f1cfe22f86c8e8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A7F1CFE22F86C8E8,
        GROUP_NAME,
        "count_rust_y_programs_20_300_a7f1cfe22f86c8e8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a7f1cfe22f86c8e8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a7f1cfe22f86c8e8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a7f1cfe22f86c8e8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a7f1cfe22f86c8e8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a7f1cfe22f86c8e8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a7f1cfe22f86c8e8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a7f1cfe22f86c8e8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a7f1cfe22f86c8e8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a7f1cfe22f86c8e8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a7f1cfe22f86c8e8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a7f1cfe22f86c8e8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a7f1cfe22f86c8e8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a7f1cfe22f86c8e8)]
    fn reference_a7f1cfe22f86c8e8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a7f1cfe22f86c8e8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_aa3e9591bfa4175a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_AA3E9591BFA4175A,
        GROUP_NAME,
        "count_rust_autodiscover_autodiscover_js_aa3e9591bfa4175a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_aa3e9591bfa4175a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_aa3e9591bfa4175a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_aa3e9591bfa4175a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_aa3e9591bfa4175a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_aa3e9591bfa4175a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_aa3e9591bfa4175a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_aa3e9591bfa4175a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_aa3e9591bfa4175a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_aa3e9591bfa4175a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_aa3e9591bfa4175a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_aa3e9591bfa4175a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_aa3e9591bfa4175a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_aa3e9591bfa4175a)]
    fn rust_aa3e9591bfa4175a(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_aa3e9591bfa4175a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_aa3e9591bfa4175a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_AA3E9591BFA4175A,
        GROUP_NAME,
        "count_rust_autodiscover_autodiscover_js_aa3e9591bfa4175a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_aa3e9591bfa4175a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_aa3e9591bfa4175a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_aa3e9591bfa4175a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_aa3e9591bfa4175a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_aa3e9591bfa4175a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_aa3e9591bfa4175a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_aa3e9591bfa4175a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_aa3e9591bfa4175a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_aa3e9591bfa4175a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_aa3e9591bfa4175a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_aa3e9591bfa4175a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_aa3e9591bfa4175a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_aa3e9591bfa4175a)]
    fn reference_aa3e9591bfa4175a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_aa3e9591bfa4175a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b146e9ee89895781(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B146E9EE89895781,
        GROUP_NAME,
        "count_rust_email_autodiscover_autodisco_b146e9ee89895781"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b146e9ee89895781)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b146e9ee89895781)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b146e9ee89895781)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b146e9ee89895781)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b146e9ee89895781)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b146e9ee89895781)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b146e9ee89895781)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b146e9ee89895781)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b146e9ee89895781)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b146e9ee89895781)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b146e9ee89895781)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b146e9ee89895781)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b146e9ee89895781)]
    fn rust_b146e9ee89895781(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b146e9ee89895781"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b146e9ee89895781(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B146E9EE89895781,
        GROUP_NAME,
        "count_rust_email_autodiscover_autodisco_b146e9ee89895781"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b146e9ee89895781)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b146e9ee89895781)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b146e9ee89895781)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b146e9ee89895781)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b146e9ee89895781)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b146e9ee89895781)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b146e9ee89895781)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b146e9ee89895781)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b146e9ee89895781)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b146e9ee89895781)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b146e9ee89895781)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b146e9ee89895781)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b146e9ee89895781)]
    fn reference_b146e9ee89895781(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b146e9ee89895781"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b856bd736827a0b7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B856BD736827A0B7,
        GROUP_NAME,
        "count_rust_url_file_c_n_b856bd736827a0b7"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b856bd736827a0b7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b856bd736827a0b7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b856bd736827a0b7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b856bd736827a0b7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b856bd736827a0b7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b856bd736827a0b7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b856bd736827a0b7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b856bd736827a0b7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b856bd736827a0b7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b856bd736827a0b7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b856bd736827a0b7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b856bd736827a0b7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b856bd736827a0b7)]
    fn rust_b856bd736827a0b7(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b856bd736827a0b7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b856bd736827a0b7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B856BD736827A0B7,
        GROUP_NAME,
        "count_rust_url_file_c_n_b856bd736827a0b7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b856bd736827a0b7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b856bd736827a0b7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b856bd736827a0b7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b856bd736827a0b7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b856bd736827a0b7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b856bd736827a0b7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b856bd736827a0b7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b856bd736827a0b7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b856bd736827a0b7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b856bd736827a0b7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b856bd736827a0b7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b856bd736827a0b7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b856bd736827a0b7)]
    fn reference_b856bd736827a0b7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b856bd736827a0b7"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c6ad01fe973a8360(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C6AD01FE973A8360,
        GROUP_NAME,
        "count_rust_script_s_1_30_c6ad01fe973a8360"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c6ad01fe973a8360)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c6ad01fe973a8360)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c6ad01fe973a8360)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c6ad01fe973a8360)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c6ad01fe973a8360)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c6ad01fe973a8360)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c6ad01fe973a8360)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c6ad01fe973a8360)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c6ad01fe973a8360)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c6ad01fe973a8360)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c6ad01fe973a8360)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c6ad01fe973a8360)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c6ad01fe973a8360)]
    fn rust_c6ad01fe973a8360(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c6ad01fe973a8360"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c6ad01fe973a8360(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C6AD01FE973A8360,
        GROUP_NAME,
        "count_rust_script_s_1_30_c6ad01fe973a8360"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c6ad01fe973a8360)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c6ad01fe973a8360)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c6ad01fe973a8360)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c6ad01fe973a8360)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c6ad01fe973a8360)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c6ad01fe973a8360)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c6ad01fe973a8360)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c6ad01fe973a8360)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c6ad01fe973a8360)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c6ad01fe973a8360)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c6ad01fe973a8360)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c6ad01fe973a8360)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c6ad01fe973a8360)]
    fn reference_c6ad01fe973a8360(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c6ad01fe973a8360"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_cadbf1eefd3c7b16(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_CADBF1EEFD3C7B16,
        GROUP_NAME,
        "count_rust_eval_s_2_20_cadbf1eefd3c7b16"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_cadbf1eefd3c7b16)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_cadbf1eefd3c7b16)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_cadbf1eefd3c7b16)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_cadbf1eefd3c7b16)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_cadbf1eefd3c7b16)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_cadbf1eefd3c7b16)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_cadbf1eefd3c7b16)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_cadbf1eefd3c7b16)]
    #[bench::space_run(args = (8usize), setup = setup_rust_cadbf1eefd3c7b16)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_cadbf1eefd3c7b16)]
    #[bench::alternating(args = (10usize), setup = setup_rust_cadbf1eefd3c7b16)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_cadbf1eefd3c7b16)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_cadbf1eefd3c7b16)]
    fn rust_cadbf1eefd3c7b16(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_cadbf1eefd3c7b16"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_cadbf1eefd3c7b16(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CADBF1EEFD3C7B16,
        GROUP_NAME,
        "count_rust_eval_s_2_20_cadbf1eefd3c7b16"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_cadbf1eefd3c7b16)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_cadbf1eefd3c7b16)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_cadbf1eefd3c7b16)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_cadbf1eefd3c7b16)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_cadbf1eefd3c7b16)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_cadbf1eefd3c7b16)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_cadbf1eefd3c7b16)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_cadbf1eefd3c7b16)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_cadbf1eefd3c7b16)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_cadbf1eefd3c7b16)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_cadbf1eefd3c7b16)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_cadbf1eefd3c7b16)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_cadbf1eefd3c7b16)]
    fn reference_cadbf1eefd3c7b16(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_cadbf1eefd3c7b16"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ce7aadf7bab5e574(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_CE7AADF7BAB5E574,
        GROUP_NAME,
        "count_rust_email_autodiscover_autodisco_ce7aadf7bab5e574"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ce7aadf7bab5e574)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ce7aadf7bab5e574)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ce7aadf7bab5e574)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ce7aadf7bab5e574)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ce7aadf7bab5e574)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ce7aadf7bab5e574)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ce7aadf7bab5e574)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ce7aadf7bab5e574)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ce7aadf7bab5e574)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ce7aadf7bab5e574)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ce7aadf7bab5e574)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ce7aadf7bab5e574)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ce7aadf7bab5e574)]
    fn rust_ce7aadf7bab5e574(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ce7aadf7bab5e574"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ce7aadf7bab5e574(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CE7AADF7BAB5E574,
        GROUP_NAME,
        "count_rust_email_autodiscover_autodisco_ce7aadf7bab5e574"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ce7aadf7bab5e574)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ce7aadf7bab5e574)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ce7aadf7bab5e574)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ce7aadf7bab5e574)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ce7aadf7bab5e574)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ce7aadf7bab5e574)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ce7aadf7bab5e574)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ce7aadf7bab5e574)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ce7aadf7bab5e574)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ce7aadf7bab5e574)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ce7aadf7bab5e574)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ce7aadf7bab5e574)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ce7aadf7bab5e574)]
    fn reference_ce7aadf7bab5e574(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ce7aadf7bab5e574"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e5572cb694e55713(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E5572CB694E55713,
        GROUP_NAME,
        "count_rust_issafeexpression_unsafe_clau_e5572cb694e55713"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e5572cb694e55713)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e5572cb694e55713)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e5572cb694e55713)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e5572cb694e55713)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e5572cb694e55713)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e5572cb694e55713)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e5572cb694e55713)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e5572cb694e55713)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e5572cb694e55713)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e5572cb694e55713)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e5572cb694e55713)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e5572cb694e55713)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e5572cb694e55713)]
    fn rust_e5572cb694e55713(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e5572cb694e55713"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e5572cb694e55713(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E5572CB694E55713,
        GROUP_NAME,
        "count_rust_issafeexpression_unsafe_clau_e5572cb694e55713"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e5572cb694e55713)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e5572cb694e55713)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e5572cb694e55713)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e5572cb694e55713)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e5572cb694e55713)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e5572cb694e55713)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e5572cb694e55713)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e5572cb694e55713)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e5572cb694e55713)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e5572cb694e55713)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e5572cb694e55713)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e5572cb694e55713)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e5572cb694e55713)]
    fn reference_e5572cb694e55713(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e5572cb694e55713"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_741b7bed7ed6c702(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_741B7BED7ED6C702,
        GROUP_NAME,
        "count_rust_mifs_aad_api_v2_741b7bed7ed6c702"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_741b7bed7ed6c702)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_741b7bed7ed6c702)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_741b7bed7ed6c702)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_741b7bed7ed6c702)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_741b7bed7ed6c702)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_741b7bed7ed6c702)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_741b7bed7ed6c702)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_741b7bed7ed6c702)]
    #[bench::space_run(args = (8usize), setup = setup_rust_741b7bed7ed6c702)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_741b7bed7ed6c702)]
    #[bench::alternating(args = (10usize), setup = setup_rust_741b7bed7ed6c702)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_741b7bed7ed6c702)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_741b7bed7ed6c702)]
    fn rust_741b7bed7ed6c702(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_741b7bed7ed6c702"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_741b7bed7ed6c702(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_741B7BED7ED6C702,
        GROUP_NAME,
        "count_rust_mifs_aad_api_v2_741b7bed7ed6c702"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_741b7bed7ed6c702)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_741b7bed7ed6c702)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_741b7bed7ed6c702)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_741b7bed7ed6c702)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_741b7bed7ed6c702)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_741b7bed7ed6c702)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_741b7bed7ed6c702)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_741b7bed7ed6c702)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_741b7bed7ed6c702)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_741b7bed7ed6c702)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_741b7bed7ed6c702)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_741b7bed7ed6c702)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_741b7bed7ed6c702)]
    fn reference_741b7bed7ed6c702(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_741b7bed7ed6c702"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f511fe08bf409395(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F511FE08BF409395,
        GROUP_NAME,
        "count_rust_bn1_32_sk1_0_f511fe08bf409395"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f511fe08bf409395)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f511fe08bf409395)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f511fe08bf409395)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f511fe08bf409395)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f511fe08bf409395)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f511fe08bf409395)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f511fe08bf409395)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f511fe08bf409395)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f511fe08bf409395)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f511fe08bf409395)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f511fe08bf409395)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f511fe08bf409395)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f511fe08bf409395)]
    fn rust_f511fe08bf409395(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f511fe08bf409395"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f511fe08bf409395(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F511FE08BF409395,
        GROUP_NAME,
        "count_rust_bn1_32_sk1_0_f511fe08bf409395"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f511fe08bf409395)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f511fe08bf409395)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f511fe08bf409395)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f511fe08bf409395)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f511fe08bf409395)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f511fe08bf409395)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f511fe08bf409395)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f511fe08bf409395)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f511fe08bf409395)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f511fe08bf409395)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f511fe08bf409395)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f511fe08bf409395)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f511fe08bf409395)]
    fn reference_f511fe08bf409395(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f511fe08bf409395"
        );
        std::hint::black_box(result)
    }
    fn setup_native_0b2c793faa507383(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_0B2C793FAA507383,
        GROUP_NAME,
        "count_pcre_mozilla_1_200_mobile_0b2c793faa507383"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_0b2c793faa507383)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_0b2c793faa507383)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_0b2c793faa507383)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_0b2c793faa507383)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_0b2c793faa507383)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_0b2c793faa507383)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_0b2c793faa507383)]
    #[bench::zero_run(args = (7usize), setup = setup_native_0b2c793faa507383)]
    #[bench::space_run(args = (8usize), setup = setup_native_0b2c793faa507383)]
    #[bench::newline_run(args = (9usize), setup = setup_native_0b2c793faa507383)]
    #[bench::alternating(args = (10usize), setup = setup_native_0b2c793faa507383)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_0b2c793faa507383)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_0b2c793faa507383)]
    fn native_0b2c793faa507383(input: support::Input) -> usize {
        let result = native_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_0b2c793faa507383"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0b2c793faa507383(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0B2C793FAA507383,
        GROUP_NAME,
        "count_rust_mozilla_1_200_mobile_0b2c793faa507383"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0b2c793faa507383)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0b2c793faa507383)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0b2c793faa507383)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0b2c793faa507383)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0b2c793faa507383)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0b2c793faa507383)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0b2c793faa507383)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0b2c793faa507383)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0b2c793faa507383)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0b2c793faa507383)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0b2c793faa507383)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0b2c793faa507383)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0b2c793faa507383)]
    fn rust_0b2c793faa507383(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0b2c793faa507383"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0b2c793faa507383(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0B2C793FAA507383,
        GROUP_NAME,
        "count_rust_mozilla_1_200_mobile_0b2c793faa507383"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0b2c793faa507383)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0b2c793faa507383)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0b2c793faa507383)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0b2c793faa507383)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0b2c793faa507383)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0b2c793faa507383)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0b2c793faa507383)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0b2c793faa507383)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0b2c793faa507383)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0b2c793faa507383)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0b2c793faa507383)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0b2c793faa507383)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0b2c793faa507383)]
    fn reference_0b2c793faa507383(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0b2c793faa507383"
        );
        std::hint::black_box(result)
    }
    fn setup_native_3cee4ccdf6dfa548(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_3CEE4CCDF6DFA548,
        GROUP_NAME,
        "count_pcre_mozilla_1_200_mobile_3cee4ccdf6dfa548"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_3cee4ccdf6dfa548)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_3cee4ccdf6dfa548)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_3cee4ccdf6dfa548)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_3cee4ccdf6dfa548)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_3cee4ccdf6dfa548)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_3cee4ccdf6dfa548)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_3cee4ccdf6dfa548)]
    #[bench::zero_run(args = (7usize), setup = setup_native_3cee4ccdf6dfa548)]
    #[bench::space_run(args = (8usize), setup = setup_native_3cee4ccdf6dfa548)]
    #[bench::newline_run(args = (9usize), setup = setup_native_3cee4ccdf6dfa548)]
    #[bench::alternating(args = (10usize), setup = setup_native_3cee4ccdf6dfa548)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_3cee4ccdf6dfa548)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_3cee4ccdf6dfa548)]
    fn native_3cee4ccdf6dfa548(input: support::Input) -> usize {
        let result = native_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_3cee4ccdf6dfa548"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3cee4ccdf6dfa548(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3CEE4CCDF6DFA548,
        GROUP_NAME,
        "count_rust_mozilla_1_200_mobile_3cee4ccdf6dfa548"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3cee4ccdf6dfa548)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3cee4ccdf6dfa548)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3cee4ccdf6dfa548)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3cee4ccdf6dfa548)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3cee4ccdf6dfa548)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3cee4ccdf6dfa548)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3cee4ccdf6dfa548)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3cee4ccdf6dfa548)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3cee4ccdf6dfa548)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3cee4ccdf6dfa548)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3cee4ccdf6dfa548)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3cee4ccdf6dfa548)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3cee4ccdf6dfa548)]
    fn rust_3cee4ccdf6dfa548(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3cee4ccdf6dfa548"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3cee4ccdf6dfa548(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3CEE4CCDF6DFA548,
        GROUP_NAME,
        "count_rust_mozilla_1_200_mobile_3cee4ccdf6dfa548"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3cee4ccdf6dfa548)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3cee4ccdf6dfa548)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3cee4ccdf6dfa548)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3cee4ccdf6dfa548)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3cee4ccdf6dfa548)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3cee4ccdf6dfa548)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3cee4ccdf6dfa548)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3cee4ccdf6dfa548)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3cee4ccdf6dfa548)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3cee4ccdf6dfa548)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3cee4ccdf6dfa548)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3cee4ccdf6dfa548)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3cee4ccdf6dfa548)]
    fn reference_3cee4ccdf6dfa548(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3cee4ccdf6dfa548"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e202753adcbb6143(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E202753ADCBB6143,
        GROUP_NAME,
        "count_pcre_mozilla_1_200_mobile_e202753adcbb6143"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e202753adcbb6143)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e202753adcbb6143)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e202753adcbb6143)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e202753adcbb6143)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e202753adcbb6143)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e202753adcbb6143)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e202753adcbb6143)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e202753adcbb6143)]
    #[bench::space_run(args = (8usize), setup = setup_native_e202753adcbb6143)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e202753adcbb6143)]
    #[bench::alternating(args = (10usize), setup = setup_native_e202753adcbb6143)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e202753adcbb6143)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e202753adcbb6143)]
    fn native_e202753adcbb6143(input: support::Input) -> usize {
        let result = native_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e202753adcbb6143"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e202753adcbb6143(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E202753ADCBB6143,
        GROUP_NAME,
        "count_rust_mozilla_1_200_mobile_e202753adcbb6143"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e202753adcbb6143)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e202753adcbb6143)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e202753adcbb6143)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e202753adcbb6143)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e202753adcbb6143)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e202753adcbb6143)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e202753adcbb6143)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e202753adcbb6143)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e202753adcbb6143)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e202753adcbb6143)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e202753adcbb6143)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e202753adcbb6143)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e202753adcbb6143)]
    fn rust_e202753adcbb6143(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e202753adcbb6143"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e202753adcbb6143(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E202753ADCBB6143,
        GROUP_NAME,
        "count_rust_mozilla_1_200_mobile_e202753adcbb6143"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e202753adcbb6143)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e202753adcbb6143)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e202753adcbb6143)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e202753adcbb6143)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e202753adcbb6143)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e202753adcbb6143)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e202753adcbb6143)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e202753adcbb6143)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e202753adcbb6143)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e202753adcbb6143)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e202753adcbb6143)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e202753adcbb6143)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e202753adcbb6143)]
    fn reference_e202753adcbb6143(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e202753adcbb6143"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b6792d51b4a0981c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B6792D51B4A0981C,
        GROUP_NAME,
        "count_pcre_mozilla_1_200_mobile_b6792d51b4a0981c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b6792d51b4a0981c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b6792d51b4a0981c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b6792d51b4a0981c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b6792d51b4a0981c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b6792d51b4a0981c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b6792d51b4a0981c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b6792d51b4a0981c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b6792d51b4a0981c)]
    #[bench::space_run(args = (8usize), setup = setup_native_b6792d51b4a0981c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b6792d51b4a0981c)]
    #[bench::alternating(args = (10usize), setup = setup_native_b6792d51b4a0981c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b6792d51b4a0981c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b6792d51b4a0981c)]
    fn native_b6792d51b4a0981c(input: support::Input) -> usize {
        let result = native_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b6792d51b4a0981c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b6792d51b4a0981c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B6792D51B4A0981C,
        GROUP_NAME,
        "count_rust_mozilla_1_200_mobile_b6792d51b4a0981c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b6792d51b4a0981c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b6792d51b4a0981c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b6792d51b4a0981c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b6792d51b4a0981c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b6792d51b4a0981c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b6792d51b4a0981c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b6792d51b4a0981c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b6792d51b4a0981c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b6792d51b4a0981c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b6792d51b4a0981c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b6792d51b4a0981c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b6792d51b4a0981c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b6792d51b4a0981c)]
    fn rust_b6792d51b4a0981c(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b6792d51b4a0981c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b6792d51b4a0981c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B6792D51B4A0981C,
        GROUP_NAME,
        "count_rust_mozilla_1_200_mobile_b6792d51b4a0981c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b6792d51b4a0981c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b6792d51b4a0981c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b6792d51b4a0981c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b6792d51b4a0981c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b6792d51b4a0981c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b6792d51b4a0981c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b6792d51b4a0981c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b6792d51b4a0981c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b6792d51b4a0981c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b6792d51b4a0981c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b6792d51b4a0981c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b6792d51b4a0981c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b6792d51b4a0981c)]
    fn reference_b6792d51b4a0981c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b6792d51b4a0981c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_26f0c10c80f1b857(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_26F0C10C80F1B857,
        GROUP_NAME,
        "count_pcre_mozilla_1_200_android_26f0c10c80f1b857"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_26f0c10c80f1b857)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_26f0c10c80f1b857)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_26f0c10c80f1b857)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_26f0c10c80f1b857)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_26f0c10c80f1b857)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_26f0c10c80f1b857)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_26f0c10c80f1b857)]
    #[bench::zero_run(args = (7usize), setup = setup_native_26f0c10c80f1b857)]
    #[bench::space_run(args = (8usize), setup = setup_native_26f0c10c80f1b857)]
    #[bench::newline_run(args = (9usize), setup = setup_native_26f0c10c80f1b857)]
    #[bench::alternating(args = (10usize), setup = setup_native_26f0c10c80f1b857)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_26f0c10c80f1b857)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_26f0c10c80f1b857)]
    fn native_26f0c10c80f1b857(input: support::Input) -> usize {
        let result = native_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_26f0c10c80f1b857"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_26f0c10c80f1b857(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_26F0C10C80F1B857,
        GROUP_NAME,
        "count_rust_mozilla_1_200_android_26f0c10c80f1b857"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_26f0c10c80f1b857)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_26f0c10c80f1b857)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_26f0c10c80f1b857)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_26f0c10c80f1b857)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_26f0c10c80f1b857)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_26f0c10c80f1b857)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_26f0c10c80f1b857)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_26f0c10c80f1b857)]
    #[bench::space_run(args = (8usize), setup = setup_rust_26f0c10c80f1b857)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_26f0c10c80f1b857)]
    #[bench::alternating(args = (10usize), setup = setup_rust_26f0c10c80f1b857)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_26f0c10c80f1b857)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_26f0c10c80f1b857)]
    fn rust_26f0c10c80f1b857(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_26f0c10c80f1b857"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_26f0c10c80f1b857(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_26F0C10C80F1B857,
        GROUP_NAME,
        "count_rust_mozilla_1_200_android_26f0c10c80f1b857"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_26f0c10c80f1b857)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_26f0c10c80f1b857)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_26f0c10c80f1b857)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_26f0c10c80f1b857)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_26f0c10c80f1b857)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_26f0c10c80f1b857)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_26f0c10c80f1b857)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_26f0c10c80f1b857)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_26f0c10c80f1b857)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_26f0c10c80f1b857)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_26f0c10c80f1b857)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_26f0c10c80f1b857)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_26f0c10c80f1b857)]
    fn reference_26f0c10c80f1b857(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_26f0c10c80f1b857"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f39fe6750e6be5f7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F39FE6750E6BE5F7,
        GROUP_NAME,
        "count_pcre_mozilla_1_200_mobile_f39fe6750e6be5f7"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f39fe6750e6be5f7)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f39fe6750e6be5f7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f39fe6750e6be5f7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f39fe6750e6be5f7)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f39fe6750e6be5f7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f39fe6750e6be5f7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f39fe6750e6be5f7)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f39fe6750e6be5f7)]
    #[bench::space_run(args = (8usize), setup = setup_native_f39fe6750e6be5f7)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f39fe6750e6be5f7)]
    #[bench::alternating(args = (10usize), setup = setup_native_f39fe6750e6be5f7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f39fe6750e6be5f7)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f39fe6750e6be5f7)]
    fn native_f39fe6750e6be5f7(input: support::Input) -> usize {
        let result = native_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f39fe6750e6be5f7"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f39fe6750e6be5f7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F39FE6750E6BE5F7,
        GROUP_NAME,
        "count_rust_mozilla_1_200_mobile_f39fe6750e6be5f7"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f39fe6750e6be5f7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f39fe6750e6be5f7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f39fe6750e6be5f7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f39fe6750e6be5f7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f39fe6750e6be5f7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f39fe6750e6be5f7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f39fe6750e6be5f7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f39fe6750e6be5f7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f39fe6750e6be5f7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f39fe6750e6be5f7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f39fe6750e6be5f7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f39fe6750e6be5f7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f39fe6750e6be5f7)]
    fn rust_f39fe6750e6be5f7(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f39fe6750e6be5f7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f39fe6750e6be5f7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F39FE6750E6BE5F7,
        GROUP_NAME,
        "count_rust_mozilla_1_200_mobile_f39fe6750e6be5f7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f39fe6750e6be5f7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f39fe6750e6be5f7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f39fe6750e6be5f7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f39fe6750e6be5f7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f39fe6750e6be5f7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f39fe6750e6be5f7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f39fe6750e6be5f7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f39fe6750e6be5f7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f39fe6750e6be5f7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f39fe6750e6be5f7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f39fe6750e6be5f7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f39fe6750e6be5f7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f39fe6750e6be5f7)]
    fn reference_f39fe6750e6be5f7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f39fe6750e6be5f7"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f010f60eafb59650(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F010F60EAFB59650,
        GROUP_NAME,
        "count_pcre_mozilla_1_200_mobile_f010f60eafb59650"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f010f60eafb59650)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f010f60eafb59650)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f010f60eafb59650)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f010f60eafb59650)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f010f60eafb59650)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f010f60eafb59650)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f010f60eafb59650)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f010f60eafb59650)]
    #[bench::space_run(args = (8usize), setup = setup_native_f010f60eafb59650)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f010f60eafb59650)]
    #[bench::alternating(args = (10usize), setup = setup_native_f010f60eafb59650)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f010f60eafb59650)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f010f60eafb59650)]
    fn native_f010f60eafb59650(input: support::Input) -> usize {
        let result = native_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f010f60eafb59650"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f010f60eafb59650(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F010F60EAFB59650,
        GROUP_NAME,
        "count_rust_mozilla_1_200_mobile_f010f60eafb59650"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f010f60eafb59650)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f010f60eafb59650)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f010f60eafb59650)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f010f60eafb59650)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f010f60eafb59650)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f010f60eafb59650)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f010f60eafb59650)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f010f60eafb59650)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f010f60eafb59650)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f010f60eafb59650)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f010f60eafb59650)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f010f60eafb59650)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f010f60eafb59650)]
    fn rust_f010f60eafb59650(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f010f60eafb59650"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f010f60eafb59650(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F010F60EAFB59650,
        GROUP_NAME,
        "count_rust_mozilla_1_200_mobile_f010f60eafb59650"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f010f60eafb59650)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f010f60eafb59650)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f010f60eafb59650)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f010f60eafb59650)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f010f60eafb59650)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f010f60eafb59650)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f010f60eafb59650)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f010f60eafb59650)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f010f60eafb59650)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f010f60eafb59650)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f010f60eafb59650)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f010f60eafb59650)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f010f60eafb59650)]
    fn reference_f010f60eafb59650(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f010f60eafb59650"
        );
        std::hint::black_box(result)
    }
    fn setup_native_2595d0a43674abda(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_2595D0A43674ABDA,
        GROUP_NAME,
        "count_pcre_applewebkit_d_1_10_2595d0a43674abda"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_2595d0a43674abda)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_2595d0a43674abda)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_2595d0a43674abda)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_2595d0a43674abda)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_2595d0a43674abda)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_2595d0a43674abda)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_2595d0a43674abda)]
    #[bench::zero_run(args = (7usize), setup = setup_native_2595d0a43674abda)]
    #[bench::space_run(args = (8usize), setup = setup_native_2595d0a43674abda)]
    #[bench::newline_run(args = (9usize), setup = setup_native_2595d0a43674abda)]
    #[bench::alternating(args = (10usize), setup = setup_native_2595d0a43674abda)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_2595d0a43674abda)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_2595d0a43674abda)]
    fn native_2595d0a43674abda(input: support::Input) -> usize {
        let result = native_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_2595d0a43674abda"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2595d0a43674abda(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2595D0A43674ABDA,
        GROUP_NAME,
        "count_rust_applewebkit_d_1_10_2595d0a43674abda"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2595d0a43674abda)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2595d0a43674abda)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2595d0a43674abda)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2595d0a43674abda)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2595d0a43674abda)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2595d0a43674abda)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2595d0a43674abda)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2595d0a43674abda)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2595d0a43674abda)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2595d0a43674abda)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2595d0a43674abda)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2595d0a43674abda)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2595d0a43674abda)]
    fn rust_2595d0a43674abda(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2595d0a43674abda"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2595d0a43674abda(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2595D0A43674ABDA,
        GROUP_NAME,
        "count_rust_applewebkit_d_1_10_2595d0a43674abda"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2595d0a43674abda)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2595d0a43674abda)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2595d0a43674abda)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2595d0a43674abda)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2595d0a43674abda)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2595d0a43674abda)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2595d0a43674abda)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2595d0a43674abda)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2595d0a43674abda)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2595d0a43674abda)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2595d0a43674abda)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2595d0a43674abda)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2595d0a43674abda)]
    fn reference_2595d0a43674abda(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2595d0a43674abda"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_79144b3d45d9ddde(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_79144B3D45D9DDDE,
        GROUP_NAME,
        "count_rust_https_github_com_w_79144b3d45d9ddde"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_79144b3d45d9ddde)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_79144b3d45d9ddde)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_79144b3d45d9ddde)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_79144b3d45d9ddde)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_79144b3d45d9ddde)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_79144b3d45d9ddde)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_79144b3d45d9ddde)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_79144b3d45d9ddde)]
    #[bench::space_run(args = (8usize), setup = setup_rust_79144b3d45d9ddde)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_79144b3d45d9ddde)]
    #[bench::alternating(args = (10usize), setup = setup_rust_79144b3d45d9ddde)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_79144b3d45d9ddde)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_79144b3d45d9ddde)]
    fn rust_79144b3d45d9ddde(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_79144b3d45d9ddde"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_79144b3d45d9ddde(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_79144B3D45D9DDDE,
        GROUP_NAME,
        "count_rust_https_github_com_w_79144b3d45d9ddde"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_79144b3d45d9ddde)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_79144b3d45d9ddde)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_79144b3d45d9ddde)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_79144b3d45d9ddde)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_79144b3d45d9ddde)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_79144b3d45d9ddde)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_79144b3d45d9ddde)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_79144b3d45d9ddde)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_79144b3d45d9ddde)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_79144b3d45d9ddde)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_79144b3d45d9ddde)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_79144b3d45d9ddde)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_79144b3d45d9ddde)]
    fn reference_79144b3d45d9ddde(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_79144b3d45d9ddde"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1489890d342465c0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1489890D342465C0,
        GROUP_NAME,
        "count_rust_ajax_1_6_render_1489890d342465c0"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1489890d342465c0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1489890d342465c0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1489890d342465c0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1489890d342465c0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1489890d342465c0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1489890d342465c0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1489890d342465c0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1489890d342465c0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1489890d342465c0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1489890d342465c0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1489890d342465c0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1489890d342465c0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1489890d342465c0)]
    fn rust_1489890d342465c0(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1489890d342465c0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1489890d342465c0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1489890D342465C0,
        GROUP_NAME,
        "count_rust_ajax_1_6_render_1489890d342465c0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1489890d342465c0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1489890d342465c0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1489890d342465c0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1489890d342465c0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1489890d342465c0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1489890d342465c0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1489890d342465c0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1489890d342465c0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1489890d342465c0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1489890d342465c0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1489890d342465c0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1489890d342465c0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1489890d342465c0)]
    fn reference_1489890d342465c0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1489890d342465c0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_57feacc975076b8c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_57FEACC975076B8C,
        GROUP_NAME,
        "count_rust_string_w_1_10_57feacc975076b8c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_57feacc975076b8c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_57feacc975076b8c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_57feacc975076b8c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_57feacc975076b8c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_57feacc975076b8c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_57feacc975076b8c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_57feacc975076b8c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_57feacc975076b8c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_57feacc975076b8c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_57feacc975076b8c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_57feacc975076b8c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_57feacc975076b8c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_57feacc975076b8c)]
    fn rust_57feacc975076b8c(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_57feacc975076b8c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_57feacc975076b8c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_57FEACC975076B8C,
        GROUP_NAME,
        "count_rust_string_w_1_10_57feacc975076b8c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_57feacc975076b8c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_57feacc975076b8c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_57feacc975076b8c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_57feacc975076b8c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_57feacc975076b8c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_57feacc975076b8c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_57feacc975076b8c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_57feacc975076b8c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_57feacc975076b8c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_57feacc975076b8c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_57feacc975076b8c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_57feacc975076b8c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_57feacc975076b8c)]
    fn reference_57feacc975076b8c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_57feacc975076b8c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_85844a0d3d87e791(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_85844A0D3D87E791,
        GROUP_NAME,
        "count_rust_d_4_d_2_85844a0d3d87e791"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_85844a0d3d87e791)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_85844a0d3d87e791)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_85844a0d3d87e791)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_85844a0d3d87e791)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_85844a0d3d87e791)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_85844a0d3d87e791)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_85844a0d3d87e791)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_85844a0d3d87e791)]
    #[bench::space_run(args = (8usize), setup = setup_rust_85844a0d3d87e791)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_85844a0d3d87e791)]
    #[bench::alternating(args = (10usize), setup = setup_rust_85844a0d3d87e791)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_85844a0d3d87e791)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_85844a0d3d87e791)]
    fn rust_85844a0d3d87e791(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_85844a0d3d87e791"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_85844a0d3d87e791(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_85844A0D3D87E791,
        GROUP_NAME,
        "count_rust_d_4_d_2_85844a0d3d87e791"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_85844a0d3d87e791)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_85844a0d3d87e791)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_85844a0d3d87e791)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_85844a0d3d87e791)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_85844a0d3d87e791)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_85844a0d3d87e791)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_85844a0d3d87e791)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_85844a0d3d87e791)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_85844a0d3d87e791)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_85844a0d3d87e791)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_85844a0d3d87e791)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_85844a0d3d87e791)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_85844a0d3d87e791)]
    fn reference_85844a0d3d87e791(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_85844a0d3d87e791"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4bb445cdf5819bce(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4BB445CDF5819BCE,
        GROUP_NAME,
        "count_rust_sed_i_r_n_4bb445cdf5819bce"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4bb445cdf5819bce)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4bb445cdf5819bce)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4bb445cdf5819bce)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4bb445cdf5819bce)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4bb445cdf5819bce)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4bb445cdf5819bce)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4bb445cdf5819bce)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4bb445cdf5819bce)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4bb445cdf5819bce)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4bb445cdf5819bce)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4bb445cdf5819bce)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4bb445cdf5819bce)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4bb445cdf5819bce)]
    fn rust_4bb445cdf5819bce(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4bb445cdf5819bce"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4bb445cdf5819bce(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4BB445CDF5819BCE,
        GROUP_NAME,
        "count_rust_sed_i_r_n_4bb445cdf5819bce"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4bb445cdf5819bce)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4bb445cdf5819bce)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4bb445cdf5819bce)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4bb445cdf5819bce)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4bb445cdf5819bce)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4bb445cdf5819bce)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4bb445cdf5819bce)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4bb445cdf5819bce)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4bb445cdf5819bce)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4bb445cdf5819bce)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4bb445cdf5819bce)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4bb445cdf5819bce)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4bb445cdf5819bce)]
    fn reference_4bb445cdf5819bce(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4bb445cdf5819bce"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c92add21d2faa55a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C92ADD21D2FAA55A,
        GROUP_NAME,
        "count_rust_x63_x74_x00_x00_c92add21d2faa55a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c92add21d2faa55a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c92add21d2faa55a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c92add21d2faa55a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c92add21d2faa55a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c92add21d2faa55a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c92add21d2faa55a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c92add21d2faa55a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c92add21d2faa55a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c92add21d2faa55a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c92add21d2faa55a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c92add21d2faa55a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c92add21d2faa55a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c92add21d2faa55a)]
    fn rust_c92add21d2faa55a(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c92add21d2faa55a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c92add21d2faa55a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C92ADD21D2FAA55A,
        GROUP_NAME,
        "count_rust_x63_x74_x00_x00_c92add21d2faa55a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c92add21d2faa55a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c92add21d2faa55a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c92add21d2faa55a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c92add21d2faa55a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c92add21d2faa55a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c92add21d2faa55a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c92add21d2faa55a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c92add21d2faa55a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c92add21d2faa55a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c92add21d2faa55a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c92add21d2faa55a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c92add21d2faa55a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c92add21d2faa55a)]
    fn reference_c92add21d2faa55a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c92add21d2faa55a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_16f081224268c116(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_16F081224268C116,
        GROUP_NAME,
        "count_rust_eval_my_1_20_16f081224268c116"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_16f081224268c116)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_16f081224268c116)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_16f081224268c116)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_16f081224268c116)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_16f081224268c116)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_16f081224268c116)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_16f081224268c116)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_16f081224268c116)]
    #[bench::space_run(args = (8usize), setup = setup_rust_16f081224268c116)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_16f081224268c116)]
    #[bench::alternating(args = (10usize), setup = setup_rust_16f081224268c116)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_16f081224268c116)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_16f081224268c116)]
    fn rust_16f081224268c116(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_16f081224268c116"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_16f081224268c116(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_16F081224268C116,
        GROUP_NAME,
        "count_rust_eval_my_1_20_16f081224268c116"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_16f081224268c116)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_16f081224268c116)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_16f081224268c116)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_16f081224268c116)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_16f081224268c116)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_16f081224268c116)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_16f081224268c116)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_16f081224268c116)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_16f081224268c116)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_16f081224268c116)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_16f081224268c116)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_16f081224268c116)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_16f081224268c116)]
    fn reference_16f081224268c116(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_16f081224268c116"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_724b936755b750ed(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_724B936755B750ED,
        GROUP_NAME,
        "count_rust_byte_w_1_64_724b936755b750ed"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_724b936755b750ed)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_724b936755b750ed)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_724b936755b750ed)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_724b936755b750ed)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_724b936755b750ed)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_724b936755b750ed)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_724b936755b750ed)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_724b936755b750ed)]
    #[bench::space_run(args = (8usize), setup = setup_rust_724b936755b750ed)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_724b936755b750ed)]
    #[bench::alternating(args = (10usize), setup = setup_rust_724b936755b750ed)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_724b936755b750ed)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_724b936755b750ed)]
    fn rust_724b936755b750ed(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_724b936755b750ed"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_724b936755b750ed(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_724B936755B750ED,
        GROUP_NAME,
        "count_rust_byte_w_1_64_724b936755b750ed"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_724b936755b750ed)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_724b936755b750ed)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_724b936755b750ed)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_724b936755b750ed)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_724b936755b750ed)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_724b936755b750ed)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_724b936755b750ed)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_724b936755b750ed)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_724b936755b750ed)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_724b936755b750ed)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_724b936755b750ed)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_724b936755b750ed)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_724b936755b750ed)]
    fn reference_724b936755b750ed(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_724b936755b750ed"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_dba5e679f18ca06b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_DBA5E679F18CA06B,
        GROUP_NAME,
        "count_rust_height_d_3_4_dba5e679f18ca06b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_dba5e679f18ca06b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_dba5e679f18ca06b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_dba5e679f18ca06b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_dba5e679f18ca06b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_dba5e679f18ca06b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_dba5e679f18ca06b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_dba5e679f18ca06b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_dba5e679f18ca06b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_dba5e679f18ca06b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_dba5e679f18ca06b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_dba5e679f18ca06b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_dba5e679f18ca06b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_dba5e679f18ca06b)]
    fn rust_dba5e679f18ca06b(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_dba5e679f18ca06b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_dba5e679f18ca06b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DBA5E679F18CA06B,
        GROUP_NAME,
        "count_rust_height_d_3_4_dba5e679f18ca06b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_dba5e679f18ca06b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_dba5e679f18ca06b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_dba5e679f18ca06b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_dba5e679f18ca06b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_dba5e679f18ca06b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_dba5e679f18ca06b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_dba5e679f18ca06b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_dba5e679f18ca06b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_dba5e679f18ca06b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_dba5e679f18ca06b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_dba5e679f18ca06b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_dba5e679f18ca06b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_dba5e679f18ca06b)]
    fn reference_dba5e679f18ca06b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_dba5e679f18ca06b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_65573102bc9a9f92(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_65573102BC9A9F92,
        GROUP_NAME,
        "count_rust_rsds_x00_xff_20_65573102bc9a9f92"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_65573102bc9a9f92)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_65573102bc9a9f92)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_65573102bc9a9f92)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_65573102bc9a9f92)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_65573102bc9a9f92)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_65573102bc9a9f92)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_65573102bc9a9f92)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_65573102bc9a9f92)]
    #[bench::space_run(args = (8usize), setup = setup_rust_65573102bc9a9f92)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_65573102bc9a9f92)]
    #[bench::alternating(args = (10usize), setup = setup_rust_65573102bc9a9f92)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_65573102bc9a9f92)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_65573102bc9a9f92)]
    fn rust_65573102bc9a9f92(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_65573102bc9a9f92"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_65573102bc9a9f92(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_65573102BC9A9F92,
        GROUP_NAME,
        "count_rust_rsds_x00_xff_20_65573102bc9a9f92"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_65573102bc9a9f92)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_65573102bc9a9f92)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_65573102bc9a9f92)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_65573102bc9a9f92)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_65573102bc9a9f92)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_65573102bc9a9f92)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_65573102bc9a9f92)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_65573102bc9a9f92)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_65573102bc9a9f92)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_65573102bc9a9f92)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_65573102bc9a9f92)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_65573102bc9a9f92)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_65573102bc9a9f92)]
    fn reference_65573102bc9a9f92(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_65573102bc9a9f92"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_992fc1f74dda8746(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_992FC1F74DDA8746,
        GROUP_NAME,
        "count_rust_rsds_x00_xff_20_992fc1f74dda8746"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_992fc1f74dda8746)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_992fc1f74dda8746)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_992fc1f74dda8746)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_992fc1f74dda8746)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_992fc1f74dda8746)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_992fc1f74dda8746)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_992fc1f74dda8746)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_992fc1f74dda8746)]
    #[bench::space_run(args = (8usize), setup = setup_rust_992fc1f74dda8746)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_992fc1f74dda8746)]
    #[bench::alternating(args = (10usize), setup = setup_rust_992fc1f74dda8746)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_992fc1f74dda8746)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_992fc1f74dda8746)]
    fn rust_992fc1f74dda8746(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_992fc1f74dda8746"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_992fc1f74dda8746(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_992FC1F74DDA8746,
        GROUP_NAME,
        "count_rust_rsds_x00_xff_20_992fc1f74dda8746"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_992fc1f74dda8746)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_992fc1f74dda8746)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_992fc1f74dda8746)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_992fc1f74dda8746)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_992fc1f74dda8746)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_992fc1f74dda8746)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_992fc1f74dda8746)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_992fc1f74dda8746)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_992fc1f74dda8746)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_992fc1f74dda8746)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_992fc1f74dda8746)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_992fc1f74dda8746)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_992fc1f74dda8746)]
    fn reference_992fc1f74dda8746(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_992fc1f74dda8746"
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
                criterion::BenchmarkId::new(RUST_47C83ED04D971FFD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_47c83ed04d971ffd(regime);
                    bencher.iter(|| rust_47c83ed04d971ffd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_47C83ED04D971FFD.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_47c83ed04d971ffd(regime);
                    bencher.iter(|| reference_47c83ed04d971ffd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5835E4FA375E8200.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5835e4fa375e8200(regime);
                    bencher.iter(|| rust_5835e4fa375e8200(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5835E4FA375E8200.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5835e4fa375e8200(regime);
                    bencher.iter(|| reference_5835e4fa375e8200(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_69CB773BB9839457.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_69cb773bb9839457(regime);
                    bencher.iter(|| rust_69cb773bb9839457(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_69CB773BB9839457.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_69cb773bb9839457(regime);
                    bencher.iter(|| reference_69cb773bb9839457(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A7F1CFE22F86C8E8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a7f1cfe22f86c8e8(regime);
                    bencher.iter(|| rust_a7f1cfe22f86c8e8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A7F1CFE22F86C8E8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a7f1cfe22f86c8e8(regime);
                    bencher.iter(|| reference_a7f1cfe22f86c8e8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_AA3E9591BFA4175A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_aa3e9591bfa4175a(regime);
                    bencher.iter(|| rust_aa3e9591bfa4175a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_AA3E9591BFA4175A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_aa3e9591bfa4175a(regime);
                    bencher.iter(|| reference_aa3e9591bfa4175a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B146E9EE89895781.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b146e9ee89895781(regime);
                    bencher.iter(|| rust_b146e9ee89895781(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B146E9EE89895781.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b146e9ee89895781(regime);
                    bencher.iter(|| reference_b146e9ee89895781(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B856BD736827A0B7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b856bd736827a0b7(regime);
                    bencher.iter(|| rust_b856bd736827a0b7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B856BD736827A0B7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b856bd736827a0b7(regime);
                    bencher.iter(|| reference_b856bd736827a0b7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C6AD01FE973A8360.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c6ad01fe973a8360(regime);
                    bencher.iter(|| rust_c6ad01fe973a8360(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C6AD01FE973A8360.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c6ad01fe973a8360(regime);
                    bencher.iter(|| reference_c6ad01fe973a8360(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CADBF1EEFD3C7B16.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_cadbf1eefd3c7b16(regime);
                    bencher.iter(|| rust_cadbf1eefd3c7b16(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CADBF1EEFD3C7B16.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_cadbf1eefd3c7b16(regime);
                    bencher.iter(|| reference_cadbf1eefd3c7b16(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CE7AADF7BAB5E574.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ce7aadf7bab5e574(regime);
                    bencher.iter(|| rust_ce7aadf7bab5e574(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CE7AADF7BAB5E574.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ce7aadf7bab5e574(regime);
                    bencher.iter(|| reference_ce7aadf7bab5e574(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E5572CB694E55713.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e5572cb694e55713(regime);
                    bencher.iter(|| rust_e5572cb694e55713(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E5572CB694E55713.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e5572cb694e55713(regime);
                    bencher.iter(|| reference_e5572cb694e55713(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_741B7BED7ED6C702.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_741b7bed7ed6c702(regime);
                    bencher.iter(|| rust_741b7bed7ed6c702(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_741B7BED7ED6C702.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_741b7bed7ed6c702(regime);
                    bencher.iter(|| reference_741b7bed7ed6c702(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F511FE08BF409395.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f511fe08bf409395(regime);
                    bencher.iter(|| rust_f511fe08bf409395(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F511FE08BF409395.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f511fe08bf409395(regime);
                    bencher.iter(|| reference_f511fe08bf409395(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_0B2C793FAA507383.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_0b2c793faa507383(regime);
                    bencher.iter(|| native_0b2c793faa507383(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0B2C793FAA507383.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0b2c793faa507383(regime);
                    bencher.iter(|| rust_0b2c793faa507383(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0B2C793FAA507383.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0b2c793faa507383(regime);
                    bencher.iter(|| reference_0b2c793faa507383(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_3CEE4CCDF6DFA548.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_3cee4ccdf6dfa548(regime);
                    bencher.iter(|| native_3cee4ccdf6dfa548(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3CEE4CCDF6DFA548.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3cee4ccdf6dfa548(regime);
                    bencher.iter(|| rust_3cee4ccdf6dfa548(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3CEE4CCDF6DFA548.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3cee4ccdf6dfa548(regime);
                    bencher.iter(|| reference_3cee4ccdf6dfa548(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E202753ADCBB6143.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e202753adcbb6143(regime);
                    bencher.iter(|| native_e202753adcbb6143(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E202753ADCBB6143.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e202753adcbb6143(regime);
                    bencher.iter(|| rust_e202753adcbb6143(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E202753ADCBB6143.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e202753adcbb6143(regime);
                    bencher.iter(|| reference_e202753adcbb6143(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B6792D51B4A0981C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b6792d51b4a0981c(regime);
                    bencher.iter(|| native_b6792d51b4a0981c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B6792D51B4A0981C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b6792d51b4a0981c(regime);
                    bencher.iter(|| rust_b6792d51b4a0981c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B6792D51B4A0981C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b6792d51b4a0981c(regime);
                    bencher.iter(|| reference_b6792d51b4a0981c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_26F0C10C80F1B857.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_26f0c10c80f1b857(regime);
                    bencher.iter(|| native_26f0c10c80f1b857(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_26F0C10C80F1B857.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_26f0c10c80f1b857(regime);
                    bencher.iter(|| rust_26f0c10c80f1b857(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_26F0C10C80F1B857.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_26f0c10c80f1b857(regime);
                    bencher.iter(|| reference_26f0c10c80f1b857(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F39FE6750E6BE5F7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f39fe6750e6be5f7(regime);
                    bencher.iter(|| native_f39fe6750e6be5f7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F39FE6750E6BE5F7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f39fe6750e6be5f7(regime);
                    bencher.iter(|| rust_f39fe6750e6be5f7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F39FE6750E6BE5F7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f39fe6750e6be5f7(regime);
                    bencher.iter(|| reference_f39fe6750e6be5f7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F010F60EAFB59650.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f010f60eafb59650(regime);
                    bencher.iter(|| native_f010f60eafb59650(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F010F60EAFB59650.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f010f60eafb59650(regime);
                    bencher.iter(|| rust_f010f60eafb59650(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F010F60EAFB59650.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f010f60eafb59650(regime);
                    bencher.iter(|| reference_f010f60eafb59650(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_2595D0A43674ABDA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_2595d0a43674abda(regime);
                    bencher.iter(|| native_2595d0a43674abda(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2595D0A43674ABDA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2595d0a43674abda(regime);
                    bencher.iter(|| rust_2595d0a43674abda(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2595D0A43674ABDA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2595d0a43674abda(regime);
                    bencher.iter(|| reference_2595d0a43674abda(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_79144B3D45D9DDDE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_79144b3d45d9ddde(regime);
                    bencher.iter(|| rust_79144b3d45d9ddde(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_79144B3D45D9DDDE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_79144b3d45d9ddde(regime);
                    bencher.iter(|| reference_79144b3d45d9ddde(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1489890D342465C0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1489890d342465c0(regime);
                    bencher.iter(|| rust_1489890d342465c0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1489890D342465C0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1489890d342465c0(regime);
                    bencher.iter(|| reference_1489890d342465c0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_57FEACC975076B8C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_57feacc975076b8c(regime);
                    bencher.iter(|| rust_57feacc975076b8c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_57FEACC975076B8C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_57feacc975076b8c(regime);
                    bencher.iter(|| reference_57feacc975076b8c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_85844A0D3D87E791.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_85844a0d3d87e791(regime);
                    bencher.iter(|| rust_85844a0d3d87e791(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_85844A0D3D87E791.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_85844a0d3d87e791(regime);
                    bencher.iter(|| reference_85844a0d3d87e791(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4BB445CDF5819BCE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4bb445cdf5819bce(regime);
                    bencher.iter(|| rust_4bb445cdf5819bce(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4BB445CDF5819BCE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4bb445cdf5819bce(regime);
                    bencher.iter(|| reference_4bb445cdf5819bce(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C92ADD21D2FAA55A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c92add21d2faa55a(regime);
                    bencher.iter(|| rust_c92add21d2faa55a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C92ADD21D2FAA55A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c92add21d2faa55a(regime);
                    bencher.iter(|| reference_c92add21d2faa55a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_16F081224268C116.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_16f081224268c116(regime);
                    bencher.iter(|| rust_16f081224268c116(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_16F081224268C116.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_16f081224268c116(regime);
                    bencher.iter(|| reference_16f081224268c116(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_724B936755B750ED.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_724b936755b750ed(regime);
                    bencher.iter(|| rust_724b936755b750ed(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_724B936755B750ED.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_724b936755b750ed(regime);
                    bencher.iter(|| reference_724b936755b750ed(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DBA5E679F18CA06B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_dba5e679f18ca06b(regime);
                    bencher.iter(|| rust_dba5e679f18ca06b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DBA5E679F18CA06B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_dba5e679f18ca06b(regime);
                    bencher.iter(|| reference_dba5e679f18ca06b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_65573102BC9A9F92.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_65573102bc9a9f92(regime);
                    bencher.iter(|| rust_65573102bc9a9f92(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_65573102BC9A9F92.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_65573102bc9a9f92(regime);
                    bencher.iter(|| reference_65573102bc9a9f92(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_992FC1F74DDA8746.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_992fc1f74dda8746(regime);
                    bencher.iter(|| rust_992fc1f74dda8746(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_992FC1F74DDA8746.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_992fc1f74dda8746(regime);
                    bencher.iter(|| reference_992fc1f74dda8746(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [RUST_47C83ED04D971FFD , REFERENCE_47C83ED04D971FFD , RUST_5835E4FA375E8200 , REFERENCE_5835E4FA375E8200 , RUST_69CB773BB9839457 , REFERENCE_69CB773BB9839457 , RUST_A7F1CFE22F86C8E8 , REFERENCE_A7F1CFE22F86C8E8 , RUST_AA3E9591BFA4175A , REFERENCE_AA3E9591BFA4175A , RUST_B146E9EE89895781 , REFERENCE_B146E9EE89895781 , RUST_B856BD736827A0B7 , REFERENCE_B856BD736827A0B7 , RUST_C6AD01FE973A8360 , REFERENCE_C6AD01FE973A8360 , RUST_CADBF1EEFD3C7B16 , REFERENCE_CADBF1EEFD3C7B16 , RUST_CE7AADF7BAB5E574 , REFERENCE_CE7AADF7BAB5E574 , RUST_E5572CB694E55713 , REFERENCE_E5572CB694E55713 , RUST_741B7BED7ED6C702 , REFERENCE_741B7BED7ED6C702 , RUST_F511FE08BF409395 , REFERENCE_F511FE08BF409395 , NATIVE_0B2C793FAA507383 , RUST_0B2C793FAA507383 , REFERENCE_0B2C793FAA507383 , NATIVE_3CEE4CCDF6DFA548 , RUST_3CEE4CCDF6DFA548 , REFERENCE_3CEE4CCDF6DFA548 , NATIVE_E202753ADCBB6143 , RUST_E202753ADCBB6143 , REFERENCE_E202753ADCBB6143 , NATIVE_B6792D51B4A0981C , RUST_B6792D51B4A0981C , REFERENCE_B6792D51B4A0981C , NATIVE_26F0C10C80F1B857 , RUST_26F0C10C80F1B857 , REFERENCE_26F0C10C80F1B857 , NATIVE_F39FE6750E6BE5F7 , RUST_F39FE6750E6BE5F7 , REFERENCE_F39FE6750E6BE5F7 , NATIVE_F010F60EAFB59650 , RUST_F010F60EAFB59650 , REFERENCE_F010F60EAFB59650 , NATIVE_2595D0A43674ABDA , RUST_2595D0A43674ABDA , REFERENCE_2595D0A43674ABDA , RUST_79144B3D45D9DDDE , REFERENCE_79144B3D45D9DDDE , RUST_1489890D342465C0 , REFERENCE_1489890D342465C0 , RUST_57FEACC975076B8C , REFERENCE_57FEACC975076B8C , RUST_85844A0D3D87E791 , REFERENCE_85844A0D3D87E791 , RUST_4BB445CDF5819BCE , REFERENCE_4BB445CDF5819BCE , RUST_C92ADD21D2FAA55A , REFERENCE_C92ADD21D2FAA55A , RUST_16F081224268C116 , REFERENCE_16F081224268C116 , RUST_724B936755B750ED , REFERENCE_724B936755B750ED , RUST_DBA5E679F18CA06B , REFERENCE_DBA5E679F18CA06B , RUST_65573102BC9A9F92 , REFERENCE_65573102BC9A9F92 , RUST_992FC1F74DDA8746 , REFERENCE_992FC1F74DDA8746] , } , } ,);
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
