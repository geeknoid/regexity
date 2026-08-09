//! Count workloads for related pcre expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_pcre_alternation_unicode_008";
regexity::regex!(
    Native0,
    "arcgis-(collector|aurora)/(\\d+)\\.(\\d+)\\.(\\d+)",
    dialect = Pcre
);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(
    Rust0,
    "arcgis-(collector|aurora)/(\\d+)\\.(\\d+)\\.(\\d+)",
    dialect = Rust
);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(Native1, " (Silk|Kindle)/(\\d+)\\.", dialect = Pcre);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, " (Silk|Kindle)/(\\d+)\\.", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(
    Native2,
    "\\[(FBAN/MessengerForiOS|FB_IAB/MESSENGER);FBAV/(\\d+)(?:\\.(\\d+)(?:\\.(\\d+)(?:\\.(\\d+)|)|)|)",
    dialect = Pcre
);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(
    Rust2,
    "\\[(FBAN/MessengerForiOS|FB_IAB/MESSENGER);FBAV/(\\d+)(?:\\.(\\d+)(?:\\.(\\d+)(?:\\.(\\d+)|)|)|)",
    dialect = Rust
);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(
    Native3,
    "POST \\/(aspnet_client|owa)\\/[^\\n]{100,600} (antSword\\/v2\\.1|Googlebot\\/2\\.1\\+\\(\\+http:\\/\\/www\\.googlebot\\.com\\/bot\\.html\\)|Mozilla\\/5\\.0\\+\\(compatible;\\+Baiduspider\\/2\\.0;\\+\\+http:\\/\\/www\\.baidu\\.com\\/search\\/spider\\.html\\))[^\\n]{200,600} (200|301|302) ",
    dialect = Pcre
);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(
    Rust3,
    "POST \\/(aspnet_client|owa)\\/[^\\n]{100,600} (antSword\\/v2\\.1|Googlebot\\/2\\.1\\+\\(\\+http:\\/\\/www\\.googlebot\\.com\\/bot\\.html\\)|Mozilla\\/5\\.0\\+\\(compatible;\\+Baiduspider\\/2\\.0;\\+\\+http:\\/\\/www\\.baidu\\.com\\/search\\/spider\\.html\\))[^\\n]{200,600} (200|301|302) ",
    dialect = Rust
);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(
    Native4,
    "<(%|script|msxsl:script).{0,60}language=\"?(vb|jscript|c#)",
    dialect = Pcre
);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(
    Rust4,
    "<(%|script|msxsl:script).{0,60}language=\"?(vb|jscript|c#)",
    dialect = Rust
);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(Native5, "import Ts(Hi|Low|Base)[^:alpha:]", dialect = Pcre);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Rust5, "import Ts(Hi|Low|Base)[^:alpha:]", dialect = Rust);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(
    Native6,
    "qh(safetray|watchdog|activedefense).exe",
    dialect = Pcre
);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(
    Rust6,
    "qh(safetray|watchdog|activedefense).exe",
    dialect = Rust
);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(Native7, "360(tray|sd|rp).exe", dialect = Pcre);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Rust7, "360(tray|sd|rp).exe", dialect = Rust);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(Native8, "ui(WatchDog|seagnt|winmgr).exe", dialect = Pcre);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Rust8, "ui(WatchDog|seagnt|winmgr).exe", dialect = Rust);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(Native9, "ay(agent|rtsrv|updsrv).aye", dialect = Pcre);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Rust9, "ay(agent|rtsrv|updsrv).aye", dialect = Rust);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(Native10, "taskm(an|gr|on).exe", dialect = Pcre);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Rust10, "taskm(an|gr|on).exe", dialect = Rust);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(
    Native11,
    "@\\[(attribute|tag|galaxymatrix)]\\([^)]*\\)",
    dialect = Pcre
);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(
    Rust11,
    "@\\[(attribute|tag|galaxymatrix)]\\([^)]*\\)",
    dialect = Rust
);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(
    Native12,
    "\\$_(GET|POST|REQUEST)\\[\"\\w\"\\]",
    dialect = Pcre
);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(
    Rust12,
    "\\$_(GET|POST|REQUEST)\\[\"\\w\"\\]",
    dialect = Rust
);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(
    Native13,
    "ArcGISRuntime-(Android|iOS|NET|Qt)/(\\d+)\\.(\\d+)(?:\\.(\\d+)|)",
    dialect = Pcre
);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(
    Rust13,
    "ArcGISRuntime-(Android|iOS|NET|Qt)/(\\d+)\\.(\\d+)(?:\\.(\\d+)|)",
    dialect = Rust
);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(
    Native14,
    "POST \\/(ecp\\/y\\.js|ecp\\/main\\.css|ecp\\/default\\.flt|ecp\\/auth\\/w\\.js|owa\\/auth\\/w\\.js)[^\\n]{100,600} (200|301|302) ",
    dialect = Pcre
);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(
    Rust14,
    "POST \\/(ecp\\/y\\.js|ecp\\/main\\.css|ecp\\/default\\.flt|ecp\\/auth\\/w\\.js|owa\\/auth\\/w\\.js)[^\\n]{100,600} (200|301|302) ",
    dialect = Rust
);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(
    Native15,
    "ROOT\\\\(CIMV2|AccessLogging|ADFS|aspnet|Cli|Hardware|interop|InventoryLogging|Microsoft.{10}|Policy|RSOP|SECURITY|ServiceModel|snmpStandardCimv2|subscription|virtualization|WebAdministration|WMI)",
    dialect = Pcre
);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(
    Rust15,
    "ROOT\\\\(CIMV2|AccessLogging|ADFS|aspnet|Cli|Hardware|interop|InventoryLogging|Microsoft.{10}|Policy|RSOP|SECURITY|ServiceModel|snmpStandardCimv2|subscription|virtualization|WebAdministration|WMI)",
    dialect = Rust
);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(
    Native16,
    "av(gui|guard|center|gtray|gidsagent|gwdsvc|grsa|gcsrva|gcsrvx).exe",
    dialect = Pcre
);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(
    Rust16,
    "av(gui|guard|center|gtray|gidsagent|gwdsvc|grsa|gcsrva|gcsrvx).exe",
    dialect = Rust
);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(
    Native17,
    "<(a|body|head|html|img|plaintext|pre|script|table|title)[\\s>]",
    dialect = Pcre
);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(
    Rust17,
    "<(a|body|head|html|img|plaintext|pre|script|table|title)[\\s>]",
    dialect = Rust
);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(
    Native18,
    "Android[\\- ][\\d]+\\.[\\d]+\\-update1; [A-Za-z]{2}\\-[A-Za-z]{0,2} {0,2}; {0,2}(.{1,200}?)( Build[/ ]|\\))",
    dialect = Pcre
);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(
    Rust18,
    "Android[\\- ][\\d]+\\.[\\d]+\\-update1; [A-Za-z]{2}\\-[A-Za-z]{0,2} {0,2}; {0,2}(.{1,200}?)( Build[/ ]|\\))",
    dialect = Rust
);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(
    Native19,
    "Android[\\- ][\\d]+\\.[\\d]+; [A-Za-z]{2}\\-[A-Za-z]{0,2}; WOWMobile (.{1,200})( Build[/ ]|\\))",
    dialect = Pcre
);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(
    Rust19,
    "Android[\\- ][\\d]+\\.[\\d]+; [A-Za-z]{2}\\-[A-Za-z]{0,2}; WOWMobile (.{1,200})( Build[/ ]|\\))",
    dialect = Rust
);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(
    Native20,
    "Android[\\- ][\\d]+(?:\\.[\\d]+)(?:\\.[\\d]+|); {0,2}[A-Za-z]{2}[_\\-][A-Za-z]{0,2}\\-? {0,2}; {0,2}(.{1,200}?)( Build[/ ]|\\))",
    dialect = Pcre
);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(
    Rust20,
    "Android[\\- ][\\d]+(?:\\.[\\d]+)(?:\\.[\\d]+|); {0,2}[A-Za-z]{2}[_\\-][A-Za-z]{0,2}\\-? {0,2}; {0,2}(.{1,200}?)( Build[/ ]|\\))",
    dialect = Rust
);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(
    Native21,
    "Android[\\- ][\\d]+(?:\\.[\\d]+)(?:\\.[\\d]+|); {0,2}[a-z]{0,2}[_\\-]?[A-Za-z]{0,2};?( Build[/ ]|\\))",
    dialect = Pcre
);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(
    Rust21,
    "Android[\\- ][\\d]+(?:\\.[\\d]+)(?:\\.[\\d]+|); {0,2}[a-z]{0,2}[_\\-]?[A-Za-z]{0,2};?( Build[/ ]|\\))",
    dialect = Rust
);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(
    Native22,
    "Android[\\- ][\\d]+(?:\\.[\\d]+)(?:\\.[\\d]+|); {0,2}[A-Za-z]{0,2}\\- {0,2}; {0,2}(.{1,200}?)( Build[/ ]|\\))",
    dialect = Pcre
);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(
    Rust22,
    "Android[\\- ][\\d]+(?:\\.[\\d]+)(?:\\.[\\d]+|); {0,2}[A-Za-z]{0,2}\\- {0,2}; {0,2}(.{1,200}?)( Build[/ ]|\\))",
    dialect = Rust
);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(
    Native23,
    "Android[\\- ][\\d]+(?:\\.[\\d]+)(?:\\.[\\d]+|); {0,3}\\-?[A-Za-z]{2}; {0,2}(.{1,50}?)( Build[/ ]|\\))",
    dialect = Pcre
);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(
    Rust23,
    "Android[\\- ][\\d]+(?:\\.[\\d]+)(?:\\.[\\d]+|); {0,3}\\-?[A-Za-z]{2}; {0,2}(.{1,50}?)( Build[/ ]|\\))",
    dialect = Rust
);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(
    Native24,
    "Android [34].{0,200}; {0,2}(A100|A101|A110|A200|A210|A211|A500|A501|A510|A511|A700(?: Lite| 3G|)|A701|B1-A71|A1-\\d{3}|B1-\\d{3}|V360|V370|W500|W500P|W501|W501P|W510|W511|W700|Slider SL101|DA22[^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
    dialect = Pcre
);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(
    Rust24,
    "Android [34].{0,200}; {0,2}(A100|A101|A110|A200|A210|A211|A500|A501|A510|A511|A700(?: Lite| 3G|)|A701|B1-A71|A1-\\d{3}|B1-\\d{3}|V360|V370|W500|W500P|W501|W501P|W510|W511|W700|Slider SL101|DA22[^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
    dialect = Rust
);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(
    Native25,
    "process\\.mainModule\\.require\\([\"']child_process[\"']\\).{5,40}\\([\"'](whoami|powershell|\\/bin\\/sh|\\/bin\\/bash|wget|curl|cat \\/etc\\/passwd|uname|id[\"'])",
    dialect = Pcre
);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(
    Rust25,
    "process\\.mainModule\\.require\\([\"']child_process[\"']\\).{5,40}\\([\"'](whoami|powershell|\\/bin\\/sh|\\/bin\\/bash|wget|curl|cat \\/etc\\/passwd|uname|id[\"'])",
    dialect = Rust
);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(
    Native26,
    "LOGS\\.\\S+?-(ham|nonspam|spam)-([^\\.]+)\\.([^\\.]+)\\.log",
    dialect = Pcre
);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(
    Rust26,
    "LOGS\\.\\S+?-(ham|nonspam|spam)-([^\\.]+)\\.([^\\.]+)\\.log",
    dialect = Rust
);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(
    Native27,
    "Android \\d+?(?:\\.\\d+|)(?:\\.\\d+|); ([^;]{1,100}?)(?: Build|\\))",
    dialect = Pcre
);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(
    Rust27,
    "Android \\d+?(?:\\.\\d+|)(?:\\.\\d+|); ([^;]{1,100}?)(?: Build|\\))",
    dialect = Rust
);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(
    Native28,
    "Android \\d+?(?:\\.\\d+|)(?:\\.\\d+|); ([^;]{1,100}?)(?: Build|\\) AppleWebKit).{1,200}? Safari",
    dialect = Pcre
);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(
    Rust28,
    "Android \\d+?(?:\\.\\d+|)(?:\\.\\d+|); ([^;]{1,100}?)(?: Build|\\) AppleWebKit).{1,200}? Safari",
    dialect = Rust
);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(
    Native29,
    "Android \\d+?(?:\\.\\d+|)(?:\\.\\d+|); ([^;]{1,100}?)(?: Build|\\) AppleWebKit).{1,200}? Mobile Safari",
    dialect = Pcre
);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(
    Rust29,
    "Android \\d+?(?:\\.\\d+|)(?:\\.\\d+|); ([^;]{1,100}?)(?: Build|\\) AppleWebKit).{1,200}? Mobile Safari",
    dialect = Rust
);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(
    Native30,
    "__PARAMETERS\\x00\\x00[^\\x00]+?(?:cmd|powershell)[^\\x00]+?http:\\/\\/",
    dialect = Pcre
);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(
    Rust30,
    "__PARAMETERS\\x00\\x00[^\\x00]+?(?:cmd|powershell)[^\\x00]+?http:\\/\\/",
    dialect = Rust
);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(
    Native31,
    "<esi\\:include\\s+(.*?)\\s*(?:/|</esi\\:include)>",
    dialect = Pcre
);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(
    Rust31,
    "<esi\\:include\\s+(.*?)\\s*(?:/|</esi\\:include)>",
    dialect = Rust
);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 13076usize,
        id: "a9b920f7b89c3510",
        pattern: "arcgis-(collector|aurora)/(\\d+)\\.(\\d+)\\.(\\d+)",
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
        index: 122usize,
        id: "79b835956307f1f9",
        pattern: " (Silk|Kindle)/(\\d+)\\.",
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
        index: 7335usize,
        id: "6bec3bfd62102728",
        pattern: "\\[(FBAN/MessengerForiOS|FB_IAB/MESSENGER);FBAV/(\\d+)(?:\\.(\\d+)(?:\\.(\\d+)(?:\\.(\\d+)|)|)|)",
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
        index: 5059usize,
        id: "0eca7a19253487bd",
        pattern: "POST \\/(aspnet_client|owa)\\/[^\\n]{100,600} (antSword\\/v2\\.1|Googlebot\\/2\\.1\\+\\(\\+http:\\/\\/www\\.googlebot\\.com\\/bot\\.html\\)|Mozilla\\/5\\.0\\+\\(compatible;\\+Baiduspider\\/2\\.0;\\+\\+http:\\/\\/www\\.baidu\\.com\\/search\\/spider\\.html\\))[^\\n]{200,600} (200|301|302) ",
        engine: "YARA regex",
        url: "https://github.com/Neo23x0/signature-base/blob/e737ebd96c27a52ee99485d4d3e02e9c256d1d3a/yara/apt_hafnium_log_sigs.yar",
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
        index: 4238usize,
        id: "da7aa5a2970270f2",
        pattern: "<(%|script|msxsl:script).{0,60}language=\"?(vb|jscript|c#)",
        engine: "YARA regex",
        url: "https://github.com/Neo23x0/signature-base/blob/e737ebd96c27a52ee99485d4d3e02e9c256d1d3a/yara/gen_webshells.yar",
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
        index: 13465usize,
        id: "e0085a51dbd97568",
        pattern: "import Ts(Hi|Low|Base)[^:alpha:]",
        engine: "YARA regex",
        url: "https://github.com/Yara-Rules/rules/blob/0f93570194a80d2f2032869055808b0ddcdfb360/malware/MALW_TRITON_ICS_FRAMEWORK.yar",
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
        index: 13676usize,
        id: "14fe613c8e33c073",
        pattern: "qh(safetray|watchdog|activedefense).exe",
        engine: "YARA regex",
        url: "https://github.com/Yara-Rules/rules/blob/0f93570194a80d2f2032869055808b0ddcdfb360/utils/suspicious_strings.yar",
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
        index: 3702usize,
        id: "3fd01cb0f8ff90f0",
        pattern: "360(tray|sd|rp).exe",
        engine: "YARA regex",
        url: "https://github.com/Yara-Rules/rules/blob/0f93570194a80d2f2032869055808b0ddcdfb360/utils/suspicious_strings.yar",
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
        index: 13833usize,
        id: "66181a79f3a61afd",
        pattern: "ui(WatchDog|seagnt|winmgr).exe",
        engine: "YARA regex",
        url: "https://github.com/Yara-Rules/rules/blob/0f93570194a80d2f2032869055808b0ddcdfb360/utils/suspicious_strings.yar",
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
        index: 13096usize,
        id: "984d50bd297f6469",
        pattern: "ay(agent|rtsrv|updsrv).aye",
        engine: "YARA regex",
        url: "https://github.com/Yara-Rules/rules/blob/0f93570194a80d2f2032869055808b0ddcdfb360/utils/suspicious_strings.yar",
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
        index: 13800usize,
        id: "e1af6c0baf7b8e31",
        pattern: "taskm(an|gr|on).exe",
        engine: "YARA regex",
        url: "https://github.com/Yara-Rules/rules/blob/0f93570194a80d2f2032869055808b0ddcdfb360/utils/suspicious_strings.yar",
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
        index: 4556usize,
        id: "cef24a1c309c831f",
        pattern: "@\\[(attribute|tag|galaxymatrix)]\\([^)]*\\)",
        engine: "PHP PCRE2",
        url: "https://github.com/MISP/MISP/blob/843b67445060e4da71ebf75cc4a9646c301f749d/app/Model/EventReport.php",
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
        index: 6322usize,
        id: "8843ddde2b6b6951",
        pattern: "\\$_(GET|POST|REQUEST)\\[\"\\w\"\\]",
        engine: "YARA regex",
        url: "https://github.com/Neo23x0/signature-base/blob/e737ebd96c27a52ee99485d4d3e02e9c256d1d3a/yara/gen_webshells.yar",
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
        index: 4633usize,
        id: "9eaa30a5c5915e4b",
        pattern: "ArcGISRuntime-(Android|iOS|NET|Qt)/(\\d+)\\.(\\d+)(?:\\.(\\d+)|)",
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
        index: 5060usize,
        id: "6fb41c560b308ce9",
        pattern: "POST \\/(ecp\\/y\\.js|ecp\\/main\\.css|ecp\\/default\\.flt|ecp\\/auth\\/w\\.js|owa\\/auth\\/w\\.js)[^\\n]{100,600} (200|301|302) ",
        engine: "YARA regex",
        url: "https://github.com/Neo23x0/signature-base/blob/e737ebd96c27a52ee99485d4d3e02e9c256d1d3a/yara/apt_hafnium_log_sigs.yar",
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
        index: 5107usize,
        id: "4e6cdde4e836d77b",
        pattern: "ROOT\\\\(CIMV2|AccessLogging|ADFS|aspnet|Cli|Hardware|interop|InventoryLogging|Microsoft.{10}|Policy|RSOP|SECURITY|ServiceModel|snmpStandardCimv2|subscription|virtualization|WebAdministration|WMI)",
        engine: "YARA regex",
        url: "https://github.com/Yara-Rules/rules/blob/0f93570194a80d2f2032869055808b0ddcdfb360/utils/suspicious_strings.yar",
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
        index: 13094usize,
        id: "92b78bb6c6aac1b5",
        pattern: "av(gui|guard|center|gtray|gidsagent|gwdsvc|grsa|gcsrva|gcsrvx).exe",
        engine: "YARA regex",
        url: "https://github.com/Yara-Rules/rules/blob/0f93570194a80d2f2032869055808b0ddcdfb360/utils/suspicious_strings.yar",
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
        index: 4266usize,
        id: "a03ca82b355670ff",
        pattern: "<(a|body|head|html|img|plaintext|pre|script|table|title)[\\s>]",
        engine: "PHP PCRE2",
        url: "https://github.com/bcit-ci/CodeIgniter/blob/3658d731eaabe6117298a105ffb5b9dd59e190ce/system/libraries/Upload.php",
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
        index: 4619usize,
        id: "9cca3bc3837c83db",
        pattern: "Android[\\- ][\\d]+\\.[\\d]+\\-update1; [A-Za-z]{2}\\-[A-Za-z]{0,2} {0,2}; {0,2}(.{1,200}?)( Build[/ ]|\\))",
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
        index: 4618usize,
        id: "8340b8f1aa8fe248",
        pattern: "Android[\\- ][\\d]+\\.[\\d]+; [A-Za-z]{2}\\-[A-Za-z]{0,2}; WOWMobile (.{1,200})( Build[/ ]|\\))",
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
        index: 4615usize,
        id: "e1138dc2e73398b6",
        pattern: "Android[\\- ][\\d]+(?:\\.[\\d]+)(?:\\.[\\d]+|); {0,2}[A-Za-z]{2}[_\\-][A-Za-z]{0,2}\\-? {0,2}; {0,2}(.{1,200}?)( Build[/ ]|\\))",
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
        index: 4616usize,
        id: "5ced2029c4fd9501",
        pattern: "Android[\\- ][\\d]+(?:\\.[\\d]+)(?:\\.[\\d]+|); {0,2}[a-z]{0,2}[_\\-]?[A-Za-z]{0,2};?( Build[/ ]|\\))",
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
        index: 4614usize,
        id: "43f7e7d026a06855",
        pattern: "Android[\\- ][\\d]+(?:\\.[\\d]+)(?:\\.[\\d]+|); {0,2}[A-Za-z]{0,2}\\- {0,2}; {0,2}(.{1,200}?)( Build[/ ]|\\))",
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
        index: 4617usize,
        id: "dfdba8c005da09b8",
        pattern: "Android[\\- ][\\d]+(?:\\.[\\d]+)(?:\\.[\\d]+|); {0,3}\\-?[A-Za-z]{2}; {0,2}(.{1,50}?)( Build[/ ]|\\))",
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
        index: 4609usize,
        id: "5eafe8ef31d6fb25",
        pattern: "Android [34].{0,200}; {0,2}(A100|A101|A110|A200|A210|A211|A500|A501|A510|A511|A700(?: Lite| 3G|)|A701|B1-A71|A1-\\d{3}|B1-\\d{3}|V360|V370|W500|W500P|W501|W501P|W510|W511|W700|Slider SL101|DA22[^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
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
        index: 13664usize,
        id: "72d42882e10f2d74",
        pattern: "process\\.mainModule\\.require\\([\"']child_process[\"']\\).{5,40}\\([\"'](whoami|powershell|\\/bin\\/sh|\\/bin\\/bash|wget|curl|cat \\/etc\\/passwd|uname|id[\"'])",
        engine: "YARA regex",
        url: "https://github.com/Neo23x0/signature-base/blob/e737ebd96c27a52ee99485d4d3e02e9c256d1d3a/yara/react_pocs_indicators_dec25.yar",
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
        index: 4931usize,
        id: "190afc76969114ad",
        pattern: "LOGS\\.\\S+?-(ham|nonspam|spam)-([^\\.]+)\\.([^\\.]+)\\.log",
        engine: "Perl Regexp",
        url: "https://github.com/apache/spamassassin/blob/1b0e6cbed712745b9f564d71e0a2771e2d988a3b/masses/logs-to-corpus-report",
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
        index: 4613usize,
        id: "34b447a171461ec7",
        pattern: "Android \\d+?(?:\\.\\d+|)(?:\\.\\d+|); ([^;]{1,100}?)(?: Build|\\))",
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
        index: 4612usize,
        id: "1ae87df75156fe99",
        pattern: "Android \\d+?(?:\\.\\d+|)(?:\\.\\d+|); ([^;]{1,100}?)(?: Build|\\) AppleWebKit).{1,200}? Safari",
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
        index: 4611usize,
        id: "36f06c90af078f79",
        pattern: "Android \\d+?(?:\\.\\d+|)(?:\\.\\d+|); ([^;]{1,100}?)(?: Build|\\) AppleWebKit).{1,200}? Mobile Safari",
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
        index: 13000usize,
        id: "13b6bfc7b7c2c7ec",
        pattern: "__PARAMETERS\\x00\\x00[^\\x00]+?(?:cmd|powershell)[^\\x00]+?http:\\/\\/",
        engine: "Suricata PCRE",
        url: "https://github.com/ptresearch/AttackDetection/blob/c97fab325bba4baaf7a80d1c2e398ffe7161a163/wannamine/wannamine.rules",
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
        index: 4389usize,
        id: "9b00550d53f3e256",
        pattern: "<esi\\:include\\s+(.*?)\\s*(?:/|</esi\\:include)>",
        engine: "PHP PCRE2",
        url: "https://github.com/symfony/symfony/blob/93fcc92c8bf9b9e444da19e2e24d801d39634bde/src/Symfony/Component/HttpKernel/HttpCache/Esi.php",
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
    fn setup_native_a9b920f7b89c3510(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A9B920F7B89C3510,
        GROUP_NAME,
        "count_pcre_arcgis_collector_aurora_d_a9b920f7b89c3510"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a9b920f7b89c3510)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a9b920f7b89c3510)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a9b920f7b89c3510)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a9b920f7b89c3510)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a9b920f7b89c3510)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a9b920f7b89c3510)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a9b920f7b89c3510)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a9b920f7b89c3510)]
    #[bench::space_run(args = (8usize), setup = setup_native_a9b920f7b89c3510)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a9b920f7b89c3510)]
    #[bench::alternating(args = (10usize), setup = setup_native_a9b920f7b89c3510)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a9b920f7b89c3510)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a9b920f7b89c3510)]
    fn native_a9b920f7b89c3510(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a9b920f7b89c3510"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a9b920f7b89c3510(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A9B920F7B89C3510,
        GROUP_NAME,
        "count_rust_arcgis_collector_aurora_d_a9b920f7b89c3510"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a9b920f7b89c3510)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a9b920f7b89c3510)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a9b920f7b89c3510)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a9b920f7b89c3510)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a9b920f7b89c3510)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a9b920f7b89c3510)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a9b920f7b89c3510)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a9b920f7b89c3510)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a9b920f7b89c3510)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a9b920f7b89c3510)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a9b920f7b89c3510)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a9b920f7b89c3510)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a9b920f7b89c3510)]
    fn rust_a9b920f7b89c3510(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a9b920f7b89c3510"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a9b920f7b89c3510(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A9B920F7B89C3510,
        GROUP_NAME,
        "count_rust_arcgis_collector_aurora_d_a9b920f7b89c3510"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a9b920f7b89c3510)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a9b920f7b89c3510)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a9b920f7b89c3510)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a9b920f7b89c3510)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a9b920f7b89c3510)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a9b920f7b89c3510)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a9b920f7b89c3510)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a9b920f7b89c3510)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a9b920f7b89c3510)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a9b920f7b89c3510)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a9b920f7b89c3510)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a9b920f7b89c3510)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a9b920f7b89c3510)]
    fn reference_a9b920f7b89c3510(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a9b920f7b89c3510"
        );
        std::hint::black_box(result)
    }
    fn setup_native_79b835956307f1f9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_79B835956307F1F9,
        GROUP_NAME,
        "count_pcre_silk_kindle_d_79b835956307f1f9"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_79b835956307f1f9)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_79b835956307f1f9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_79b835956307f1f9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_79b835956307f1f9)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_79b835956307f1f9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_79b835956307f1f9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_79b835956307f1f9)]
    #[bench::zero_run(args = (7usize), setup = setup_native_79b835956307f1f9)]
    #[bench::space_run(args = (8usize), setup = setup_native_79b835956307f1f9)]
    #[bench::newline_run(args = (9usize), setup = setup_native_79b835956307f1f9)]
    #[bench::alternating(args = (10usize), setup = setup_native_79b835956307f1f9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_79b835956307f1f9)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_79b835956307f1f9)]
    fn native_79b835956307f1f9(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_79b835956307f1f9"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_79b835956307f1f9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_79B835956307F1F9,
        GROUP_NAME,
        "count_rust_silk_kindle_d_79b835956307f1f9"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_79b835956307f1f9)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_79b835956307f1f9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_79b835956307f1f9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_79b835956307f1f9)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_79b835956307f1f9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_79b835956307f1f9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_79b835956307f1f9)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_79b835956307f1f9)]
    #[bench::space_run(args = (8usize), setup = setup_rust_79b835956307f1f9)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_79b835956307f1f9)]
    #[bench::alternating(args = (10usize), setup = setup_rust_79b835956307f1f9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_79b835956307f1f9)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_79b835956307f1f9)]
    fn rust_79b835956307f1f9(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_79b835956307f1f9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_79b835956307f1f9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_79B835956307F1F9,
        GROUP_NAME,
        "count_rust_silk_kindle_d_79b835956307f1f9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_79b835956307f1f9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_79b835956307f1f9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_79b835956307f1f9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_79b835956307f1f9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_79b835956307f1f9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_79b835956307f1f9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_79b835956307f1f9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_79b835956307f1f9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_79b835956307f1f9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_79b835956307f1f9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_79b835956307f1f9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_79b835956307f1f9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_79b835956307f1f9)]
    fn reference_79b835956307f1f9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_79b835956307f1f9"
        );
        std::hint::black_box(result)
    }
    fn setup_native_6bec3bfd62102728(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_6BEC3BFD62102728,
        GROUP_NAME,
        "count_pcre_fban_messengerforios_fb_iab_6bec3bfd62102728"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_6bec3bfd62102728)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_6bec3bfd62102728)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_6bec3bfd62102728)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_6bec3bfd62102728)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_6bec3bfd62102728)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_6bec3bfd62102728)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_6bec3bfd62102728)]
    #[bench::zero_run(args = (7usize), setup = setup_native_6bec3bfd62102728)]
    #[bench::space_run(args = (8usize), setup = setup_native_6bec3bfd62102728)]
    #[bench::newline_run(args = (9usize), setup = setup_native_6bec3bfd62102728)]
    #[bench::alternating(args = (10usize), setup = setup_native_6bec3bfd62102728)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_6bec3bfd62102728)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_6bec3bfd62102728)]
    fn native_6bec3bfd62102728(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_6bec3bfd62102728"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6bec3bfd62102728(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6BEC3BFD62102728,
        GROUP_NAME,
        "count_rust_fban_messengerforios_fb_iab_6bec3bfd62102728"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6bec3bfd62102728)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6bec3bfd62102728)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6bec3bfd62102728)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6bec3bfd62102728)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6bec3bfd62102728)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6bec3bfd62102728)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6bec3bfd62102728)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6bec3bfd62102728)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6bec3bfd62102728)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6bec3bfd62102728)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6bec3bfd62102728)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6bec3bfd62102728)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6bec3bfd62102728)]
    fn rust_6bec3bfd62102728(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6bec3bfd62102728"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6bec3bfd62102728(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6BEC3BFD62102728,
        GROUP_NAME,
        "count_rust_fban_messengerforios_fb_iab_6bec3bfd62102728"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6bec3bfd62102728)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6bec3bfd62102728)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6bec3bfd62102728)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6bec3bfd62102728)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6bec3bfd62102728)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6bec3bfd62102728)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6bec3bfd62102728)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6bec3bfd62102728)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6bec3bfd62102728)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6bec3bfd62102728)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6bec3bfd62102728)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6bec3bfd62102728)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6bec3bfd62102728)]
    fn reference_6bec3bfd62102728(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6bec3bfd62102728"
        );
        std::hint::black_box(result)
    }
    fn setup_native_0eca7a19253487bd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_0ECA7A19253487BD,
        GROUP_NAME,
        "count_pcre_post_aspnet_client_owa_0eca7a19253487bd"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_0eca7a19253487bd)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_0eca7a19253487bd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_0eca7a19253487bd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_0eca7a19253487bd)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_0eca7a19253487bd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_0eca7a19253487bd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_0eca7a19253487bd)]
    #[bench::zero_run(args = (7usize), setup = setup_native_0eca7a19253487bd)]
    #[bench::space_run(args = (8usize), setup = setup_native_0eca7a19253487bd)]
    #[bench::newline_run(args = (9usize), setup = setup_native_0eca7a19253487bd)]
    #[bench::alternating(args = (10usize), setup = setup_native_0eca7a19253487bd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_0eca7a19253487bd)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_0eca7a19253487bd)]
    fn native_0eca7a19253487bd(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_0eca7a19253487bd"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0eca7a19253487bd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0ECA7A19253487BD,
        GROUP_NAME,
        "count_rust_post_aspnet_client_owa_0eca7a19253487bd"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0eca7a19253487bd)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0eca7a19253487bd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0eca7a19253487bd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0eca7a19253487bd)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0eca7a19253487bd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0eca7a19253487bd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0eca7a19253487bd)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0eca7a19253487bd)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0eca7a19253487bd)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0eca7a19253487bd)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0eca7a19253487bd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0eca7a19253487bd)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0eca7a19253487bd)]
    fn rust_0eca7a19253487bd(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0eca7a19253487bd"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0eca7a19253487bd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0ECA7A19253487BD,
        GROUP_NAME,
        "count_rust_post_aspnet_client_owa_0eca7a19253487bd"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0eca7a19253487bd)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0eca7a19253487bd)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0eca7a19253487bd)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0eca7a19253487bd)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0eca7a19253487bd)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0eca7a19253487bd)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0eca7a19253487bd)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0eca7a19253487bd)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0eca7a19253487bd)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0eca7a19253487bd)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0eca7a19253487bd)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0eca7a19253487bd)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0eca7a19253487bd)]
    fn reference_0eca7a19253487bd(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0eca7a19253487bd"
        );
        std::hint::black_box(result)
    }
    fn setup_native_da7aa5a2970270f2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_DA7AA5A2970270F2,
        GROUP_NAME,
        "count_pcre_script_msxsl_script_0_da7aa5a2970270f2"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_da7aa5a2970270f2)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_da7aa5a2970270f2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_da7aa5a2970270f2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_da7aa5a2970270f2)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_da7aa5a2970270f2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_da7aa5a2970270f2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_da7aa5a2970270f2)]
    #[bench::zero_run(args = (7usize), setup = setup_native_da7aa5a2970270f2)]
    #[bench::space_run(args = (8usize), setup = setup_native_da7aa5a2970270f2)]
    #[bench::newline_run(args = (9usize), setup = setup_native_da7aa5a2970270f2)]
    #[bench::alternating(args = (10usize), setup = setup_native_da7aa5a2970270f2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_da7aa5a2970270f2)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_da7aa5a2970270f2)]
    fn native_da7aa5a2970270f2(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_da7aa5a2970270f2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_da7aa5a2970270f2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_DA7AA5A2970270F2,
        GROUP_NAME,
        "count_rust_script_msxsl_script_0_da7aa5a2970270f2"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_da7aa5a2970270f2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_da7aa5a2970270f2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_da7aa5a2970270f2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_da7aa5a2970270f2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_da7aa5a2970270f2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_da7aa5a2970270f2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_da7aa5a2970270f2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_da7aa5a2970270f2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_da7aa5a2970270f2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_da7aa5a2970270f2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_da7aa5a2970270f2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_da7aa5a2970270f2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_da7aa5a2970270f2)]
    fn rust_da7aa5a2970270f2(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_da7aa5a2970270f2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_da7aa5a2970270f2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DA7AA5A2970270F2,
        GROUP_NAME,
        "count_rust_script_msxsl_script_0_da7aa5a2970270f2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_da7aa5a2970270f2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_da7aa5a2970270f2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_da7aa5a2970270f2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_da7aa5a2970270f2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_da7aa5a2970270f2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_da7aa5a2970270f2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_da7aa5a2970270f2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_da7aa5a2970270f2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_da7aa5a2970270f2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_da7aa5a2970270f2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_da7aa5a2970270f2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_da7aa5a2970270f2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_da7aa5a2970270f2)]
    fn reference_da7aa5a2970270f2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_da7aa5a2970270f2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e0085a51dbd97568(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E0085A51DBD97568,
        GROUP_NAME,
        "count_rust_import_ts_hi_low_e0085a51dbd97568"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e0085a51dbd97568)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e0085a51dbd97568)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e0085a51dbd97568)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e0085a51dbd97568)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e0085a51dbd97568)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e0085a51dbd97568)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e0085a51dbd97568)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e0085a51dbd97568)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e0085a51dbd97568)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e0085a51dbd97568)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e0085a51dbd97568)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e0085a51dbd97568)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e0085a51dbd97568)]
    fn rust_e0085a51dbd97568(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e0085a51dbd97568"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e0085a51dbd97568(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E0085A51DBD97568,
        GROUP_NAME,
        "count_rust_import_ts_hi_low_e0085a51dbd97568"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e0085a51dbd97568)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e0085a51dbd97568)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e0085a51dbd97568)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e0085a51dbd97568)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e0085a51dbd97568)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e0085a51dbd97568)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e0085a51dbd97568)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e0085a51dbd97568)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e0085a51dbd97568)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e0085a51dbd97568)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e0085a51dbd97568)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e0085a51dbd97568)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e0085a51dbd97568)]
    fn reference_e0085a51dbd97568(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e0085a51dbd97568"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_14fe613c8e33c073(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_14FE613C8E33C073,
        GROUP_NAME,
        "count_rust_qh_safetray_watchdog_actived_14fe613c8e33c073"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_14fe613c8e33c073)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_14fe613c8e33c073)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_14fe613c8e33c073)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_14fe613c8e33c073)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_14fe613c8e33c073)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_14fe613c8e33c073)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_14fe613c8e33c073)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_14fe613c8e33c073)]
    #[bench::space_run(args = (8usize), setup = setup_rust_14fe613c8e33c073)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_14fe613c8e33c073)]
    #[bench::alternating(args = (10usize), setup = setup_rust_14fe613c8e33c073)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_14fe613c8e33c073)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_14fe613c8e33c073)]
    fn rust_14fe613c8e33c073(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_14fe613c8e33c073"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_14fe613c8e33c073(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_14FE613C8E33C073,
        GROUP_NAME,
        "count_rust_qh_safetray_watchdog_actived_14fe613c8e33c073"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_14fe613c8e33c073)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_14fe613c8e33c073)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_14fe613c8e33c073)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_14fe613c8e33c073)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_14fe613c8e33c073)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_14fe613c8e33c073)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_14fe613c8e33c073)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_14fe613c8e33c073)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_14fe613c8e33c073)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_14fe613c8e33c073)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_14fe613c8e33c073)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_14fe613c8e33c073)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_14fe613c8e33c073)]
    fn reference_14fe613c8e33c073(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_14fe613c8e33c073"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3fd01cb0f8ff90f0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3FD01CB0F8FF90F0,
        GROUP_NAME,
        "count_rust_360_tray_sd_rp_3fd01cb0f8ff90f0"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3fd01cb0f8ff90f0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3fd01cb0f8ff90f0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3fd01cb0f8ff90f0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3fd01cb0f8ff90f0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3fd01cb0f8ff90f0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3fd01cb0f8ff90f0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3fd01cb0f8ff90f0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3fd01cb0f8ff90f0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3fd01cb0f8ff90f0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3fd01cb0f8ff90f0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3fd01cb0f8ff90f0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3fd01cb0f8ff90f0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3fd01cb0f8ff90f0)]
    fn rust_3fd01cb0f8ff90f0(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3fd01cb0f8ff90f0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3fd01cb0f8ff90f0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3FD01CB0F8FF90F0,
        GROUP_NAME,
        "count_rust_360_tray_sd_rp_3fd01cb0f8ff90f0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3fd01cb0f8ff90f0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3fd01cb0f8ff90f0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3fd01cb0f8ff90f0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3fd01cb0f8ff90f0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3fd01cb0f8ff90f0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3fd01cb0f8ff90f0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3fd01cb0f8ff90f0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3fd01cb0f8ff90f0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3fd01cb0f8ff90f0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3fd01cb0f8ff90f0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3fd01cb0f8ff90f0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3fd01cb0f8ff90f0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3fd01cb0f8ff90f0)]
    fn reference_3fd01cb0f8ff90f0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3fd01cb0f8ff90f0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_66181a79f3a61afd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_66181A79F3A61AFD,
        GROUP_NAME,
        "count_rust_ui_watchdog_seagnt_winmgr_66181a79f3a61afd"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_66181a79f3a61afd)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_66181a79f3a61afd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_66181a79f3a61afd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_66181a79f3a61afd)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_66181a79f3a61afd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_66181a79f3a61afd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_66181a79f3a61afd)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_66181a79f3a61afd)]
    #[bench::space_run(args = (8usize), setup = setup_rust_66181a79f3a61afd)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_66181a79f3a61afd)]
    #[bench::alternating(args = (10usize), setup = setup_rust_66181a79f3a61afd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_66181a79f3a61afd)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_66181a79f3a61afd)]
    fn rust_66181a79f3a61afd(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_66181a79f3a61afd"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_66181a79f3a61afd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_66181A79F3A61AFD,
        GROUP_NAME,
        "count_rust_ui_watchdog_seagnt_winmgr_66181a79f3a61afd"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_66181a79f3a61afd)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_66181a79f3a61afd)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_66181a79f3a61afd)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_66181a79f3a61afd)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_66181a79f3a61afd)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_66181a79f3a61afd)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_66181a79f3a61afd)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_66181a79f3a61afd)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_66181a79f3a61afd)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_66181a79f3a61afd)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_66181a79f3a61afd)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_66181a79f3a61afd)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_66181a79f3a61afd)]
    fn reference_66181a79f3a61afd(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_66181a79f3a61afd"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_984d50bd297f6469(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_984D50BD297F6469,
        GROUP_NAME,
        "count_rust_ay_agent_rtsrv_updsrv_984d50bd297f6469"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_984d50bd297f6469)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_984d50bd297f6469)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_984d50bd297f6469)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_984d50bd297f6469)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_984d50bd297f6469)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_984d50bd297f6469)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_984d50bd297f6469)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_984d50bd297f6469)]
    #[bench::space_run(args = (8usize), setup = setup_rust_984d50bd297f6469)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_984d50bd297f6469)]
    #[bench::alternating(args = (10usize), setup = setup_rust_984d50bd297f6469)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_984d50bd297f6469)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_984d50bd297f6469)]
    fn rust_984d50bd297f6469(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_984d50bd297f6469"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_984d50bd297f6469(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_984D50BD297F6469,
        GROUP_NAME,
        "count_rust_ay_agent_rtsrv_updsrv_984d50bd297f6469"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_984d50bd297f6469)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_984d50bd297f6469)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_984d50bd297f6469)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_984d50bd297f6469)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_984d50bd297f6469)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_984d50bd297f6469)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_984d50bd297f6469)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_984d50bd297f6469)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_984d50bd297f6469)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_984d50bd297f6469)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_984d50bd297f6469)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_984d50bd297f6469)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_984d50bd297f6469)]
    fn reference_984d50bd297f6469(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_984d50bd297f6469"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e1af6c0baf7b8e31(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E1AF6C0BAF7B8E31,
        GROUP_NAME,
        "count_rust_taskm_an_gr_on_e1af6c0baf7b8e31"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e1af6c0baf7b8e31)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e1af6c0baf7b8e31)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e1af6c0baf7b8e31)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e1af6c0baf7b8e31)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e1af6c0baf7b8e31)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e1af6c0baf7b8e31)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e1af6c0baf7b8e31)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e1af6c0baf7b8e31)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e1af6c0baf7b8e31)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e1af6c0baf7b8e31)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e1af6c0baf7b8e31)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e1af6c0baf7b8e31)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e1af6c0baf7b8e31)]
    fn rust_e1af6c0baf7b8e31(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e1af6c0baf7b8e31"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e1af6c0baf7b8e31(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E1AF6C0BAF7B8E31,
        GROUP_NAME,
        "count_rust_taskm_an_gr_on_e1af6c0baf7b8e31"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e1af6c0baf7b8e31)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e1af6c0baf7b8e31)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e1af6c0baf7b8e31)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e1af6c0baf7b8e31)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e1af6c0baf7b8e31)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e1af6c0baf7b8e31)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e1af6c0baf7b8e31)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e1af6c0baf7b8e31)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e1af6c0baf7b8e31)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e1af6c0baf7b8e31)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e1af6c0baf7b8e31)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e1af6c0baf7b8e31)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e1af6c0baf7b8e31)]
    fn reference_e1af6c0baf7b8e31(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e1af6c0baf7b8e31"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_cef24a1c309c831f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_CEF24A1C309C831F,
        GROUP_NAME,
        "count_rust_attribute_tag_galaxymatrix_cef24a1c309c831f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_cef24a1c309c831f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_cef24a1c309c831f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_cef24a1c309c831f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_cef24a1c309c831f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_cef24a1c309c831f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_cef24a1c309c831f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_cef24a1c309c831f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_cef24a1c309c831f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_cef24a1c309c831f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_cef24a1c309c831f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_cef24a1c309c831f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_cef24a1c309c831f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_cef24a1c309c831f)]
    fn rust_cef24a1c309c831f(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_cef24a1c309c831f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_cef24a1c309c831f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CEF24A1C309C831F,
        GROUP_NAME,
        "count_rust_attribute_tag_galaxymatrix_cef24a1c309c831f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_cef24a1c309c831f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_cef24a1c309c831f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_cef24a1c309c831f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_cef24a1c309c831f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_cef24a1c309c831f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_cef24a1c309c831f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_cef24a1c309c831f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_cef24a1c309c831f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_cef24a1c309c831f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_cef24a1c309c831f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_cef24a1c309c831f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_cef24a1c309c831f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_cef24a1c309c831f)]
    fn reference_cef24a1c309c831f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_cef24a1c309c831f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_8843ddde2b6b6951(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_8843DDDE2B6B6951,
        GROUP_NAME,
        "count_pcre_get_post_request_w_8843ddde2b6b6951"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_8843ddde2b6b6951)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_8843ddde2b6b6951)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_8843ddde2b6b6951)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_8843ddde2b6b6951)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_8843ddde2b6b6951)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_8843ddde2b6b6951)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_8843ddde2b6b6951)]
    #[bench::zero_run(args = (7usize), setup = setup_native_8843ddde2b6b6951)]
    #[bench::space_run(args = (8usize), setup = setup_native_8843ddde2b6b6951)]
    #[bench::newline_run(args = (9usize), setup = setup_native_8843ddde2b6b6951)]
    #[bench::alternating(args = (10usize), setup = setup_native_8843ddde2b6b6951)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_8843ddde2b6b6951)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_8843ddde2b6b6951)]
    fn native_8843ddde2b6b6951(input: support::Input) -> usize {
        let result = native_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_8843ddde2b6b6951"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8843ddde2b6b6951(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8843DDDE2B6B6951,
        GROUP_NAME,
        "count_rust_get_post_request_w_8843ddde2b6b6951"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8843ddde2b6b6951)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8843ddde2b6b6951)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8843ddde2b6b6951)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8843ddde2b6b6951)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8843ddde2b6b6951)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8843ddde2b6b6951)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8843ddde2b6b6951)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8843ddde2b6b6951)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8843ddde2b6b6951)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8843ddde2b6b6951)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8843ddde2b6b6951)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8843ddde2b6b6951)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8843ddde2b6b6951)]
    fn rust_8843ddde2b6b6951(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8843ddde2b6b6951"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8843ddde2b6b6951(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8843DDDE2B6B6951,
        GROUP_NAME,
        "count_rust_get_post_request_w_8843ddde2b6b6951"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8843ddde2b6b6951)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8843ddde2b6b6951)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8843ddde2b6b6951)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8843ddde2b6b6951)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8843ddde2b6b6951)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8843ddde2b6b6951)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8843ddde2b6b6951)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8843ddde2b6b6951)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8843ddde2b6b6951)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8843ddde2b6b6951)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8843ddde2b6b6951)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8843ddde2b6b6951)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8843ddde2b6b6951)]
    fn reference_8843ddde2b6b6951(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8843ddde2b6b6951"
        );
        std::hint::black_box(result)
    }
    fn setup_native_9eaa30a5c5915e4b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_9EAA30A5C5915E4B,
        GROUP_NAME,
        "count_pcre_arcgisruntime_android_ios_ne_9eaa30a5c5915e4b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_9eaa30a5c5915e4b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_9eaa30a5c5915e4b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_9eaa30a5c5915e4b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_9eaa30a5c5915e4b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_9eaa30a5c5915e4b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_9eaa30a5c5915e4b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_9eaa30a5c5915e4b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_9eaa30a5c5915e4b)]
    #[bench::space_run(args = (8usize), setup = setup_native_9eaa30a5c5915e4b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_9eaa30a5c5915e4b)]
    #[bench::alternating(args = (10usize), setup = setup_native_9eaa30a5c5915e4b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_9eaa30a5c5915e4b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_9eaa30a5c5915e4b)]
    fn native_9eaa30a5c5915e4b(input: support::Input) -> usize {
        let result = native_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_9eaa30a5c5915e4b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9eaa30a5c5915e4b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9EAA30A5C5915E4B,
        GROUP_NAME,
        "count_rust_arcgisruntime_android_ios_ne_9eaa30a5c5915e4b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9eaa30a5c5915e4b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9eaa30a5c5915e4b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9eaa30a5c5915e4b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9eaa30a5c5915e4b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9eaa30a5c5915e4b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9eaa30a5c5915e4b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9eaa30a5c5915e4b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9eaa30a5c5915e4b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9eaa30a5c5915e4b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9eaa30a5c5915e4b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9eaa30a5c5915e4b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9eaa30a5c5915e4b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9eaa30a5c5915e4b)]
    fn rust_9eaa30a5c5915e4b(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9eaa30a5c5915e4b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9eaa30a5c5915e4b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9EAA30A5C5915E4B,
        GROUP_NAME,
        "count_rust_arcgisruntime_android_ios_ne_9eaa30a5c5915e4b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9eaa30a5c5915e4b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9eaa30a5c5915e4b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9eaa30a5c5915e4b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9eaa30a5c5915e4b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9eaa30a5c5915e4b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9eaa30a5c5915e4b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9eaa30a5c5915e4b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9eaa30a5c5915e4b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9eaa30a5c5915e4b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9eaa30a5c5915e4b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9eaa30a5c5915e4b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9eaa30a5c5915e4b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9eaa30a5c5915e4b)]
    fn reference_9eaa30a5c5915e4b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9eaa30a5c5915e4b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_6fb41c560b308ce9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_6FB41C560B308CE9,
        GROUP_NAME,
        "count_pcre_post_ecp_y_js_6fb41c560b308ce9"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_6fb41c560b308ce9)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_6fb41c560b308ce9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_6fb41c560b308ce9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_6fb41c560b308ce9)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_6fb41c560b308ce9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_6fb41c560b308ce9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_6fb41c560b308ce9)]
    #[bench::zero_run(args = (7usize), setup = setup_native_6fb41c560b308ce9)]
    #[bench::space_run(args = (8usize), setup = setup_native_6fb41c560b308ce9)]
    #[bench::newline_run(args = (9usize), setup = setup_native_6fb41c560b308ce9)]
    #[bench::alternating(args = (10usize), setup = setup_native_6fb41c560b308ce9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_6fb41c560b308ce9)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_6fb41c560b308ce9)]
    fn native_6fb41c560b308ce9(input: support::Input) -> usize {
        let result = native_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_6fb41c560b308ce9"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6fb41c560b308ce9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6FB41C560B308CE9,
        GROUP_NAME,
        "count_rust_post_ecp_y_js_6fb41c560b308ce9"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6fb41c560b308ce9)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6fb41c560b308ce9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6fb41c560b308ce9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6fb41c560b308ce9)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6fb41c560b308ce9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6fb41c560b308ce9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6fb41c560b308ce9)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6fb41c560b308ce9)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6fb41c560b308ce9)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6fb41c560b308ce9)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6fb41c560b308ce9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6fb41c560b308ce9)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6fb41c560b308ce9)]
    fn rust_6fb41c560b308ce9(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6fb41c560b308ce9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6fb41c560b308ce9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6FB41C560B308CE9,
        GROUP_NAME,
        "count_rust_post_ecp_y_js_6fb41c560b308ce9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6fb41c560b308ce9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6fb41c560b308ce9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6fb41c560b308ce9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6fb41c560b308ce9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6fb41c560b308ce9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6fb41c560b308ce9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6fb41c560b308ce9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6fb41c560b308ce9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6fb41c560b308ce9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6fb41c560b308ce9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6fb41c560b308ce9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6fb41c560b308ce9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6fb41c560b308ce9)]
    fn reference_6fb41c560b308ce9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6fb41c560b308ce9"
        );
        std::hint::black_box(result)
    }
    fn setup_native_4e6cdde4e836d77b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_4E6CDDE4E836D77B,
        GROUP_NAME,
        "count_pcre_root_cimv2_accesslogging_adf_4e6cdde4e836d77b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_4e6cdde4e836d77b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_4e6cdde4e836d77b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_4e6cdde4e836d77b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_4e6cdde4e836d77b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_4e6cdde4e836d77b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_4e6cdde4e836d77b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_4e6cdde4e836d77b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_4e6cdde4e836d77b)]
    #[bench::space_run(args = (8usize), setup = setup_native_4e6cdde4e836d77b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_4e6cdde4e836d77b)]
    #[bench::alternating(args = (10usize), setup = setup_native_4e6cdde4e836d77b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_4e6cdde4e836d77b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_4e6cdde4e836d77b)]
    fn native_4e6cdde4e836d77b(input: support::Input) -> usize {
        let result = native_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_4e6cdde4e836d77b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4e6cdde4e836d77b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4E6CDDE4E836D77B,
        GROUP_NAME,
        "count_rust_root_cimv2_accesslogging_adf_4e6cdde4e836d77b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4e6cdde4e836d77b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4e6cdde4e836d77b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4e6cdde4e836d77b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4e6cdde4e836d77b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4e6cdde4e836d77b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4e6cdde4e836d77b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4e6cdde4e836d77b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4e6cdde4e836d77b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4e6cdde4e836d77b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4e6cdde4e836d77b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4e6cdde4e836d77b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4e6cdde4e836d77b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4e6cdde4e836d77b)]
    fn rust_4e6cdde4e836d77b(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4e6cdde4e836d77b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4e6cdde4e836d77b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4E6CDDE4E836D77B,
        GROUP_NAME,
        "count_rust_root_cimv2_accesslogging_adf_4e6cdde4e836d77b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4e6cdde4e836d77b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4e6cdde4e836d77b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4e6cdde4e836d77b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4e6cdde4e836d77b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4e6cdde4e836d77b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4e6cdde4e836d77b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4e6cdde4e836d77b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4e6cdde4e836d77b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4e6cdde4e836d77b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4e6cdde4e836d77b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4e6cdde4e836d77b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4e6cdde4e836d77b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4e6cdde4e836d77b)]
    fn reference_4e6cdde4e836d77b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4e6cdde4e836d77b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_92b78bb6c6aac1b5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_92B78BB6C6AAC1B5,
        GROUP_NAME,
        "count_pcre_av_gui_guard_center_92b78bb6c6aac1b5"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_92b78bb6c6aac1b5)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_92b78bb6c6aac1b5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_92b78bb6c6aac1b5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_92b78bb6c6aac1b5)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_92b78bb6c6aac1b5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_92b78bb6c6aac1b5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_92b78bb6c6aac1b5)]
    #[bench::zero_run(args = (7usize), setup = setup_native_92b78bb6c6aac1b5)]
    #[bench::space_run(args = (8usize), setup = setup_native_92b78bb6c6aac1b5)]
    #[bench::newline_run(args = (9usize), setup = setup_native_92b78bb6c6aac1b5)]
    #[bench::alternating(args = (10usize), setup = setup_native_92b78bb6c6aac1b5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_92b78bb6c6aac1b5)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_92b78bb6c6aac1b5)]
    fn native_92b78bb6c6aac1b5(input: support::Input) -> usize {
        let result = native_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_92b78bb6c6aac1b5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_92b78bb6c6aac1b5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_92B78BB6C6AAC1B5,
        GROUP_NAME,
        "count_rust_av_gui_guard_center_92b78bb6c6aac1b5"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_92b78bb6c6aac1b5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_92b78bb6c6aac1b5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_92b78bb6c6aac1b5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_92b78bb6c6aac1b5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_92b78bb6c6aac1b5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_92b78bb6c6aac1b5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_92b78bb6c6aac1b5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_92b78bb6c6aac1b5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_92b78bb6c6aac1b5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_92b78bb6c6aac1b5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_92b78bb6c6aac1b5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_92b78bb6c6aac1b5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_92b78bb6c6aac1b5)]
    fn rust_92b78bb6c6aac1b5(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_92b78bb6c6aac1b5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_92b78bb6c6aac1b5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_92B78BB6C6AAC1B5,
        GROUP_NAME,
        "count_rust_av_gui_guard_center_92b78bb6c6aac1b5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_92b78bb6c6aac1b5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_92b78bb6c6aac1b5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_92b78bb6c6aac1b5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_92b78bb6c6aac1b5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_92b78bb6c6aac1b5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_92b78bb6c6aac1b5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_92b78bb6c6aac1b5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_92b78bb6c6aac1b5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_92b78bb6c6aac1b5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_92b78bb6c6aac1b5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_92b78bb6c6aac1b5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_92b78bb6c6aac1b5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_92b78bb6c6aac1b5)]
    fn reference_92b78bb6c6aac1b5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_92b78bb6c6aac1b5"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a03ca82b355670ff(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A03CA82B355670FF,
        GROUP_NAME,
        "count_pcre_a_body_head_html_a03ca82b355670ff"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a03ca82b355670ff)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a03ca82b355670ff)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a03ca82b355670ff)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a03ca82b355670ff)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a03ca82b355670ff)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a03ca82b355670ff)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a03ca82b355670ff)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a03ca82b355670ff)]
    #[bench::space_run(args = (8usize), setup = setup_native_a03ca82b355670ff)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a03ca82b355670ff)]
    #[bench::alternating(args = (10usize), setup = setup_native_a03ca82b355670ff)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a03ca82b355670ff)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a03ca82b355670ff)]
    fn native_a03ca82b355670ff(input: support::Input) -> usize {
        let result = native_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a03ca82b355670ff"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a03ca82b355670ff(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A03CA82B355670FF,
        GROUP_NAME,
        "count_rust_a_body_head_html_a03ca82b355670ff"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a03ca82b355670ff)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a03ca82b355670ff)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a03ca82b355670ff)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a03ca82b355670ff)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a03ca82b355670ff)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a03ca82b355670ff)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a03ca82b355670ff)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a03ca82b355670ff)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a03ca82b355670ff)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a03ca82b355670ff)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a03ca82b355670ff)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a03ca82b355670ff)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a03ca82b355670ff)]
    fn rust_a03ca82b355670ff(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a03ca82b355670ff"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a03ca82b355670ff(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A03CA82B355670FF,
        GROUP_NAME,
        "count_rust_a_body_head_html_a03ca82b355670ff"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a03ca82b355670ff)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a03ca82b355670ff)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a03ca82b355670ff)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a03ca82b355670ff)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a03ca82b355670ff)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a03ca82b355670ff)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a03ca82b355670ff)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a03ca82b355670ff)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a03ca82b355670ff)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a03ca82b355670ff)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a03ca82b355670ff)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a03ca82b355670ff)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a03ca82b355670ff)]
    fn reference_a03ca82b355670ff(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a03ca82b355670ff"
        );
        std::hint::black_box(result)
    }
    fn setup_native_9cca3bc3837c83db(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_9CCA3BC3837C83DB,
        GROUP_NAME,
        "count_pcre_android_d_d_update1_9cca3bc3837c83db"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_9cca3bc3837c83db)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_9cca3bc3837c83db)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_9cca3bc3837c83db)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_9cca3bc3837c83db)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_9cca3bc3837c83db)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_9cca3bc3837c83db)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_9cca3bc3837c83db)]
    #[bench::zero_run(args = (7usize), setup = setup_native_9cca3bc3837c83db)]
    #[bench::space_run(args = (8usize), setup = setup_native_9cca3bc3837c83db)]
    #[bench::newline_run(args = (9usize), setup = setup_native_9cca3bc3837c83db)]
    #[bench::alternating(args = (10usize), setup = setup_native_9cca3bc3837c83db)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_9cca3bc3837c83db)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_9cca3bc3837c83db)]
    fn native_9cca3bc3837c83db(input: support::Input) -> usize {
        let result = native_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_9cca3bc3837c83db"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9cca3bc3837c83db(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9CCA3BC3837C83DB,
        GROUP_NAME,
        "count_rust_android_d_d_update1_9cca3bc3837c83db"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9cca3bc3837c83db)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9cca3bc3837c83db)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9cca3bc3837c83db)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9cca3bc3837c83db)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9cca3bc3837c83db)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9cca3bc3837c83db)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9cca3bc3837c83db)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9cca3bc3837c83db)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9cca3bc3837c83db)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9cca3bc3837c83db)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9cca3bc3837c83db)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9cca3bc3837c83db)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9cca3bc3837c83db)]
    fn rust_9cca3bc3837c83db(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9cca3bc3837c83db"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9cca3bc3837c83db(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9CCA3BC3837C83DB,
        GROUP_NAME,
        "count_rust_android_d_d_update1_9cca3bc3837c83db"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9cca3bc3837c83db)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9cca3bc3837c83db)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9cca3bc3837c83db)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9cca3bc3837c83db)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9cca3bc3837c83db)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9cca3bc3837c83db)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9cca3bc3837c83db)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9cca3bc3837c83db)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9cca3bc3837c83db)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9cca3bc3837c83db)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9cca3bc3837c83db)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9cca3bc3837c83db)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9cca3bc3837c83db)]
    fn reference_9cca3bc3837c83db(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9cca3bc3837c83db"
        );
        std::hint::black_box(result)
    }
    fn setup_native_8340b8f1aa8fe248(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_8340B8F1AA8FE248,
        GROUP_NAME,
        "count_pcre_android_d_d_a_8340b8f1aa8fe248"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_8340b8f1aa8fe248)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_8340b8f1aa8fe248)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_8340b8f1aa8fe248)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_8340b8f1aa8fe248)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_8340b8f1aa8fe248)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_8340b8f1aa8fe248)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_8340b8f1aa8fe248)]
    #[bench::zero_run(args = (7usize), setup = setup_native_8340b8f1aa8fe248)]
    #[bench::space_run(args = (8usize), setup = setup_native_8340b8f1aa8fe248)]
    #[bench::newline_run(args = (9usize), setup = setup_native_8340b8f1aa8fe248)]
    #[bench::alternating(args = (10usize), setup = setup_native_8340b8f1aa8fe248)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_8340b8f1aa8fe248)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_8340b8f1aa8fe248)]
    fn native_8340b8f1aa8fe248(input: support::Input) -> usize {
        let result = native_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_8340b8f1aa8fe248"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8340b8f1aa8fe248(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8340B8F1AA8FE248,
        GROUP_NAME,
        "count_rust_android_d_d_a_8340b8f1aa8fe248"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8340b8f1aa8fe248)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8340b8f1aa8fe248)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8340b8f1aa8fe248)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8340b8f1aa8fe248)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8340b8f1aa8fe248)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8340b8f1aa8fe248)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8340b8f1aa8fe248)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8340b8f1aa8fe248)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8340b8f1aa8fe248)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8340b8f1aa8fe248)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8340b8f1aa8fe248)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8340b8f1aa8fe248)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8340b8f1aa8fe248)]
    fn rust_8340b8f1aa8fe248(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8340b8f1aa8fe248"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8340b8f1aa8fe248(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8340B8F1AA8FE248,
        GROUP_NAME,
        "count_rust_android_d_d_a_8340b8f1aa8fe248"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8340b8f1aa8fe248)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8340b8f1aa8fe248)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8340b8f1aa8fe248)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8340b8f1aa8fe248)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8340b8f1aa8fe248)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8340b8f1aa8fe248)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8340b8f1aa8fe248)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8340b8f1aa8fe248)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8340b8f1aa8fe248)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8340b8f1aa8fe248)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8340b8f1aa8fe248)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8340b8f1aa8fe248)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8340b8f1aa8fe248)]
    fn reference_8340b8f1aa8fe248(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8340b8f1aa8fe248"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e1138dc2e73398b6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E1138DC2E73398B6,
        GROUP_NAME,
        "count_pcre_android_d_d_d_e1138dc2e73398b6"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e1138dc2e73398b6)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e1138dc2e73398b6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e1138dc2e73398b6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e1138dc2e73398b6)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e1138dc2e73398b6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e1138dc2e73398b6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e1138dc2e73398b6)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e1138dc2e73398b6)]
    #[bench::space_run(args = (8usize), setup = setup_native_e1138dc2e73398b6)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e1138dc2e73398b6)]
    #[bench::alternating(args = (10usize), setup = setup_native_e1138dc2e73398b6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e1138dc2e73398b6)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e1138dc2e73398b6)]
    fn native_e1138dc2e73398b6(input: support::Input) -> usize {
        let result = native_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e1138dc2e73398b6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e1138dc2e73398b6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E1138DC2E73398B6,
        GROUP_NAME,
        "count_rust_android_d_d_d_e1138dc2e73398b6"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e1138dc2e73398b6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e1138dc2e73398b6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e1138dc2e73398b6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e1138dc2e73398b6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e1138dc2e73398b6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e1138dc2e73398b6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e1138dc2e73398b6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e1138dc2e73398b6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e1138dc2e73398b6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e1138dc2e73398b6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e1138dc2e73398b6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e1138dc2e73398b6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e1138dc2e73398b6)]
    fn rust_e1138dc2e73398b6(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e1138dc2e73398b6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e1138dc2e73398b6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E1138DC2E73398B6,
        GROUP_NAME,
        "count_rust_android_d_d_d_e1138dc2e73398b6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e1138dc2e73398b6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e1138dc2e73398b6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e1138dc2e73398b6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e1138dc2e73398b6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e1138dc2e73398b6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e1138dc2e73398b6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e1138dc2e73398b6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e1138dc2e73398b6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e1138dc2e73398b6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e1138dc2e73398b6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e1138dc2e73398b6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e1138dc2e73398b6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e1138dc2e73398b6)]
    fn reference_e1138dc2e73398b6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e1138dc2e73398b6"
        );
        std::hint::black_box(result)
    }
    fn setup_native_5ced2029c4fd9501(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_5CED2029C4FD9501,
        GROUP_NAME,
        "count_pcre_android_d_d_d_5ced2029c4fd9501"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_5ced2029c4fd9501)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_5ced2029c4fd9501)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_5ced2029c4fd9501)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_5ced2029c4fd9501)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_5ced2029c4fd9501)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_5ced2029c4fd9501)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_5ced2029c4fd9501)]
    #[bench::zero_run(args = (7usize), setup = setup_native_5ced2029c4fd9501)]
    #[bench::space_run(args = (8usize), setup = setup_native_5ced2029c4fd9501)]
    #[bench::newline_run(args = (9usize), setup = setup_native_5ced2029c4fd9501)]
    #[bench::alternating(args = (10usize), setup = setup_native_5ced2029c4fd9501)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_5ced2029c4fd9501)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_5ced2029c4fd9501)]
    fn native_5ced2029c4fd9501(input: support::Input) -> usize {
        let result = native_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_5ced2029c4fd9501"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5ced2029c4fd9501(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5CED2029C4FD9501,
        GROUP_NAME,
        "count_rust_android_d_d_d_5ced2029c4fd9501"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5ced2029c4fd9501)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5ced2029c4fd9501)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5ced2029c4fd9501)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5ced2029c4fd9501)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5ced2029c4fd9501)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5ced2029c4fd9501)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5ced2029c4fd9501)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5ced2029c4fd9501)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5ced2029c4fd9501)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5ced2029c4fd9501)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5ced2029c4fd9501)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5ced2029c4fd9501)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5ced2029c4fd9501)]
    fn rust_5ced2029c4fd9501(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5ced2029c4fd9501"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5ced2029c4fd9501(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5CED2029C4FD9501,
        GROUP_NAME,
        "count_rust_android_d_d_d_5ced2029c4fd9501"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5ced2029c4fd9501)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5ced2029c4fd9501)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5ced2029c4fd9501)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5ced2029c4fd9501)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5ced2029c4fd9501)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5ced2029c4fd9501)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5ced2029c4fd9501)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5ced2029c4fd9501)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5ced2029c4fd9501)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5ced2029c4fd9501)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5ced2029c4fd9501)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5ced2029c4fd9501)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5ced2029c4fd9501)]
    fn reference_5ced2029c4fd9501(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5ced2029c4fd9501"
        );
        std::hint::black_box(result)
    }
    fn setup_native_43f7e7d026a06855(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_43F7E7D026A06855,
        GROUP_NAME,
        "count_pcre_android_d_d_d_43f7e7d026a06855"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_43f7e7d026a06855)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_43f7e7d026a06855)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_43f7e7d026a06855)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_43f7e7d026a06855)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_43f7e7d026a06855)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_43f7e7d026a06855)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_43f7e7d026a06855)]
    #[bench::zero_run(args = (7usize), setup = setup_native_43f7e7d026a06855)]
    #[bench::space_run(args = (8usize), setup = setup_native_43f7e7d026a06855)]
    #[bench::newline_run(args = (9usize), setup = setup_native_43f7e7d026a06855)]
    #[bench::alternating(args = (10usize), setup = setup_native_43f7e7d026a06855)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_43f7e7d026a06855)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_43f7e7d026a06855)]
    fn native_43f7e7d026a06855(input: support::Input) -> usize {
        let result = native_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_43f7e7d026a06855"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_43f7e7d026a06855(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_43F7E7D026A06855,
        GROUP_NAME,
        "count_rust_android_d_d_d_43f7e7d026a06855"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_43f7e7d026a06855)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_43f7e7d026a06855)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_43f7e7d026a06855)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_43f7e7d026a06855)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_43f7e7d026a06855)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_43f7e7d026a06855)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_43f7e7d026a06855)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_43f7e7d026a06855)]
    #[bench::space_run(args = (8usize), setup = setup_rust_43f7e7d026a06855)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_43f7e7d026a06855)]
    #[bench::alternating(args = (10usize), setup = setup_rust_43f7e7d026a06855)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_43f7e7d026a06855)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_43f7e7d026a06855)]
    fn rust_43f7e7d026a06855(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_43f7e7d026a06855"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_43f7e7d026a06855(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_43F7E7D026A06855,
        GROUP_NAME,
        "count_rust_android_d_d_d_43f7e7d026a06855"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_43f7e7d026a06855)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_43f7e7d026a06855)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_43f7e7d026a06855)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_43f7e7d026a06855)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_43f7e7d026a06855)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_43f7e7d026a06855)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_43f7e7d026a06855)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_43f7e7d026a06855)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_43f7e7d026a06855)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_43f7e7d026a06855)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_43f7e7d026a06855)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_43f7e7d026a06855)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_43f7e7d026a06855)]
    fn reference_43f7e7d026a06855(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_43f7e7d026a06855"
        );
        std::hint::black_box(result)
    }
    fn setup_native_dfdba8c005da09b8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_DFDBA8C005DA09B8,
        GROUP_NAME,
        "count_pcre_android_d_d_d_dfdba8c005da09b8"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_dfdba8c005da09b8)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_dfdba8c005da09b8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_dfdba8c005da09b8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_dfdba8c005da09b8)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_dfdba8c005da09b8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_dfdba8c005da09b8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_dfdba8c005da09b8)]
    #[bench::zero_run(args = (7usize), setup = setup_native_dfdba8c005da09b8)]
    #[bench::space_run(args = (8usize), setup = setup_native_dfdba8c005da09b8)]
    #[bench::newline_run(args = (9usize), setup = setup_native_dfdba8c005da09b8)]
    #[bench::alternating(args = (10usize), setup = setup_native_dfdba8c005da09b8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_dfdba8c005da09b8)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_dfdba8c005da09b8)]
    fn native_dfdba8c005da09b8(input: support::Input) -> usize {
        let result = native_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_dfdba8c005da09b8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_dfdba8c005da09b8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_DFDBA8C005DA09B8,
        GROUP_NAME,
        "count_rust_android_d_d_d_dfdba8c005da09b8"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_dfdba8c005da09b8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_dfdba8c005da09b8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_dfdba8c005da09b8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_dfdba8c005da09b8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_dfdba8c005da09b8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_dfdba8c005da09b8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_dfdba8c005da09b8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_dfdba8c005da09b8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_dfdba8c005da09b8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_dfdba8c005da09b8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_dfdba8c005da09b8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_dfdba8c005da09b8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_dfdba8c005da09b8)]
    fn rust_dfdba8c005da09b8(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_dfdba8c005da09b8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_dfdba8c005da09b8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DFDBA8C005DA09B8,
        GROUP_NAME,
        "count_rust_android_d_d_d_dfdba8c005da09b8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_dfdba8c005da09b8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_dfdba8c005da09b8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_dfdba8c005da09b8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_dfdba8c005da09b8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_dfdba8c005da09b8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_dfdba8c005da09b8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_dfdba8c005da09b8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_dfdba8c005da09b8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_dfdba8c005da09b8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_dfdba8c005da09b8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_dfdba8c005da09b8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_dfdba8c005da09b8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_dfdba8c005da09b8)]
    fn reference_dfdba8c005da09b8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_dfdba8c005da09b8"
        );
        std::hint::black_box(result)
    }
    fn setup_native_5eafe8ef31d6fb25(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_5EAFE8EF31D6FB25,
        GROUP_NAME,
        "count_pcre_android_34_0_200_5eafe8ef31d6fb25"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_5eafe8ef31d6fb25)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_5eafe8ef31d6fb25)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_5eafe8ef31d6fb25)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_5eafe8ef31d6fb25)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_5eafe8ef31d6fb25)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_5eafe8ef31d6fb25)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_5eafe8ef31d6fb25)]
    #[bench::zero_run(args = (7usize), setup = setup_native_5eafe8ef31d6fb25)]
    #[bench::space_run(args = (8usize), setup = setup_native_5eafe8ef31d6fb25)]
    #[bench::newline_run(args = (9usize), setup = setup_native_5eafe8ef31d6fb25)]
    #[bench::alternating(args = (10usize), setup = setup_native_5eafe8ef31d6fb25)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_5eafe8ef31d6fb25)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_5eafe8ef31d6fb25)]
    fn native_5eafe8ef31d6fb25(input: support::Input) -> usize {
        let result = native_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_5eafe8ef31d6fb25"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5eafe8ef31d6fb25(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5EAFE8EF31D6FB25,
        GROUP_NAME,
        "count_rust_android_34_0_200_5eafe8ef31d6fb25"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5eafe8ef31d6fb25)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5eafe8ef31d6fb25)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5eafe8ef31d6fb25)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5eafe8ef31d6fb25)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5eafe8ef31d6fb25)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5eafe8ef31d6fb25)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5eafe8ef31d6fb25)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5eafe8ef31d6fb25)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5eafe8ef31d6fb25)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5eafe8ef31d6fb25)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5eafe8ef31d6fb25)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5eafe8ef31d6fb25)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5eafe8ef31d6fb25)]
    fn rust_5eafe8ef31d6fb25(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5eafe8ef31d6fb25"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5eafe8ef31d6fb25(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5EAFE8EF31D6FB25,
        GROUP_NAME,
        "count_rust_android_34_0_200_5eafe8ef31d6fb25"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5eafe8ef31d6fb25)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5eafe8ef31d6fb25)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5eafe8ef31d6fb25)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5eafe8ef31d6fb25)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5eafe8ef31d6fb25)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5eafe8ef31d6fb25)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5eafe8ef31d6fb25)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5eafe8ef31d6fb25)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5eafe8ef31d6fb25)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5eafe8ef31d6fb25)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5eafe8ef31d6fb25)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5eafe8ef31d6fb25)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5eafe8ef31d6fb25)]
    fn reference_5eafe8ef31d6fb25(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5eafe8ef31d6fb25"
        );
        std::hint::black_box(result)
    }
    fn setup_native_72d42882e10f2d74(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_72D42882E10F2D74,
        GROUP_NAME,
        "count_pcre_process_mainmodule_require_c_72d42882e10f2d74"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_72d42882e10f2d74)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_72d42882e10f2d74)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_72d42882e10f2d74)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_72d42882e10f2d74)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_72d42882e10f2d74)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_72d42882e10f2d74)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_72d42882e10f2d74)]
    #[bench::zero_run(args = (7usize), setup = setup_native_72d42882e10f2d74)]
    #[bench::space_run(args = (8usize), setup = setup_native_72d42882e10f2d74)]
    #[bench::newline_run(args = (9usize), setup = setup_native_72d42882e10f2d74)]
    #[bench::alternating(args = (10usize), setup = setup_native_72d42882e10f2d74)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_72d42882e10f2d74)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_72d42882e10f2d74)]
    fn native_72d42882e10f2d74(input: support::Input) -> usize {
        let result = native_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_72d42882e10f2d74"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_72d42882e10f2d74(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_72D42882E10F2D74,
        GROUP_NAME,
        "count_rust_process_mainmodule_require_c_72d42882e10f2d74"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_72d42882e10f2d74)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_72d42882e10f2d74)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_72d42882e10f2d74)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_72d42882e10f2d74)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_72d42882e10f2d74)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_72d42882e10f2d74)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_72d42882e10f2d74)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_72d42882e10f2d74)]
    #[bench::space_run(args = (8usize), setup = setup_rust_72d42882e10f2d74)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_72d42882e10f2d74)]
    #[bench::alternating(args = (10usize), setup = setup_rust_72d42882e10f2d74)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_72d42882e10f2d74)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_72d42882e10f2d74)]
    fn rust_72d42882e10f2d74(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_72d42882e10f2d74"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_72d42882e10f2d74(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_72D42882E10F2D74,
        GROUP_NAME,
        "count_rust_process_mainmodule_require_c_72d42882e10f2d74"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_72d42882e10f2d74)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_72d42882e10f2d74)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_72d42882e10f2d74)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_72d42882e10f2d74)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_72d42882e10f2d74)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_72d42882e10f2d74)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_72d42882e10f2d74)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_72d42882e10f2d74)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_72d42882e10f2d74)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_72d42882e10f2d74)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_72d42882e10f2d74)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_72d42882e10f2d74)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_72d42882e10f2d74)]
    fn reference_72d42882e10f2d74(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_72d42882e10f2d74"
        );
        std::hint::black_box(result)
    }
    fn setup_native_190afc76969114ad(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_190AFC76969114AD,
        GROUP_NAME,
        "count_pcre_logs_s_ham_nonspam_190afc76969114ad"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_190afc76969114ad)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_190afc76969114ad)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_190afc76969114ad)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_190afc76969114ad)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_190afc76969114ad)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_190afc76969114ad)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_190afc76969114ad)]
    #[bench::zero_run(args = (7usize), setup = setup_native_190afc76969114ad)]
    #[bench::space_run(args = (8usize), setup = setup_native_190afc76969114ad)]
    #[bench::newline_run(args = (9usize), setup = setup_native_190afc76969114ad)]
    #[bench::alternating(args = (10usize), setup = setup_native_190afc76969114ad)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_190afc76969114ad)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_190afc76969114ad)]
    fn native_190afc76969114ad(input: support::Input) -> usize {
        let result = native_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_190afc76969114ad"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_190afc76969114ad(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_190AFC76969114AD,
        GROUP_NAME,
        "count_rust_logs_s_ham_nonspam_190afc76969114ad"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_190afc76969114ad)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_190afc76969114ad)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_190afc76969114ad)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_190afc76969114ad)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_190afc76969114ad)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_190afc76969114ad)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_190afc76969114ad)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_190afc76969114ad)]
    #[bench::space_run(args = (8usize), setup = setup_rust_190afc76969114ad)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_190afc76969114ad)]
    #[bench::alternating(args = (10usize), setup = setup_rust_190afc76969114ad)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_190afc76969114ad)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_190afc76969114ad)]
    fn rust_190afc76969114ad(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_190afc76969114ad"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_190afc76969114ad(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_190AFC76969114AD,
        GROUP_NAME,
        "count_rust_logs_s_ham_nonspam_190afc76969114ad"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_190afc76969114ad)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_190afc76969114ad)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_190afc76969114ad)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_190afc76969114ad)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_190afc76969114ad)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_190afc76969114ad)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_190afc76969114ad)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_190afc76969114ad)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_190afc76969114ad)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_190afc76969114ad)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_190afc76969114ad)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_190afc76969114ad)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_190afc76969114ad)]
    fn reference_190afc76969114ad(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_190afc76969114ad"
        );
        std::hint::black_box(result)
    }
    fn setup_native_34b447a171461ec7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_34B447A171461EC7,
        GROUP_NAME,
        "count_pcre_android_d_d_d_34b447a171461ec7"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_34b447a171461ec7)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_34b447a171461ec7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_34b447a171461ec7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_34b447a171461ec7)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_34b447a171461ec7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_34b447a171461ec7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_34b447a171461ec7)]
    #[bench::zero_run(args = (7usize), setup = setup_native_34b447a171461ec7)]
    #[bench::space_run(args = (8usize), setup = setup_native_34b447a171461ec7)]
    #[bench::newline_run(args = (9usize), setup = setup_native_34b447a171461ec7)]
    #[bench::alternating(args = (10usize), setup = setup_native_34b447a171461ec7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_34b447a171461ec7)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_34b447a171461ec7)]
    fn native_34b447a171461ec7(input: support::Input) -> usize {
        let result = native_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_34b447a171461ec7"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_34b447a171461ec7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_34B447A171461EC7,
        GROUP_NAME,
        "count_rust_android_d_d_d_34b447a171461ec7"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_34b447a171461ec7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_34b447a171461ec7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_34b447a171461ec7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_34b447a171461ec7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_34b447a171461ec7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_34b447a171461ec7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_34b447a171461ec7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_34b447a171461ec7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_34b447a171461ec7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_34b447a171461ec7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_34b447a171461ec7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_34b447a171461ec7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_34b447a171461ec7)]
    fn rust_34b447a171461ec7(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_34b447a171461ec7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_34b447a171461ec7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_34B447A171461EC7,
        GROUP_NAME,
        "count_rust_android_d_d_d_34b447a171461ec7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_34b447a171461ec7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_34b447a171461ec7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_34b447a171461ec7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_34b447a171461ec7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_34b447a171461ec7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_34b447a171461ec7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_34b447a171461ec7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_34b447a171461ec7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_34b447a171461ec7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_34b447a171461ec7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_34b447a171461ec7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_34b447a171461ec7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_34b447a171461ec7)]
    fn reference_34b447a171461ec7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_34b447a171461ec7"
        );
        std::hint::black_box(result)
    }
    fn setup_native_1ae87df75156fe99(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_1AE87DF75156FE99,
        GROUP_NAME,
        "count_pcre_android_d_d_d_1ae87df75156fe99"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_1ae87df75156fe99)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_1ae87df75156fe99)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_1ae87df75156fe99)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_1ae87df75156fe99)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_1ae87df75156fe99)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_1ae87df75156fe99)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_1ae87df75156fe99)]
    #[bench::zero_run(args = (7usize), setup = setup_native_1ae87df75156fe99)]
    #[bench::space_run(args = (8usize), setup = setup_native_1ae87df75156fe99)]
    #[bench::newline_run(args = (9usize), setup = setup_native_1ae87df75156fe99)]
    #[bench::alternating(args = (10usize), setup = setup_native_1ae87df75156fe99)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_1ae87df75156fe99)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_1ae87df75156fe99)]
    fn native_1ae87df75156fe99(input: support::Input) -> usize {
        let result = native_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_1ae87df75156fe99"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1ae87df75156fe99(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1AE87DF75156FE99,
        GROUP_NAME,
        "count_rust_android_d_d_d_1ae87df75156fe99"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1ae87df75156fe99)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1ae87df75156fe99)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1ae87df75156fe99)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1ae87df75156fe99)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1ae87df75156fe99)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1ae87df75156fe99)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1ae87df75156fe99)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1ae87df75156fe99)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1ae87df75156fe99)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1ae87df75156fe99)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1ae87df75156fe99)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1ae87df75156fe99)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1ae87df75156fe99)]
    fn rust_1ae87df75156fe99(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1ae87df75156fe99"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1ae87df75156fe99(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1AE87DF75156FE99,
        GROUP_NAME,
        "count_rust_android_d_d_d_1ae87df75156fe99"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1ae87df75156fe99)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1ae87df75156fe99)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1ae87df75156fe99)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1ae87df75156fe99)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1ae87df75156fe99)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1ae87df75156fe99)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1ae87df75156fe99)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1ae87df75156fe99)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1ae87df75156fe99)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1ae87df75156fe99)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1ae87df75156fe99)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1ae87df75156fe99)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1ae87df75156fe99)]
    fn reference_1ae87df75156fe99(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1ae87df75156fe99"
        );
        std::hint::black_box(result)
    }
    fn setup_native_36f06c90af078f79(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_36F06C90AF078F79,
        GROUP_NAME,
        "count_pcre_android_d_d_d_36f06c90af078f79"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_36f06c90af078f79)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_36f06c90af078f79)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_36f06c90af078f79)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_36f06c90af078f79)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_36f06c90af078f79)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_36f06c90af078f79)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_36f06c90af078f79)]
    #[bench::zero_run(args = (7usize), setup = setup_native_36f06c90af078f79)]
    #[bench::space_run(args = (8usize), setup = setup_native_36f06c90af078f79)]
    #[bench::newline_run(args = (9usize), setup = setup_native_36f06c90af078f79)]
    #[bench::alternating(args = (10usize), setup = setup_native_36f06c90af078f79)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_36f06c90af078f79)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_36f06c90af078f79)]
    fn native_36f06c90af078f79(input: support::Input) -> usize {
        let result = native_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_36f06c90af078f79"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_36f06c90af078f79(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_36F06C90AF078F79,
        GROUP_NAME,
        "count_rust_android_d_d_d_36f06c90af078f79"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_36f06c90af078f79)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_36f06c90af078f79)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_36f06c90af078f79)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_36f06c90af078f79)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_36f06c90af078f79)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_36f06c90af078f79)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_36f06c90af078f79)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_36f06c90af078f79)]
    #[bench::space_run(args = (8usize), setup = setup_rust_36f06c90af078f79)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_36f06c90af078f79)]
    #[bench::alternating(args = (10usize), setup = setup_rust_36f06c90af078f79)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_36f06c90af078f79)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_36f06c90af078f79)]
    fn rust_36f06c90af078f79(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_36f06c90af078f79"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_36f06c90af078f79(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_36F06C90AF078F79,
        GROUP_NAME,
        "count_rust_android_d_d_d_36f06c90af078f79"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_36f06c90af078f79)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_36f06c90af078f79)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_36f06c90af078f79)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_36f06c90af078f79)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_36f06c90af078f79)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_36f06c90af078f79)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_36f06c90af078f79)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_36f06c90af078f79)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_36f06c90af078f79)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_36f06c90af078f79)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_36f06c90af078f79)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_36f06c90af078f79)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_36f06c90af078f79)]
    fn reference_36f06c90af078f79(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_36f06c90af078f79"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_13b6bfc7b7c2c7ec(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_13B6BFC7B7C2C7EC,
        GROUP_NAME,
        "count_rust_parameters_x00_x00_x00_13b6bfc7b7c2c7ec"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_13b6bfc7b7c2c7ec)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_13b6bfc7b7c2c7ec)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_13b6bfc7b7c2c7ec)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_13b6bfc7b7c2c7ec)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_13b6bfc7b7c2c7ec)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_13b6bfc7b7c2c7ec)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_13b6bfc7b7c2c7ec)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_13b6bfc7b7c2c7ec)]
    #[bench::space_run(args = (8usize), setup = setup_rust_13b6bfc7b7c2c7ec)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_13b6bfc7b7c2c7ec)]
    #[bench::alternating(args = (10usize), setup = setup_rust_13b6bfc7b7c2c7ec)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_13b6bfc7b7c2c7ec)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_13b6bfc7b7c2c7ec)]
    fn rust_13b6bfc7b7c2c7ec(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_13b6bfc7b7c2c7ec"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_13b6bfc7b7c2c7ec(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_13B6BFC7B7C2C7EC,
        GROUP_NAME,
        "count_rust_parameters_x00_x00_x00_13b6bfc7b7c2c7ec"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_13b6bfc7b7c2c7ec)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_13b6bfc7b7c2c7ec)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_13b6bfc7b7c2c7ec)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_13b6bfc7b7c2c7ec)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_13b6bfc7b7c2c7ec)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_13b6bfc7b7c2c7ec)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_13b6bfc7b7c2c7ec)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_13b6bfc7b7c2c7ec)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_13b6bfc7b7c2c7ec)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_13b6bfc7b7c2c7ec)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_13b6bfc7b7c2c7ec)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_13b6bfc7b7c2c7ec)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_13b6bfc7b7c2c7ec)]
    fn reference_13b6bfc7b7c2c7ec(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_13b6bfc7b7c2c7ec"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9b00550d53f3e256(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9B00550D53F3E256,
        GROUP_NAME,
        "count_rust_esi_include_s_s_9b00550d53f3e256"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9b00550d53f3e256)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9b00550d53f3e256)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9b00550d53f3e256)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9b00550d53f3e256)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9b00550d53f3e256)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9b00550d53f3e256)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9b00550d53f3e256)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9b00550d53f3e256)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9b00550d53f3e256)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9b00550d53f3e256)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9b00550d53f3e256)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9b00550d53f3e256)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9b00550d53f3e256)]
    fn rust_9b00550d53f3e256(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9b00550d53f3e256"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9b00550d53f3e256(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9B00550D53F3E256,
        GROUP_NAME,
        "count_rust_esi_include_s_s_9b00550d53f3e256"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9b00550d53f3e256)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9b00550d53f3e256)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9b00550d53f3e256)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9b00550d53f3e256)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9b00550d53f3e256)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9b00550d53f3e256)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9b00550d53f3e256)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9b00550d53f3e256)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9b00550d53f3e256)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9b00550d53f3e256)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9b00550d53f3e256)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9b00550d53f3e256)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9b00550d53f3e256)]
    fn reference_9b00550d53f3e256(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9b00550d53f3e256"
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
                criterion::BenchmarkId::new(NATIVE_A9B920F7B89C3510.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a9b920f7b89c3510(regime);
                    bencher.iter(|| native_a9b920f7b89c3510(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A9B920F7B89C3510.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a9b920f7b89c3510(regime);
                    bencher.iter(|| rust_a9b920f7b89c3510(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A9B920F7B89C3510.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a9b920f7b89c3510(regime);
                    bencher.iter(|| reference_a9b920f7b89c3510(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_79B835956307F1F9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_79b835956307f1f9(regime);
                    bencher.iter(|| native_79b835956307f1f9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_79B835956307F1F9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_79b835956307f1f9(regime);
                    bencher.iter(|| rust_79b835956307f1f9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_79B835956307F1F9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_79b835956307f1f9(regime);
                    bencher.iter(|| reference_79b835956307f1f9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_6BEC3BFD62102728.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_6bec3bfd62102728(regime);
                    bencher.iter(|| native_6bec3bfd62102728(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6BEC3BFD62102728.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6bec3bfd62102728(regime);
                    bencher.iter(|| rust_6bec3bfd62102728(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6BEC3BFD62102728.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6bec3bfd62102728(regime);
                    bencher.iter(|| reference_6bec3bfd62102728(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_0ECA7A19253487BD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_0eca7a19253487bd(regime);
                    bencher.iter(|| native_0eca7a19253487bd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0ECA7A19253487BD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0eca7a19253487bd(regime);
                    bencher.iter(|| rust_0eca7a19253487bd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0ECA7A19253487BD.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0eca7a19253487bd(regime);
                    bencher.iter(|| reference_0eca7a19253487bd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_DA7AA5A2970270F2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_da7aa5a2970270f2(regime);
                    bencher.iter(|| native_da7aa5a2970270f2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DA7AA5A2970270F2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_da7aa5a2970270f2(regime);
                    bencher.iter(|| rust_da7aa5a2970270f2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DA7AA5A2970270F2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_da7aa5a2970270f2(regime);
                    bencher.iter(|| reference_da7aa5a2970270f2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E0085A51DBD97568.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e0085a51dbd97568(regime);
                    bencher.iter(|| rust_e0085a51dbd97568(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E0085A51DBD97568.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e0085a51dbd97568(regime);
                    bencher.iter(|| reference_e0085a51dbd97568(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_14FE613C8E33C073.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_14fe613c8e33c073(regime);
                    bencher.iter(|| rust_14fe613c8e33c073(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_14FE613C8E33C073.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_14fe613c8e33c073(regime);
                    bencher.iter(|| reference_14fe613c8e33c073(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3FD01CB0F8FF90F0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3fd01cb0f8ff90f0(regime);
                    bencher.iter(|| rust_3fd01cb0f8ff90f0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3FD01CB0F8FF90F0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3fd01cb0f8ff90f0(regime);
                    bencher.iter(|| reference_3fd01cb0f8ff90f0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_66181A79F3A61AFD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_66181a79f3a61afd(regime);
                    bencher.iter(|| rust_66181a79f3a61afd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_66181A79F3A61AFD.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_66181a79f3a61afd(regime);
                    bencher.iter(|| reference_66181a79f3a61afd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_984D50BD297F6469.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_984d50bd297f6469(regime);
                    bencher.iter(|| rust_984d50bd297f6469(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_984D50BD297F6469.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_984d50bd297f6469(regime);
                    bencher.iter(|| reference_984d50bd297f6469(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E1AF6C0BAF7B8E31.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e1af6c0baf7b8e31(regime);
                    bencher.iter(|| rust_e1af6c0baf7b8e31(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E1AF6C0BAF7B8E31.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e1af6c0baf7b8e31(regime);
                    bencher.iter(|| reference_e1af6c0baf7b8e31(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CEF24A1C309C831F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_cef24a1c309c831f(regime);
                    bencher.iter(|| rust_cef24a1c309c831f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CEF24A1C309C831F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_cef24a1c309c831f(regime);
                    bencher.iter(|| reference_cef24a1c309c831f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_8843DDDE2B6B6951.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_8843ddde2b6b6951(regime);
                    bencher.iter(|| native_8843ddde2b6b6951(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8843DDDE2B6B6951.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8843ddde2b6b6951(regime);
                    bencher.iter(|| rust_8843ddde2b6b6951(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8843DDDE2B6B6951.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8843ddde2b6b6951(regime);
                    bencher.iter(|| reference_8843ddde2b6b6951(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_9EAA30A5C5915E4B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_9eaa30a5c5915e4b(regime);
                    bencher.iter(|| native_9eaa30a5c5915e4b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9EAA30A5C5915E4B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9eaa30a5c5915e4b(regime);
                    bencher.iter(|| rust_9eaa30a5c5915e4b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9EAA30A5C5915E4B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9eaa30a5c5915e4b(regime);
                    bencher.iter(|| reference_9eaa30a5c5915e4b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_6FB41C560B308CE9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_6fb41c560b308ce9(regime);
                    bencher.iter(|| native_6fb41c560b308ce9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6FB41C560B308CE9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6fb41c560b308ce9(regime);
                    bencher.iter(|| rust_6fb41c560b308ce9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6FB41C560B308CE9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6fb41c560b308ce9(regime);
                    bencher.iter(|| reference_6fb41c560b308ce9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_4E6CDDE4E836D77B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_4e6cdde4e836d77b(regime);
                    bencher.iter(|| native_4e6cdde4e836d77b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4E6CDDE4E836D77B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4e6cdde4e836d77b(regime);
                    bencher.iter(|| rust_4e6cdde4e836d77b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4E6CDDE4E836D77B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4e6cdde4e836d77b(regime);
                    bencher.iter(|| reference_4e6cdde4e836d77b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_92B78BB6C6AAC1B5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_92b78bb6c6aac1b5(regime);
                    bencher.iter(|| native_92b78bb6c6aac1b5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_92B78BB6C6AAC1B5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_92b78bb6c6aac1b5(regime);
                    bencher.iter(|| rust_92b78bb6c6aac1b5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_92B78BB6C6AAC1B5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_92b78bb6c6aac1b5(regime);
                    bencher.iter(|| reference_92b78bb6c6aac1b5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A03CA82B355670FF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a03ca82b355670ff(regime);
                    bencher.iter(|| native_a03ca82b355670ff(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A03CA82B355670FF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a03ca82b355670ff(regime);
                    bencher.iter(|| rust_a03ca82b355670ff(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A03CA82B355670FF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a03ca82b355670ff(regime);
                    bencher.iter(|| reference_a03ca82b355670ff(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_9CCA3BC3837C83DB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_9cca3bc3837c83db(regime);
                    bencher.iter(|| native_9cca3bc3837c83db(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9CCA3BC3837C83DB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9cca3bc3837c83db(regime);
                    bencher.iter(|| rust_9cca3bc3837c83db(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9CCA3BC3837C83DB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9cca3bc3837c83db(regime);
                    bencher.iter(|| reference_9cca3bc3837c83db(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_8340B8F1AA8FE248.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_8340b8f1aa8fe248(regime);
                    bencher.iter(|| native_8340b8f1aa8fe248(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8340B8F1AA8FE248.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8340b8f1aa8fe248(regime);
                    bencher.iter(|| rust_8340b8f1aa8fe248(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8340B8F1AA8FE248.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8340b8f1aa8fe248(regime);
                    bencher.iter(|| reference_8340b8f1aa8fe248(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E1138DC2E73398B6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e1138dc2e73398b6(regime);
                    bencher.iter(|| native_e1138dc2e73398b6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E1138DC2E73398B6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e1138dc2e73398b6(regime);
                    bencher.iter(|| rust_e1138dc2e73398b6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E1138DC2E73398B6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e1138dc2e73398b6(regime);
                    bencher.iter(|| reference_e1138dc2e73398b6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_5CED2029C4FD9501.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_5ced2029c4fd9501(regime);
                    bencher.iter(|| native_5ced2029c4fd9501(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5CED2029C4FD9501.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5ced2029c4fd9501(regime);
                    bencher.iter(|| rust_5ced2029c4fd9501(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5CED2029C4FD9501.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5ced2029c4fd9501(regime);
                    bencher.iter(|| reference_5ced2029c4fd9501(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_43F7E7D026A06855.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_43f7e7d026a06855(regime);
                    bencher.iter(|| native_43f7e7d026a06855(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_43F7E7D026A06855.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_43f7e7d026a06855(regime);
                    bencher.iter(|| rust_43f7e7d026a06855(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_43F7E7D026A06855.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_43f7e7d026a06855(regime);
                    bencher.iter(|| reference_43f7e7d026a06855(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_DFDBA8C005DA09B8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_dfdba8c005da09b8(regime);
                    bencher.iter(|| native_dfdba8c005da09b8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DFDBA8C005DA09B8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_dfdba8c005da09b8(regime);
                    bencher.iter(|| rust_dfdba8c005da09b8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DFDBA8C005DA09B8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_dfdba8c005da09b8(regime);
                    bencher.iter(|| reference_dfdba8c005da09b8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_5EAFE8EF31D6FB25.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_5eafe8ef31d6fb25(regime);
                    bencher.iter(|| native_5eafe8ef31d6fb25(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5EAFE8EF31D6FB25.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5eafe8ef31d6fb25(regime);
                    bencher.iter(|| rust_5eafe8ef31d6fb25(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5EAFE8EF31D6FB25.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5eafe8ef31d6fb25(regime);
                    bencher.iter(|| reference_5eafe8ef31d6fb25(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_72D42882E10F2D74.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_72d42882e10f2d74(regime);
                    bencher.iter(|| native_72d42882e10f2d74(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_72D42882E10F2D74.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_72d42882e10f2d74(regime);
                    bencher.iter(|| rust_72d42882e10f2d74(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_72D42882E10F2D74.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_72d42882e10f2d74(regime);
                    bencher.iter(|| reference_72d42882e10f2d74(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_190AFC76969114AD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_190afc76969114ad(regime);
                    bencher.iter(|| native_190afc76969114ad(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_190AFC76969114AD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_190afc76969114ad(regime);
                    bencher.iter(|| rust_190afc76969114ad(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_190AFC76969114AD.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_190afc76969114ad(regime);
                    bencher.iter(|| reference_190afc76969114ad(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_34B447A171461EC7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_34b447a171461ec7(regime);
                    bencher.iter(|| native_34b447a171461ec7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_34B447A171461EC7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_34b447a171461ec7(regime);
                    bencher.iter(|| rust_34b447a171461ec7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_34B447A171461EC7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_34b447a171461ec7(regime);
                    bencher.iter(|| reference_34b447a171461ec7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_1AE87DF75156FE99.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_1ae87df75156fe99(regime);
                    bencher.iter(|| native_1ae87df75156fe99(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1AE87DF75156FE99.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1ae87df75156fe99(regime);
                    bencher.iter(|| rust_1ae87df75156fe99(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1AE87DF75156FE99.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1ae87df75156fe99(regime);
                    bencher.iter(|| reference_1ae87df75156fe99(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_36F06C90AF078F79.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_36f06c90af078f79(regime);
                    bencher.iter(|| native_36f06c90af078f79(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_36F06C90AF078F79.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_36f06c90af078f79(regime);
                    bencher.iter(|| rust_36f06c90af078f79(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_36F06C90AF078F79.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_36f06c90af078f79(regime);
                    bencher.iter(|| reference_36f06c90af078f79(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_13B6BFC7B7C2C7EC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_13b6bfc7b7c2c7ec(regime);
                    bencher.iter(|| rust_13b6bfc7b7c2c7ec(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_13B6BFC7B7C2C7EC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_13b6bfc7b7c2c7ec(regime);
                    bencher.iter(|| reference_13b6bfc7b7c2c7ec(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9B00550D53F3E256.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9b00550d53f3e256(regime);
                    bencher.iter(|| rust_9b00550d53f3e256(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9B00550D53F3E256.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9b00550d53f3e256(regime);
                    bencher.iter(|| reference_9b00550d53f3e256(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_A9B920F7B89C3510 , RUST_A9B920F7B89C3510 , REFERENCE_A9B920F7B89C3510 , NATIVE_79B835956307F1F9 , RUST_79B835956307F1F9 , REFERENCE_79B835956307F1F9 , NATIVE_6BEC3BFD62102728 , RUST_6BEC3BFD62102728 , REFERENCE_6BEC3BFD62102728 , NATIVE_0ECA7A19253487BD , RUST_0ECA7A19253487BD , REFERENCE_0ECA7A19253487BD , NATIVE_DA7AA5A2970270F2 , RUST_DA7AA5A2970270F2 , REFERENCE_DA7AA5A2970270F2 , RUST_E0085A51DBD97568 , REFERENCE_E0085A51DBD97568 , RUST_14FE613C8E33C073 , REFERENCE_14FE613C8E33C073 , RUST_3FD01CB0F8FF90F0 , REFERENCE_3FD01CB0F8FF90F0 , RUST_66181A79F3A61AFD , REFERENCE_66181A79F3A61AFD , RUST_984D50BD297F6469 , REFERENCE_984D50BD297F6469 , RUST_E1AF6C0BAF7B8E31 , REFERENCE_E1AF6C0BAF7B8E31 , RUST_CEF24A1C309C831F , REFERENCE_CEF24A1C309C831F , NATIVE_8843DDDE2B6B6951 , RUST_8843DDDE2B6B6951 , REFERENCE_8843DDDE2B6B6951 , NATIVE_9EAA30A5C5915E4B , RUST_9EAA30A5C5915E4B , REFERENCE_9EAA30A5C5915E4B , NATIVE_6FB41C560B308CE9 , RUST_6FB41C560B308CE9 , REFERENCE_6FB41C560B308CE9 , NATIVE_4E6CDDE4E836D77B , RUST_4E6CDDE4E836D77B , REFERENCE_4E6CDDE4E836D77B , NATIVE_92B78BB6C6AAC1B5 , RUST_92B78BB6C6AAC1B5 , REFERENCE_92B78BB6C6AAC1B5 , NATIVE_A03CA82B355670FF , RUST_A03CA82B355670FF , REFERENCE_A03CA82B355670FF , NATIVE_9CCA3BC3837C83DB , RUST_9CCA3BC3837C83DB , REFERENCE_9CCA3BC3837C83DB , NATIVE_8340B8F1AA8FE248 , RUST_8340B8F1AA8FE248 , REFERENCE_8340B8F1AA8FE248 , NATIVE_E1138DC2E73398B6 , RUST_E1138DC2E73398B6 , REFERENCE_E1138DC2E73398B6 , NATIVE_5CED2029C4FD9501 , RUST_5CED2029C4FD9501 , REFERENCE_5CED2029C4FD9501 , NATIVE_43F7E7D026A06855 , RUST_43F7E7D026A06855 , REFERENCE_43F7E7D026A06855 , NATIVE_DFDBA8C005DA09B8 , RUST_DFDBA8C005DA09B8 , REFERENCE_DFDBA8C005DA09B8 , NATIVE_5EAFE8EF31D6FB25 , RUST_5EAFE8EF31D6FB25 , REFERENCE_5EAFE8EF31D6FB25 , NATIVE_72D42882E10F2D74 , RUST_72D42882E10F2D74 , REFERENCE_72D42882E10F2D74 , NATIVE_190AFC76969114AD , RUST_190AFC76969114AD , REFERENCE_190AFC76969114AD , NATIVE_34B447A171461EC7 , RUST_34B447A171461EC7 , REFERENCE_34B447A171461EC7 , NATIVE_1AE87DF75156FE99 , RUST_1AE87DF75156FE99 , REFERENCE_1AE87DF75156FE99 , NATIVE_36F06C90AF078F79 , RUST_36F06C90AF078F79 , REFERENCE_36F06C90AF078F79 , RUST_13B6BFC7B7C2C7EC , REFERENCE_13B6BFC7B7C2C7EC , RUST_9B00550D53F3E256 , REFERENCE_9B00550D53F3E256] , } , } ,);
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
