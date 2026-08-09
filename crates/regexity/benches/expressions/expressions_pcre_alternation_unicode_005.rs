//! Count workloads for related pcre expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_pcre_alternation_unicode_005";
regexity::regex!(
    Native0,
    "(Namoroka|Shiretoko|Minefield)/(\\d+)\\.(\\d+)\\.(\\d+(?:pre|))",
    dialect = Pcre
);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(
    Rust0,
    "(Namoroka|Shiretoko|Minefield)/(\\d+)\\.(\\d+)\\.(\\d+(?:pre|))",
    dialect = Rust
);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(
    Native1,
    "(ham|nonspam|spam)-([^\\.]+)\\.([^\\.]+)\\.log",
    dialect = Pcre
);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(
    Rust1,
    "(ham|nonspam|spam)-([^\\.]+)\\.([^\\.]+)\\.log",
    dialect = Rust
);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(
    Native2,
    "(FlyFlow|flyflow|baiduboxapp)/(\\d+)\\.(\\d+)(?:\\.(\\d+)|)(?:\\.(\\d+)|)",
    dialect = Pcre
);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(
    Rust2,
    "(FlyFlow|flyflow|baiduboxapp)/(\\d+)\\.(\\d+)(?:\\.(\\d+)|)(?:\\.(\\d+)|)",
    dialect = Rust
);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(
    Native3,
    "(ham|nonspam|spam)-([^\\.]+)\\.log",
    dialect = Pcre
);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Rust3, "(ham|nonspam|spam)-([^\\.]+)\\.log", dialect = Rust);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(Native4, "(src|onerror|alt)=\"([^\"]*?)\"", dialect = Pcre);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Rust4, "(src|onerror|alt)=\"([^\"]*?)\"", dialect = Rust);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(
    Native5,
    "(Collector|Explorer|Workforce)-(?:Android|iOS)-(\\d+)\\.(\\d+)(?:\\.(\\d+)|)",
    dialect = Pcre
);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(
    Rust5,
    "(Collector|Explorer|Workforce)-(?:Android|iOS)-(\\d+)\\.(\\d+)(?:\\.(\\d+)|)",
    dialect = Rust
);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(
    Native6,
    "(iPod|iPod touch|iPhone|iPad).{0,200} Safari",
    dialect = Pcre
);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(
    Rust6,
    "(iPod|iPod touch|iPhone|iPad).{0,200} Safari",
    dialect = Rust
);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(
    Native7,
    "(Chimera|SeaMonkey|Camino|Waterfox)/(\\d+)\\.(\\d+)\\.?([ab]?\\d+[a-z]*|)",
    dialect = Pcre
);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(
    Rust7,
    "(Chimera|SeaMonkey|Camino|Waterfox)/(\\d+)\\.(\\d+)\\.?([ab]?\\d+[a-z]*|)",
    dialect = Rust
);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(
    Native8,
    "(iPod|iPod touch|iPhone|iPad);.{0,30}CPU.{0,30}OS[ +](\\d+)_(\\d+)(?:_(\\d+)|).{0,30} AppleNews\\/\\d+\\.\\d+(?:\\.\\d+|)",
    dialect = Pcre
);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(
    Rust8,
    "(iPod|iPod touch|iPhone|iPad);.{0,30}CPU.{0,30}OS[ +](\\d+)_(\\d+)(?:_(\\d+)|).{0,30} AppleNews\\/\\d+\\.\\d+(?:\\.\\d+|)",
    dialect = Rust
);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(
    Native9,
    "(chrome|khtml|version|msie|rv:)(\\s*|\\/)([0-9.]+)",
    dialect = Pcre
);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(
    Rust9,
    "(chrome|khtml|version|msie|rv:)(\\s*|\\/)([0-9.]+)",
    dialect = Rust
);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(
    Native10,
    "(LG Player|Doppler|FancyMusic|MediaMonkey|Clementine) (\\d+)\\.(\\d+)\\.?([^.\\s]+|)\\.?([^.\\s]+|)",
    dialect = Pcre
);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(
    Rust10,
    "(LG Player|Doppler|FancyMusic|MediaMonkey|Clementine) (\\d+)\\.(\\d+)\\.?([^.\\s]+|)\\.?([^.\\s]+|)",
    dialect = Rust
);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(
    Native11,
    "(avg|count|min|max|group_concat|sum)\\s*\\(",
    dialect = Pcre
);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(
    Rust11,
    "(avg|count|min|max|group_concat|sum)\\s*\\(",
    dialect = Rust
);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(Native12, "(==|>=|>|<=|<|!=)\\s", dialect = Pcre);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Rust12, "(==|>=|>|<=|<|!=)\\s", dialect = Rust);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(
    Native13,
    "(iRider|Crazy Browser|SkipStone|iCab|Lunascape|Sleipnir|Maemo Browser) (\\d+)\\.(\\d+)\\.(\\d+)",
    dialect = Pcre
);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(
    Rust13,
    "(iRider|Crazy Browser|SkipStone|iCab|Lunascape|Sleipnir|Maemo Browser) (\\d+)\\.(\\d+)\\.(\\d+)",
    dialect = Rust
);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(
    Native14,
    "(iCab|Lunascape|Opera|Android|Jasmine|Polaris|Microsoft SkyDriveSync|The Bat!) (\\d+)(?:\\.(\\d+)|)(?:\\.(\\d+)|)",
    dialect = Pcre
);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(
    Rust14,
    "(iCab|Lunascape|Opera|Android|Jasmine|Polaris|Microsoft SkyDriveSync|The Bat!) (\\d+)(?:\\.(\\d+)|)(?:\\.(\\d+)|)",
    dialect = Rust
);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(
    Native15,
    "(alert|prompt|confirm|cmd|passthru|eval|exec|expression|system|fopen|fsockopen|file|file_get_contents|readfile|unlink)(\\s*)`(.*?)`",
    dialect = Pcre
);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(
    Rust15,
    "(alert|prompt|confirm|cmd|passthru|eval|exec|expression|system|fopen|fsockopen|file|file_get_contents|readfile|unlink)(\\s*)`(.*?)`",
    dialect = Rust
);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(
    Native16,
    "(alert|prompt|confirm|cmd|passthru|eval|exec|expression|system|fopen|fsockopen|file|file_get_contents|readfile|unlink)(\\s*)\\((.*?)\\)",
    dialect = Pcre
);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(
    Rust16,
    "(alert|prompt|confirm|cmd|passthru|eval|exec|expression|system|fopen|fsockopen|file|file_get_contents|readfile|unlink)(\\s*)\\((.*?)\\)",
    dialect = Rust
);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(
    Native17,
    "(Google-HTTP-Java-Client|Apache-HttpClient|PostmanRuntime|Go-http-client|scalaj-http|http%20client|Python-urllib|HttpMonitor|TLSProber|WinHTTP|JNLP|okhttp|aihttp|reqwest|axios|unirest-(?:java|python|ruby|nodejs|php|net))(?:[ /](\\d+)(?:\\.(\\d+)|)(?:\\.(\\d+)|)|)",
    dialect = Pcre
);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(
    Rust17,
    "(Google-HTTP-Java-Client|Apache-HttpClient|PostmanRuntime|Go-http-client|scalaj-http|http%20client|Python-urllib|HttpMonitor|TLSProber|WinHTTP|JNLP|okhttp|aihttp|reqwest|axios|unirest-(?:java|python|ruby|nodejs|php|net))(?:[ /](\\d+)(?:\\.(\\d+)|)(?:\\.(\\d+)|)|)",
    dialect = Rust
);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(
    Native18,
    "(bingbot|Bolt|AdobeAIR|Jasmine|IceCat|Skyfire|Midori|Maxthon|Lynx|Arora|IBrowse|Dillo|Camino|Shiira|Fennec|Phoenix|Flock|Netscape|Lunascape|Epiphany|WebPilot|Opera Mini|Opera|NetFront|Netfront|Konqueror|Googlebot|SeaMonkey|Kazehakase|Vienna|Iceape|Iceweasel|IceWeasel|Iron|K-Meleon|Sleipnir|Galeon|GranParadiso|iCab|iTunes|MacAppStore|NetNewsWire|Space Bison|Stainless|Orca|Dolfin|BOLT|Minimo|Tizen Browser|Polaris|Abrowser|Planetweb|ICE Browser|mDolphin|qutebrowser|Otter|QupZilla|MailBar|kmail2|YahooMobileMail|ExchangeWebServices|ExchangeServicesClient|Dragon|Outlook-iOS-Android)/(\\d+)\\.(\\d+)(?:\\.(\\d+)|)",
    dialect = Pcre
);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(
    Rust18,
    "(bingbot|Bolt|AdobeAIR|Jasmine|IceCat|Skyfire|Midori|Maxthon|Lynx|Arora|IBrowse|Dillo|Camino|Shiira|Fennec|Phoenix|Flock|Netscape|Lunascape|Epiphany|WebPilot|Opera Mini|Opera|NetFront|Netfront|Konqueror|Googlebot|SeaMonkey|Kazehakase|Vienna|Iceape|Iceweasel|IceWeasel|Iron|K-Meleon|Sleipnir|Galeon|GranParadiso|iCab|iTunes|MacAppStore|NetNewsWire|Space Bison|Stainless|Orca|Dolfin|BOLT|Minimo|Tizen Browser|Polaris|Abrowser|Planetweb|ICE Browser|mDolphin|qutebrowser|Otter|QupZilla|MailBar|kmail2|YahooMobileMail|ExchangeWebServices|ExchangeServicesClient|Dragon|Outlook-iOS-Android)/(\\d+)\\.(\\d+)(?:\\.(\\d+)|)",
    dialect = Rust
);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(
    Native19,
    "['\"](\\w|\\\\x?[0-9a-f]{2,3})[\\\\x0-9a-f]{2,20}\\\\\\d{1,3}[\\\\x0-9a-f]{2,20}\\\\x[0-9a-f]{2}\\\\",
    dialect = Pcre
);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(
    Rust19,
    "['\"](\\w|\\\\x?[0-9a-f]{2,3})[\\\\x0-9a-f]{2,20}\\\\\\d{1,3}[\\\\x0-9a-f]{2,20}\\\\x[0-9a-f]{2}\\\\",
    dialect = Rust
);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(
    Native20,
    "[\\x0a\\x0d](IconFile|(Base|)URL)[^\\x0d=]+",
    dialect = Pcre
);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(
    Rust20,
    "[\\x0a\\x0d](IconFile|(Base|)URL)[^\\x0d=]+",
    dialect = Rust
);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(
    Native21,
    "[\\x0a\\x0d](IconFile|(Base|)URL)\\s*=[^\\x0d]*(powershell|cmd|certutil|mshta|wscript|cscript|rundll32|wmic|regsvr32|msbuild)(\\.exe|)[^\\x0d]{2,50}\\x0d",
    dialect = Pcre
);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(
    Rust21,
    "[\\x0a\\x0d](IconFile|(Base|)URL)\\s*=[^\\x0d]*(powershell|cmd|certutil|mshta|wscript|cscript|rundll32|wmic|regsvr32|msbuild)(\\.exe|)[^\\x0d]{2,50}\\x0d",
    dialect = Rust
);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(
    Native22,
    "[\\x0a\\x0d](IconFile|(Base|)URL)\\s*=[^\\x0d]*script:",
    dialect = Pcre
);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(
    Rust22,
    "[\\x0a\\x0d](IconFile|(Base|)URL)\\s*=[^\\x0d]*script:",
    dialect = Rust
);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(
    Native23,
    "[\\x0a\\x0d](IconFile|(Base|)URL)\\s*=\\s*\\/\\/[A-Za-z0-9]",
    dialect = Pcre
);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(
    Rust23,
    "[\\x0a\\x0d](IconFile|(Base|)URL)\\s*=\\s*\\/\\/[A-Za-z0-9]",
    dialect = Rust
);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(
    Native24,
    "[\\x0a\\x0d](Base|)URL\\s*=\\s*(https?|file):\\/\\/",
    dialect = Pcre
);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(
    Rust24,
    "[\\x0a\\x0d](Base|)URL\\s*=\\s*(https?|file):\\/\\/",
    dialect = Rust
);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(
    Native25,
    "[?&](p|page_id|attachment_id)=(\\d+)",
    dialect = Pcre
);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(
    Rust25,
    "[?&](p|page_id|attachment_id)=(\\d+)",
    dialect = Rust
);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(
    Native26,
    "[;:] {0,2}(L-\\d+[A-Z]|LGL\\d+[A-Z]?)(?:/V\\d+|) {0,2}(?:Build|[;\\)])",
    dialect = Pcre
);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(
    Rust26,
    "[;:] {0,2}(L-\\d+[A-Z]|LGL\\d+[A-Z]?)(?:/V\\d+|) {0,2}(?:Build|[;\\)])",
    dialect = Rust
);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(
    Native27,
    "[\\x0a\\x0d]IconFile=[^\\x0d]*\\.(dll|exe|ico)\\x0d",
    dialect = Pcre
);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(
    Rust27,
    "[\\x0a\\x0d]IconFile=[^\\x0d]*\\.(dll|exe|ico)\\x0d",
    dialect = Rust
);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(
    Native28,
    "[;,] (?:Vodafone |)(SmartTab) ?(II) ?(\\d+) Build/",
    dialect = Pcre
);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(
    Rust28,
    "[;,] (?:Vodafone |)(SmartTab) ?(II) ?(\\d+) Build/",
    dialect = Rust
);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(
    Native29,
    "(?:[._-](?i:bin|dist|stable|src|sources?|final|full))",
    dialect = Pcre
);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(
    Rust29,
    "(?:[._-](?i:bin|dist|stable|src|sources?|final|full))",
    dialect = Rust
);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(
    Native30,
    "(?:[0-9]+)(?:[a-zA-Z]{2}\\s+|%\\s+|\\s+)",
    dialect = Pcre
);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(
    Rust30,
    "(?:[0-9]+)(?:[a-zA-Z]{2}\\s+|%\\s+|\\s+)",
    dialect = Rust
);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(Native31, "\\s+(as|is)\\s+", dialect = Pcre);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(Rust31, "\\s+(as|is)\\s+", dialect = Rust);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 2041usize,
        id: "fcf5d171f78a2ddf",
        pattern: "(Namoroka|Shiretoko|Minefield)/(\\d+)\\.(\\d+)\\.(\\d+(?:pre|))",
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
        index: 3067usize,
        id: "b5eb59dda424b2e6",
        pattern: "(ham|nonspam|spam)-([^\\.]+)\\.([^\\.]+)\\.log",
        engine: "Perl Regexp",
        url: "https://github.com/apache/spamassassin/blob/1b0e6cbed712745b9f564d71e0a2771e2d988a3b/masses/logs-to-corpus-report",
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
        index: 1956usize,
        id: "ca1855ff9f7c441c",
        pattern: "(FlyFlow|flyflow|baiduboxapp)/(\\d+)\\.(\\d+)(?:\\.(\\d+)|)(?:\\.(\\d+)|)",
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
        index: 3068usize,
        id: "ad8e64cb27187352",
        pattern: "(ham|nonspam|spam)-([^\\.]+)\\.log",
        engine: "Perl Regexp",
        url: "https://github.com/apache/spamassassin/blob/1b0e6cbed712745b9f564d71e0a2771e2d988a3b/masses/logs-to-corpus-report",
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
        index: 3190usize,
        id: "aef4f9ac06958e79",
        pattern: "(src|onerror|alt)=\"([^\"]*?)\"",
        engine: "PHP PCRE2",
        url: "https://github.com/symfony/symfony/blob/93fcc92c8bf9b9e444da19e2e24d801d39634bde/src/Symfony/Component/HttpKernel/HttpCache/Esi.php",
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
        index: 1897usize,
        id: "32530d9ea651f05c",
        pattern: "(Collector|Explorer|Workforce)-(?:Android|iOS)-(\\d+)\\.(\\d+)(?:\\.(\\d+)|)",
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
        index: 3094usize,
        id: "d296f0bd46347946",
        pattern: "(iPod|iPod touch|iPhone|iPad).{0,200} Safari",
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
        index: 1887usize,
        id: "aa4644735e2ef2fe",
        pattern: "(Chimera|SeaMonkey|Camino|Waterfox)/(\\d+)\\.(\\d+)\\.?([ab]?\\d+[a-z]*|)",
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
        index: 3095usize,
        id: "03f4a186b724079a",
        pattern: "(iPod|iPod touch|iPhone|iPad);.{0,30}CPU.{0,30}OS[ +](\\d+)_(\\d+)(?:_(\\d+)|).{0,30} AppleNews\\/\\d+\\.\\d+(?:\\.\\d+|)",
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
        index: 3022usize,
        id: "ae0a4c613e2a8ac5",
        pattern: "(chrome|khtml|version|msie|rv:)(\\s*|\\/)([0-9.]+)",
        engine: "PHP PCRE2",
        url: "https://github.com/roundcube/roundcubemail/blob/3283b0e9e86f38e73d8f3736857d48ab9c175867/program/lib/Roundcube/rcube_browser.php",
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
        index: 2006usize,
        id: "cf312a0344c18baf",
        pattern: "(LG Player|Doppler|FancyMusic|MediaMonkey|Clementine) (\\d+)\\.(\\d+)\\.?([^.\\s]+|)\\.?([^.\\s]+|)",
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
        index: 3008usize,
        id: "6ba894b5831c1f33",
        pattern: "(avg|count|min|max|group_concat|sum)\\s*\\(",
        engine: "PHP PCRE2",
        url: "https://github.com/PrestaShop/PrestaShop/blob/240824bcc7d68af4651202816394296651ab013d/tools/profiling/Profiler.php",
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
        index: 822usize,
        id: "2f38188d1f6f9b17",
        pattern: "(==|>=|>|<=|<|!=)\\s",
        engine: "Perl Regexp",
        url: "https://github.com/miyagawa/cpanminus/blob/c146b5b5f3426f9c957db929e39703ec5e1ec9a9/App-cpanminus/fatlib/CPAN/Meta/Requirements.pm",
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
        index: 3096usize,
        id: "a899cf0f144d9eae",
        pattern: "(iRider|Crazy Browser|SkipStone|iCab|Lunascape|Sleipnir|Maemo Browser) (\\d+)\\.(\\d+)\\.(\\d+)",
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
        index: 3082usize,
        id: "6f0ab09a3290566d",
        pattern: "(iCab|Lunascape|Opera|Android|Jasmine|Polaris|Microsoft SkyDriveSync|The Bat!) (\\d+)(?:\\.(\\d+)|)(?:\\.(\\d+)|)",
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
        index: 2996usize,
        id: "a2a765843e29bf57",
        pattern: "(alert|prompt|confirm|cmd|passthru|eval|exec|expression|system|fopen|fsockopen|file|file_get_contents|readfile|unlink)(\\s*)`(.*?)`",
        engine: "PHP PCRE2",
        url: "https://github.com/bcit-ci/CodeIgniter/blob/3658d731eaabe6117298a105ffb5b9dd59e190ce/system/core/Security.php",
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
        index: 2995usize,
        id: "e00277c7a1686838",
        pattern: "(alert|prompt|confirm|cmd|passthru|eval|exec|expression|system|fopen|fsockopen|file|file_get_contents|readfile|unlink)(\\s*)\\((.*?)\\)",
        engine: "PHP PCRE2",
        url: "https://github.com/bcit-ci/CodeIgniter/blob/3658d731eaabe6117298a105ffb5b9dd59e190ce/system/core/Security.php",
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
        index: 1962usize,
        id: "af0b97db86f553ba",
        pattern: "(Google-HTTP-Java-Client|Apache-HttpClient|PostmanRuntime|Go-http-client|scalaj-http|http%20client|Python-urllib|HttpMonitor|TLSProber|WinHTTP|JNLP|okhttp|aihttp|reqwest|axios|unirest-(?:java|python|ruby|nodejs|php|net))(?:[ /](\\d+)(?:\\.(\\d+)|)(?:\\.(\\d+)|)|)",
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
        index: 3016usize,
        id: "3129466c7d9f3aed",
        pattern: "(bingbot|Bolt|AdobeAIR|Jasmine|IceCat|Skyfire|Midori|Maxthon|Lynx|Arora|IBrowse|Dillo|Camino|Shiira|Fennec|Phoenix|Flock|Netscape|Lunascape|Epiphany|WebPilot|Opera Mini|Opera|NetFront|Netfront|Konqueror|Googlebot|SeaMonkey|Kazehakase|Vienna|Iceape|Iceweasel|IceWeasel|Iron|K-Meleon|Sleipnir|Galeon|GranParadiso|iCab|iTunes|MacAppStore|NetNewsWire|Space Bison|Stainless|Orca|Dolfin|BOLT|Minimo|Tizen Browser|Polaris|Abrowser|Planetweb|ICE Browser|mDolphin|qutebrowser|Otter|QupZilla|MailBar|kmail2|YahooMobileMail|ExchangeWebServices|ExchangeServicesClient|Dragon|Outlook-iOS-Android)/(\\d+)\\.(\\d+)(?:\\.(\\d+)|)",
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
        index: 5374usize,
        id: "520ee537f586051a",
        pattern: "['\"](\\w|\\\\x?[0-9a-f]{2,3})[\\\\x0-9a-f]{2,20}\\\\\\d{1,3}[\\\\x0-9a-f]{2,20}\\\\x[0-9a-f]{2}\\\\",
        engine: "YARA regex",
        url: "https://github.com/Neo23x0/signature-base/blob/e737ebd96c27a52ee99485d4d3e02e9c256d1d3a/yara/gen_webshells.yar",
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
        index: 5824usize,
        id: "333a3a366f90bbc7",
        pattern: "[\\x0a\\x0d](IconFile|(Base|)URL)[^\\x0d=]+",
        engine: "YARA regex",
        url: "https://github.com/Neo23x0/signature-base/blob/e737ebd96c27a52ee99485d4d3e02e9c256d1d3a/yara/gen_url_persitence.yar",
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
        index: 5825usize,
        id: "811f79415bb53198",
        pattern: "[\\x0a\\x0d](IconFile|(Base|)URL)\\s*=[^\\x0d]*(powershell|cmd|certutil|mshta|wscript|cscript|rundll32|wmic|regsvr32|msbuild)(\\.exe|)[^\\x0d]{2,50}\\x0d",
        engine: "YARA regex",
        url: "https://github.com/Neo23x0/signature-base/blob/e737ebd96c27a52ee99485d4d3e02e9c256d1d3a/yara/gen_url_persitence.yar",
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
        index: 5826usize,
        id: "02e8b5fe41f2a8f2",
        pattern: "[\\x0a\\x0d](IconFile|(Base|)URL)\\s*=[^\\x0d]*script:",
        engine: "YARA regex",
        url: "https://github.com/Neo23x0/signature-base/blob/e737ebd96c27a52ee99485d4d3e02e9c256d1d3a/yara/gen_url_persitence.yar",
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
        index: 5827usize,
        id: "96d9bad8bc3e8876",
        pattern: "[\\x0a\\x0d](IconFile|(Base|)URL)\\s*=\\s*\\/\\/[A-Za-z0-9]",
        engine: "YARA regex",
        url: "https://github.com/Neo23x0/signature-base/blob/e737ebd96c27a52ee99485d4d3e02e9c256d1d3a/yara/gen_url_persitence.yar",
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
        index: 5823usize,
        id: "7124197c7ab6addb",
        pattern: "[\\x0a\\x0d](Base|)URL\\s*=\\s*(https?|file):\\/\\/",
        engine: "YARA regex",
        url: "https://github.com/Neo23x0/signature-base/blob/e737ebd96c27a52ee99485d4d3e02e9c256d1d3a/yara/gen_url_persitence.yar",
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
        index: 5555usize,
        id: "06798d0dbff3b6c6",
        pattern: "[?&](p|page_id|attachment_id)=(\\d+)",
        engine: "PHP PCRE2",
        url: "https://github.com/WordPress/wordpress-develop/blob/3f5fdc537810c3b11f8084f3d35398edad5f8f35/src/wp-includes/rewrite.php",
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
        index: 5537usize,
        id: "55473e68770f9efa",
        pattern: "[;:] {0,2}(L-\\d+[A-Z]|LGL\\d+[A-Z]?)(?:/V\\d+|) {0,2}(?:Build|[;\\)])",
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
        index: 5829usize,
        id: "bdf4b7d1f087dac6",
        pattern: "[\\x0a\\x0d]IconFile=[^\\x0d]*\\.(dll|exe|ico)\\x0d",
        engine: "YARA regex",
        url: "https://github.com/Neo23x0/signature-base/blob/e737ebd96c27a52ee99485d4d3e02e9c256d1d3a/yara/gen_url_persitence.yar",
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
        index: 5536usize,
        id: "602b820c6ae1c66d",
        pattern: "[;,] (?:Vodafone |)(SmartTab) ?(II) ?(\\d+) Build/",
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
        index: 930usize,
        id: "f2b5469a1977893a",
        pattern: "(?:[._-](?i:bin|dist|stable|src|sources?|final|full))",
        engine: "Ruby Onigmo",
        url: "https://github.com/Homebrew/brew/blob/129222b69eba9db6099742c4d1fd3ff49866b452/Library/Homebrew/version.rb",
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
        index: 933usize,
        id: "161b37dd0d74ef6d",
        pattern: "(?:[0-9]+)(?:[a-zA-Z]{2}\\s+|%\\s+|\\s+)",
        engine: "PHP PCRE2",
        url: "https://github.com/squizlabs/PHP_CodeSniffer/blob/c6c65ca0dc8608ba87631523b97b2f8d5351a854/src/Standards/Squiz/Sniffs/CSS/ShorthandSizeSniff.php",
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
        index: 8305usize,
        id: "50733be565cdffba",
        pattern: "\\s+(as|is)\\s+",
        engine: "Oniguruma (TextMate grammar)",
        url: "https://github.com/vlang/vscode-vlang/blob/cd91c608ea6852ec2f258a3552d27d65f665f470/syntaxes/v.tmLanguage.json",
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
    fn setup_native_fcf5d171f78a2ddf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_FCF5D171F78A2DDF,
        GROUP_NAME,
        "count_pcre_namoroka_shiretoko_minefield_fcf5d171f78a2ddf"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_fcf5d171f78a2ddf)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_fcf5d171f78a2ddf)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_fcf5d171f78a2ddf)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_fcf5d171f78a2ddf)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_fcf5d171f78a2ddf)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_fcf5d171f78a2ddf)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_fcf5d171f78a2ddf)]
    #[bench::zero_run(args = (7usize), setup = setup_native_fcf5d171f78a2ddf)]
    #[bench::space_run(args = (8usize), setup = setup_native_fcf5d171f78a2ddf)]
    #[bench::newline_run(args = (9usize), setup = setup_native_fcf5d171f78a2ddf)]
    #[bench::alternating(args = (10usize), setup = setup_native_fcf5d171f78a2ddf)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_fcf5d171f78a2ddf)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_fcf5d171f78a2ddf)]
    fn native_fcf5d171f78a2ddf(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_fcf5d171f78a2ddf"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_fcf5d171f78a2ddf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_FCF5D171F78A2DDF,
        GROUP_NAME,
        "count_rust_namoroka_shiretoko_minefield_fcf5d171f78a2ddf"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_fcf5d171f78a2ddf)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_fcf5d171f78a2ddf)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_fcf5d171f78a2ddf)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_fcf5d171f78a2ddf)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_fcf5d171f78a2ddf)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_fcf5d171f78a2ddf)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_fcf5d171f78a2ddf)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_fcf5d171f78a2ddf)]
    #[bench::space_run(args = (8usize), setup = setup_rust_fcf5d171f78a2ddf)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_fcf5d171f78a2ddf)]
    #[bench::alternating(args = (10usize), setup = setup_rust_fcf5d171f78a2ddf)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_fcf5d171f78a2ddf)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_fcf5d171f78a2ddf)]
    fn rust_fcf5d171f78a2ddf(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_fcf5d171f78a2ddf"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_fcf5d171f78a2ddf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FCF5D171F78A2DDF,
        GROUP_NAME,
        "count_rust_namoroka_shiretoko_minefield_fcf5d171f78a2ddf"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_fcf5d171f78a2ddf)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_fcf5d171f78a2ddf)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_fcf5d171f78a2ddf)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_fcf5d171f78a2ddf)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_fcf5d171f78a2ddf)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_fcf5d171f78a2ddf)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_fcf5d171f78a2ddf)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_fcf5d171f78a2ddf)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_fcf5d171f78a2ddf)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_fcf5d171f78a2ddf)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_fcf5d171f78a2ddf)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_fcf5d171f78a2ddf)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_fcf5d171f78a2ddf)]
    fn reference_fcf5d171f78a2ddf(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_fcf5d171f78a2ddf"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b5eb59dda424b2e6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B5EB59DDA424B2E6,
        GROUP_NAME,
        "count_rust_ham_nonspam_spam_log_b5eb59dda424b2e6"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b5eb59dda424b2e6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b5eb59dda424b2e6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b5eb59dda424b2e6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b5eb59dda424b2e6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b5eb59dda424b2e6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b5eb59dda424b2e6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b5eb59dda424b2e6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b5eb59dda424b2e6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b5eb59dda424b2e6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b5eb59dda424b2e6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b5eb59dda424b2e6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b5eb59dda424b2e6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b5eb59dda424b2e6)]
    fn rust_b5eb59dda424b2e6(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b5eb59dda424b2e6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b5eb59dda424b2e6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B5EB59DDA424B2E6,
        GROUP_NAME,
        "count_rust_ham_nonspam_spam_log_b5eb59dda424b2e6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b5eb59dda424b2e6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b5eb59dda424b2e6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b5eb59dda424b2e6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b5eb59dda424b2e6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b5eb59dda424b2e6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b5eb59dda424b2e6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b5eb59dda424b2e6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b5eb59dda424b2e6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b5eb59dda424b2e6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b5eb59dda424b2e6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b5eb59dda424b2e6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b5eb59dda424b2e6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b5eb59dda424b2e6)]
    fn reference_b5eb59dda424b2e6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b5eb59dda424b2e6"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ca1855ff9f7c441c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_CA1855FF9F7C441C,
        GROUP_NAME,
        "count_pcre_flyflow_flyflow_baiduboxapp_ca1855ff9f7c441c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ca1855ff9f7c441c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ca1855ff9f7c441c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ca1855ff9f7c441c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ca1855ff9f7c441c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ca1855ff9f7c441c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ca1855ff9f7c441c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ca1855ff9f7c441c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ca1855ff9f7c441c)]
    #[bench::space_run(args = (8usize), setup = setup_native_ca1855ff9f7c441c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ca1855ff9f7c441c)]
    #[bench::alternating(args = (10usize), setup = setup_native_ca1855ff9f7c441c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ca1855ff9f7c441c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ca1855ff9f7c441c)]
    fn native_ca1855ff9f7c441c(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ca1855ff9f7c441c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ca1855ff9f7c441c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_CA1855FF9F7C441C,
        GROUP_NAME,
        "count_rust_flyflow_flyflow_baiduboxapp_ca1855ff9f7c441c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ca1855ff9f7c441c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ca1855ff9f7c441c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ca1855ff9f7c441c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ca1855ff9f7c441c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ca1855ff9f7c441c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ca1855ff9f7c441c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ca1855ff9f7c441c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ca1855ff9f7c441c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ca1855ff9f7c441c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ca1855ff9f7c441c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ca1855ff9f7c441c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ca1855ff9f7c441c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ca1855ff9f7c441c)]
    fn rust_ca1855ff9f7c441c(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ca1855ff9f7c441c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ca1855ff9f7c441c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CA1855FF9F7C441C,
        GROUP_NAME,
        "count_rust_flyflow_flyflow_baiduboxapp_ca1855ff9f7c441c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ca1855ff9f7c441c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ca1855ff9f7c441c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ca1855ff9f7c441c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ca1855ff9f7c441c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ca1855ff9f7c441c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ca1855ff9f7c441c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ca1855ff9f7c441c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ca1855ff9f7c441c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ca1855ff9f7c441c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ca1855ff9f7c441c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ca1855ff9f7c441c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ca1855ff9f7c441c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ca1855ff9f7c441c)]
    fn reference_ca1855ff9f7c441c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ca1855ff9f7c441c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ad8e64cb27187352(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_AD8E64CB27187352,
        GROUP_NAME,
        "count_rust_ham_nonspam_spam_log_ad8e64cb27187352"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ad8e64cb27187352)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ad8e64cb27187352)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ad8e64cb27187352)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ad8e64cb27187352)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ad8e64cb27187352)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ad8e64cb27187352)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ad8e64cb27187352)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ad8e64cb27187352)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ad8e64cb27187352)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ad8e64cb27187352)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ad8e64cb27187352)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ad8e64cb27187352)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ad8e64cb27187352)]
    fn rust_ad8e64cb27187352(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ad8e64cb27187352"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ad8e64cb27187352(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_AD8E64CB27187352,
        GROUP_NAME,
        "count_rust_ham_nonspam_spam_log_ad8e64cb27187352"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ad8e64cb27187352)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ad8e64cb27187352)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ad8e64cb27187352)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ad8e64cb27187352)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ad8e64cb27187352)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ad8e64cb27187352)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ad8e64cb27187352)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ad8e64cb27187352)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ad8e64cb27187352)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ad8e64cb27187352)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ad8e64cb27187352)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ad8e64cb27187352)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ad8e64cb27187352)]
    fn reference_ad8e64cb27187352(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ad8e64cb27187352"
        );
        std::hint::black_box(result)
    }
    fn setup_native_aef4f9ac06958e79(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_AEF4F9AC06958E79,
        GROUP_NAME,
        "count_pcre_src_onerror_alt_aef4f9ac06958e79"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_aef4f9ac06958e79)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_aef4f9ac06958e79)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_aef4f9ac06958e79)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_aef4f9ac06958e79)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_aef4f9ac06958e79)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_aef4f9ac06958e79)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_aef4f9ac06958e79)]
    #[bench::zero_run(args = (7usize), setup = setup_native_aef4f9ac06958e79)]
    #[bench::space_run(args = (8usize), setup = setup_native_aef4f9ac06958e79)]
    #[bench::newline_run(args = (9usize), setup = setup_native_aef4f9ac06958e79)]
    #[bench::alternating(args = (10usize), setup = setup_native_aef4f9ac06958e79)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_aef4f9ac06958e79)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_aef4f9ac06958e79)]
    fn native_aef4f9ac06958e79(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_aef4f9ac06958e79"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_aef4f9ac06958e79(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_AEF4F9AC06958E79,
        GROUP_NAME,
        "count_rust_src_onerror_alt_aef4f9ac06958e79"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_aef4f9ac06958e79)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_aef4f9ac06958e79)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_aef4f9ac06958e79)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_aef4f9ac06958e79)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_aef4f9ac06958e79)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_aef4f9ac06958e79)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_aef4f9ac06958e79)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_aef4f9ac06958e79)]
    #[bench::space_run(args = (8usize), setup = setup_rust_aef4f9ac06958e79)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_aef4f9ac06958e79)]
    #[bench::alternating(args = (10usize), setup = setup_rust_aef4f9ac06958e79)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_aef4f9ac06958e79)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_aef4f9ac06958e79)]
    fn rust_aef4f9ac06958e79(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_aef4f9ac06958e79"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_aef4f9ac06958e79(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_AEF4F9AC06958E79,
        GROUP_NAME,
        "count_rust_src_onerror_alt_aef4f9ac06958e79"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_aef4f9ac06958e79)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_aef4f9ac06958e79)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_aef4f9ac06958e79)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_aef4f9ac06958e79)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_aef4f9ac06958e79)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_aef4f9ac06958e79)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_aef4f9ac06958e79)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_aef4f9ac06958e79)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_aef4f9ac06958e79)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_aef4f9ac06958e79)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_aef4f9ac06958e79)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_aef4f9ac06958e79)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_aef4f9ac06958e79)]
    fn reference_aef4f9ac06958e79(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_aef4f9ac06958e79"
        );
        std::hint::black_box(result)
    }
    fn setup_native_32530d9ea651f05c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_32530D9EA651F05C,
        GROUP_NAME,
        "count_pcre_collector_explorer_workforce_32530d9ea651f05c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_32530d9ea651f05c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_32530d9ea651f05c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_32530d9ea651f05c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_32530d9ea651f05c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_32530d9ea651f05c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_32530d9ea651f05c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_32530d9ea651f05c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_32530d9ea651f05c)]
    #[bench::space_run(args = (8usize), setup = setup_native_32530d9ea651f05c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_32530d9ea651f05c)]
    #[bench::alternating(args = (10usize), setup = setup_native_32530d9ea651f05c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_32530d9ea651f05c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_32530d9ea651f05c)]
    fn native_32530d9ea651f05c(input: support::Input) -> usize {
        let result = native_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_32530d9ea651f05c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_32530d9ea651f05c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_32530D9EA651F05C,
        GROUP_NAME,
        "count_rust_collector_explorer_workforce_32530d9ea651f05c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_32530d9ea651f05c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_32530d9ea651f05c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_32530d9ea651f05c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_32530d9ea651f05c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_32530d9ea651f05c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_32530d9ea651f05c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_32530d9ea651f05c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_32530d9ea651f05c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_32530d9ea651f05c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_32530d9ea651f05c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_32530d9ea651f05c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_32530d9ea651f05c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_32530d9ea651f05c)]
    fn rust_32530d9ea651f05c(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_32530d9ea651f05c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_32530d9ea651f05c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_32530D9EA651F05C,
        GROUP_NAME,
        "count_rust_collector_explorer_workforce_32530d9ea651f05c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_32530d9ea651f05c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_32530d9ea651f05c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_32530d9ea651f05c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_32530d9ea651f05c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_32530d9ea651f05c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_32530d9ea651f05c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_32530d9ea651f05c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_32530d9ea651f05c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_32530d9ea651f05c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_32530d9ea651f05c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_32530d9ea651f05c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_32530d9ea651f05c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_32530d9ea651f05c)]
    fn reference_32530d9ea651f05c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_32530d9ea651f05c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d296f0bd46347946(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D296F0BD46347946,
        GROUP_NAME,
        "count_pcre_ipod_ipod_touch_iphone_d296f0bd46347946"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d296f0bd46347946)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d296f0bd46347946)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d296f0bd46347946)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d296f0bd46347946)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d296f0bd46347946)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d296f0bd46347946)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d296f0bd46347946)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d296f0bd46347946)]
    #[bench::space_run(args = (8usize), setup = setup_native_d296f0bd46347946)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d296f0bd46347946)]
    #[bench::alternating(args = (10usize), setup = setup_native_d296f0bd46347946)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d296f0bd46347946)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d296f0bd46347946)]
    fn native_d296f0bd46347946(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d296f0bd46347946"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d296f0bd46347946(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D296F0BD46347946,
        GROUP_NAME,
        "count_rust_ipod_ipod_touch_iphone_d296f0bd46347946"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d296f0bd46347946)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d296f0bd46347946)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d296f0bd46347946)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d296f0bd46347946)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d296f0bd46347946)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d296f0bd46347946)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d296f0bd46347946)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d296f0bd46347946)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d296f0bd46347946)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d296f0bd46347946)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d296f0bd46347946)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d296f0bd46347946)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d296f0bd46347946)]
    fn rust_d296f0bd46347946(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d296f0bd46347946"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d296f0bd46347946(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D296F0BD46347946,
        GROUP_NAME,
        "count_rust_ipod_ipod_touch_iphone_d296f0bd46347946"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d296f0bd46347946)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d296f0bd46347946)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d296f0bd46347946)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d296f0bd46347946)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d296f0bd46347946)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d296f0bd46347946)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d296f0bd46347946)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d296f0bd46347946)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d296f0bd46347946)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d296f0bd46347946)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d296f0bd46347946)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d296f0bd46347946)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d296f0bd46347946)]
    fn reference_d296f0bd46347946(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d296f0bd46347946"
        );
        std::hint::black_box(result)
    }
    fn setup_native_aa4644735e2ef2fe(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_AA4644735E2EF2FE,
        GROUP_NAME,
        "count_pcre_chimera_seamonkey_camino_wat_aa4644735e2ef2fe"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_aa4644735e2ef2fe)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_aa4644735e2ef2fe)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_aa4644735e2ef2fe)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_aa4644735e2ef2fe)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_aa4644735e2ef2fe)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_aa4644735e2ef2fe)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_aa4644735e2ef2fe)]
    #[bench::zero_run(args = (7usize), setup = setup_native_aa4644735e2ef2fe)]
    #[bench::space_run(args = (8usize), setup = setup_native_aa4644735e2ef2fe)]
    #[bench::newline_run(args = (9usize), setup = setup_native_aa4644735e2ef2fe)]
    #[bench::alternating(args = (10usize), setup = setup_native_aa4644735e2ef2fe)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_aa4644735e2ef2fe)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_aa4644735e2ef2fe)]
    fn native_aa4644735e2ef2fe(input: support::Input) -> usize {
        let result = native_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_aa4644735e2ef2fe"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_aa4644735e2ef2fe(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_AA4644735E2EF2FE,
        GROUP_NAME,
        "count_rust_chimera_seamonkey_camino_wat_aa4644735e2ef2fe"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_aa4644735e2ef2fe)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_aa4644735e2ef2fe)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_aa4644735e2ef2fe)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_aa4644735e2ef2fe)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_aa4644735e2ef2fe)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_aa4644735e2ef2fe)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_aa4644735e2ef2fe)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_aa4644735e2ef2fe)]
    #[bench::space_run(args = (8usize), setup = setup_rust_aa4644735e2ef2fe)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_aa4644735e2ef2fe)]
    #[bench::alternating(args = (10usize), setup = setup_rust_aa4644735e2ef2fe)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_aa4644735e2ef2fe)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_aa4644735e2ef2fe)]
    fn rust_aa4644735e2ef2fe(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_aa4644735e2ef2fe"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_aa4644735e2ef2fe(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_AA4644735E2EF2FE,
        GROUP_NAME,
        "count_rust_chimera_seamonkey_camino_wat_aa4644735e2ef2fe"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_aa4644735e2ef2fe)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_aa4644735e2ef2fe)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_aa4644735e2ef2fe)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_aa4644735e2ef2fe)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_aa4644735e2ef2fe)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_aa4644735e2ef2fe)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_aa4644735e2ef2fe)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_aa4644735e2ef2fe)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_aa4644735e2ef2fe)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_aa4644735e2ef2fe)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_aa4644735e2ef2fe)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_aa4644735e2ef2fe)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_aa4644735e2ef2fe)]
    fn reference_aa4644735e2ef2fe(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_aa4644735e2ef2fe"
        );
        std::hint::black_box(result)
    }
    fn setup_native_03f4a186b724079a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_03F4A186B724079A,
        GROUP_NAME,
        "count_pcre_ipod_ipod_touch_iphone_03f4a186b724079a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_03f4a186b724079a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_03f4a186b724079a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_03f4a186b724079a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_03f4a186b724079a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_03f4a186b724079a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_03f4a186b724079a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_03f4a186b724079a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_03f4a186b724079a)]
    #[bench::space_run(args = (8usize), setup = setup_native_03f4a186b724079a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_03f4a186b724079a)]
    #[bench::alternating(args = (10usize), setup = setup_native_03f4a186b724079a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_03f4a186b724079a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_03f4a186b724079a)]
    fn native_03f4a186b724079a(input: support::Input) -> usize {
        let result = native_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_03f4a186b724079a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_03f4a186b724079a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_03F4A186B724079A,
        GROUP_NAME,
        "count_rust_ipod_ipod_touch_iphone_03f4a186b724079a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_03f4a186b724079a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_03f4a186b724079a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_03f4a186b724079a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_03f4a186b724079a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_03f4a186b724079a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_03f4a186b724079a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_03f4a186b724079a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_03f4a186b724079a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_03f4a186b724079a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_03f4a186b724079a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_03f4a186b724079a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_03f4a186b724079a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_03f4a186b724079a)]
    fn rust_03f4a186b724079a(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_03f4a186b724079a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_03f4a186b724079a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_03F4A186B724079A,
        GROUP_NAME,
        "count_rust_ipod_ipod_touch_iphone_03f4a186b724079a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_03f4a186b724079a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_03f4a186b724079a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_03f4a186b724079a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_03f4a186b724079a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_03f4a186b724079a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_03f4a186b724079a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_03f4a186b724079a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_03f4a186b724079a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_03f4a186b724079a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_03f4a186b724079a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_03f4a186b724079a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_03f4a186b724079a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_03f4a186b724079a)]
    fn reference_03f4a186b724079a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_03f4a186b724079a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ae0a4c613e2a8ac5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_AE0A4C613E2A8AC5,
        GROUP_NAME,
        "count_pcre_chrome_khtml_version_msie_ae0a4c613e2a8ac5"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ae0a4c613e2a8ac5)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ae0a4c613e2a8ac5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ae0a4c613e2a8ac5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ae0a4c613e2a8ac5)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ae0a4c613e2a8ac5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ae0a4c613e2a8ac5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ae0a4c613e2a8ac5)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ae0a4c613e2a8ac5)]
    #[bench::space_run(args = (8usize), setup = setup_native_ae0a4c613e2a8ac5)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ae0a4c613e2a8ac5)]
    #[bench::alternating(args = (10usize), setup = setup_native_ae0a4c613e2a8ac5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ae0a4c613e2a8ac5)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ae0a4c613e2a8ac5)]
    fn native_ae0a4c613e2a8ac5(input: support::Input) -> usize {
        let result = native_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ae0a4c613e2a8ac5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ae0a4c613e2a8ac5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_AE0A4C613E2A8AC5,
        GROUP_NAME,
        "count_rust_chrome_khtml_version_msie_ae0a4c613e2a8ac5"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ae0a4c613e2a8ac5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ae0a4c613e2a8ac5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ae0a4c613e2a8ac5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ae0a4c613e2a8ac5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ae0a4c613e2a8ac5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ae0a4c613e2a8ac5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ae0a4c613e2a8ac5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ae0a4c613e2a8ac5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ae0a4c613e2a8ac5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ae0a4c613e2a8ac5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ae0a4c613e2a8ac5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ae0a4c613e2a8ac5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ae0a4c613e2a8ac5)]
    fn rust_ae0a4c613e2a8ac5(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ae0a4c613e2a8ac5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ae0a4c613e2a8ac5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_AE0A4C613E2A8AC5,
        GROUP_NAME,
        "count_rust_chrome_khtml_version_msie_ae0a4c613e2a8ac5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ae0a4c613e2a8ac5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ae0a4c613e2a8ac5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ae0a4c613e2a8ac5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ae0a4c613e2a8ac5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ae0a4c613e2a8ac5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ae0a4c613e2a8ac5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ae0a4c613e2a8ac5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ae0a4c613e2a8ac5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ae0a4c613e2a8ac5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ae0a4c613e2a8ac5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ae0a4c613e2a8ac5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ae0a4c613e2a8ac5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ae0a4c613e2a8ac5)]
    fn reference_ae0a4c613e2a8ac5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ae0a4c613e2a8ac5"
        );
        std::hint::black_box(result)
    }
    fn setup_native_cf312a0344c18baf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_CF312A0344C18BAF,
        GROUP_NAME,
        "count_pcre_lg_player_doppler_fancymusic_cf312a0344c18baf"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_cf312a0344c18baf)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_cf312a0344c18baf)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_cf312a0344c18baf)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_cf312a0344c18baf)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_cf312a0344c18baf)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_cf312a0344c18baf)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_cf312a0344c18baf)]
    #[bench::zero_run(args = (7usize), setup = setup_native_cf312a0344c18baf)]
    #[bench::space_run(args = (8usize), setup = setup_native_cf312a0344c18baf)]
    #[bench::newline_run(args = (9usize), setup = setup_native_cf312a0344c18baf)]
    #[bench::alternating(args = (10usize), setup = setup_native_cf312a0344c18baf)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_cf312a0344c18baf)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_cf312a0344c18baf)]
    fn native_cf312a0344c18baf(input: support::Input) -> usize {
        let result = native_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_cf312a0344c18baf"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_cf312a0344c18baf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_CF312A0344C18BAF,
        GROUP_NAME,
        "count_rust_lg_player_doppler_fancymusic_cf312a0344c18baf"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_cf312a0344c18baf)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_cf312a0344c18baf)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_cf312a0344c18baf)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_cf312a0344c18baf)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_cf312a0344c18baf)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_cf312a0344c18baf)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_cf312a0344c18baf)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_cf312a0344c18baf)]
    #[bench::space_run(args = (8usize), setup = setup_rust_cf312a0344c18baf)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_cf312a0344c18baf)]
    #[bench::alternating(args = (10usize), setup = setup_rust_cf312a0344c18baf)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_cf312a0344c18baf)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_cf312a0344c18baf)]
    fn rust_cf312a0344c18baf(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_cf312a0344c18baf"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_cf312a0344c18baf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CF312A0344C18BAF,
        GROUP_NAME,
        "count_rust_lg_player_doppler_fancymusic_cf312a0344c18baf"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_cf312a0344c18baf)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_cf312a0344c18baf)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_cf312a0344c18baf)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_cf312a0344c18baf)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_cf312a0344c18baf)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_cf312a0344c18baf)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_cf312a0344c18baf)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_cf312a0344c18baf)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_cf312a0344c18baf)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_cf312a0344c18baf)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_cf312a0344c18baf)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_cf312a0344c18baf)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_cf312a0344c18baf)]
    fn reference_cf312a0344c18baf(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_cf312a0344c18baf"
        );
        std::hint::black_box(result)
    }
    fn setup_native_6ba894b5831c1f33(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_6BA894B5831C1F33,
        GROUP_NAME,
        "count_pcre_avg_count_min_max_6ba894b5831c1f33"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_6ba894b5831c1f33)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_6ba894b5831c1f33)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_6ba894b5831c1f33)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_6ba894b5831c1f33)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_6ba894b5831c1f33)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_6ba894b5831c1f33)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_6ba894b5831c1f33)]
    #[bench::zero_run(args = (7usize), setup = setup_native_6ba894b5831c1f33)]
    #[bench::space_run(args = (8usize), setup = setup_native_6ba894b5831c1f33)]
    #[bench::newline_run(args = (9usize), setup = setup_native_6ba894b5831c1f33)]
    #[bench::alternating(args = (10usize), setup = setup_native_6ba894b5831c1f33)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_6ba894b5831c1f33)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_6ba894b5831c1f33)]
    fn native_6ba894b5831c1f33(input: support::Input) -> usize {
        let result = native_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_6ba894b5831c1f33"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6ba894b5831c1f33(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6BA894B5831C1F33,
        GROUP_NAME,
        "count_rust_avg_count_min_max_6ba894b5831c1f33"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6ba894b5831c1f33)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6ba894b5831c1f33)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6ba894b5831c1f33)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6ba894b5831c1f33)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6ba894b5831c1f33)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6ba894b5831c1f33)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6ba894b5831c1f33)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6ba894b5831c1f33)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6ba894b5831c1f33)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6ba894b5831c1f33)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6ba894b5831c1f33)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6ba894b5831c1f33)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6ba894b5831c1f33)]
    fn rust_6ba894b5831c1f33(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6ba894b5831c1f33"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6ba894b5831c1f33(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6BA894B5831C1F33,
        GROUP_NAME,
        "count_rust_avg_count_min_max_6ba894b5831c1f33"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6ba894b5831c1f33)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6ba894b5831c1f33)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6ba894b5831c1f33)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6ba894b5831c1f33)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6ba894b5831c1f33)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6ba894b5831c1f33)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6ba894b5831c1f33)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6ba894b5831c1f33)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6ba894b5831c1f33)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6ba894b5831c1f33)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6ba894b5831c1f33)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6ba894b5831c1f33)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6ba894b5831c1f33)]
    fn reference_6ba894b5831c1f33(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6ba894b5831c1f33"
        );
        std::hint::black_box(result)
    }
    fn setup_native_2f38188d1f6f9b17(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_2F38188D1F6F9B17, GROUP_NAME, "count_pcre_s_2f38188d1f6f9b17")]
    #[bench::empty(args = (0usize), setup = setup_native_2f38188d1f6f9b17)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_2f38188d1f6f9b17)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_2f38188d1f6f9b17)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_2f38188d1f6f9b17)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_2f38188d1f6f9b17)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_2f38188d1f6f9b17)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_2f38188d1f6f9b17)]
    #[bench::zero_run(args = (7usize), setup = setup_native_2f38188d1f6f9b17)]
    #[bench::space_run(args = (8usize), setup = setup_native_2f38188d1f6f9b17)]
    #[bench::newline_run(args = (9usize), setup = setup_native_2f38188d1f6f9b17)]
    #[bench::alternating(args = (10usize), setup = setup_native_2f38188d1f6f9b17)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_2f38188d1f6f9b17)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_2f38188d1f6f9b17)]
    fn native_2f38188d1f6f9b17(input: support::Input) -> usize {
        let result = native_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_2f38188d1f6f9b17"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2f38188d1f6f9b17(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_2F38188D1F6F9B17, GROUP_NAME, "count_rust_s_2f38188d1f6f9b17")]
    #[bench::empty(args = (0usize), setup = setup_rust_2f38188d1f6f9b17)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2f38188d1f6f9b17)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2f38188d1f6f9b17)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2f38188d1f6f9b17)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2f38188d1f6f9b17)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2f38188d1f6f9b17)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2f38188d1f6f9b17)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2f38188d1f6f9b17)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2f38188d1f6f9b17)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2f38188d1f6f9b17)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2f38188d1f6f9b17)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2f38188d1f6f9b17)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2f38188d1f6f9b17)]
    fn rust_2f38188d1f6f9b17(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2f38188d1f6f9b17"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2f38188d1f6f9b17(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2F38188D1F6F9B17,
        GROUP_NAME,
        "count_rust_s_2f38188d1f6f9b17"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2f38188d1f6f9b17)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2f38188d1f6f9b17)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2f38188d1f6f9b17)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2f38188d1f6f9b17)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2f38188d1f6f9b17)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2f38188d1f6f9b17)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2f38188d1f6f9b17)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2f38188d1f6f9b17)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2f38188d1f6f9b17)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2f38188d1f6f9b17)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2f38188d1f6f9b17)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2f38188d1f6f9b17)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2f38188d1f6f9b17)]
    fn reference_2f38188d1f6f9b17(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2f38188d1f6f9b17"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a899cf0f144d9eae(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A899CF0F144D9EAE,
        GROUP_NAME,
        "count_pcre_irider_crazy_browser_skipsto_a899cf0f144d9eae"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a899cf0f144d9eae)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a899cf0f144d9eae)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a899cf0f144d9eae)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a899cf0f144d9eae)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a899cf0f144d9eae)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a899cf0f144d9eae)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a899cf0f144d9eae)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a899cf0f144d9eae)]
    #[bench::space_run(args = (8usize), setup = setup_native_a899cf0f144d9eae)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a899cf0f144d9eae)]
    #[bench::alternating(args = (10usize), setup = setup_native_a899cf0f144d9eae)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a899cf0f144d9eae)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a899cf0f144d9eae)]
    fn native_a899cf0f144d9eae(input: support::Input) -> usize {
        let result = native_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a899cf0f144d9eae"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a899cf0f144d9eae(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A899CF0F144D9EAE,
        GROUP_NAME,
        "count_rust_irider_crazy_browser_skipsto_a899cf0f144d9eae"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a899cf0f144d9eae)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a899cf0f144d9eae)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a899cf0f144d9eae)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a899cf0f144d9eae)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a899cf0f144d9eae)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a899cf0f144d9eae)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a899cf0f144d9eae)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a899cf0f144d9eae)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a899cf0f144d9eae)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a899cf0f144d9eae)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a899cf0f144d9eae)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a899cf0f144d9eae)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a899cf0f144d9eae)]
    fn rust_a899cf0f144d9eae(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a899cf0f144d9eae"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a899cf0f144d9eae(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A899CF0F144D9EAE,
        GROUP_NAME,
        "count_rust_irider_crazy_browser_skipsto_a899cf0f144d9eae"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a899cf0f144d9eae)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a899cf0f144d9eae)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a899cf0f144d9eae)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a899cf0f144d9eae)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a899cf0f144d9eae)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a899cf0f144d9eae)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a899cf0f144d9eae)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a899cf0f144d9eae)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a899cf0f144d9eae)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a899cf0f144d9eae)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a899cf0f144d9eae)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a899cf0f144d9eae)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a899cf0f144d9eae)]
    fn reference_a899cf0f144d9eae(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a899cf0f144d9eae"
        );
        std::hint::black_box(result)
    }
    fn setup_native_6f0ab09a3290566d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_6F0AB09A3290566D,
        GROUP_NAME,
        "count_pcre_icab_lunascape_opera_android_6f0ab09a3290566d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_6f0ab09a3290566d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_6f0ab09a3290566d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_6f0ab09a3290566d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_6f0ab09a3290566d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_6f0ab09a3290566d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_6f0ab09a3290566d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_6f0ab09a3290566d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_6f0ab09a3290566d)]
    #[bench::space_run(args = (8usize), setup = setup_native_6f0ab09a3290566d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_6f0ab09a3290566d)]
    #[bench::alternating(args = (10usize), setup = setup_native_6f0ab09a3290566d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_6f0ab09a3290566d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_6f0ab09a3290566d)]
    fn native_6f0ab09a3290566d(input: support::Input) -> usize {
        let result = native_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_6f0ab09a3290566d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6f0ab09a3290566d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6F0AB09A3290566D,
        GROUP_NAME,
        "count_rust_icab_lunascape_opera_android_6f0ab09a3290566d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6f0ab09a3290566d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6f0ab09a3290566d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6f0ab09a3290566d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6f0ab09a3290566d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6f0ab09a3290566d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6f0ab09a3290566d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6f0ab09a3290566d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6f0ab09a3290566d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6f0ab09a3290566d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6f0ab09a3290566d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6f0ab09a3290566d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6f0ab09a3290566d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6f0ab09a3290566d)]
    fn rust_6f0ab09a3290566d(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6f0ab09a3290566d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6f0ab09a3290566d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6F0AB09A3290566D,
        GROUP_NAME,
        "count_rust_icab_lunascape_opera_android_6f0ab09a3290566d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6f0ab09a3290566d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6f0ab09a3290566d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6f0ab09a3290566d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6f0ab09a3290566d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6f0ab09a3290566d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6f0ab09a3290566d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6f0ab09a3290566d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6f0ab09a3290566d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6f0ab09a3290566d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6f0ab09a3290566d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6f0ab09a3290566d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6f0ab09a3290566d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6f0ab09a3290566d)]
    fn reference_6f0ab09a3290566d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6f0ab09a3290566d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a2a765843e29bf57(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A2A765843E29BF57,
        GROUP_NAME,
        "count_pcre_alert_prompt_confirm_cmd_a2a765843e29bf57"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a2a765843e29bf57)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a2a765843e29bf57)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a2a765843e29bf57)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a2a765843e29bf57)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a2a765843e29bf57)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a2a765843e29bf57)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a2a765843e29bf57)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a2a765843e29bf57)]
    #[bench::space_run(args = (8usize), setup = setup_native_a2a765843e29bf57)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a2a765843e29bf57)]
    #[bench::alternating(args = (10usize), setup = setup_native_a2a765843e29bf57)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a2a765843e29bf57)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a2a765843e29bf57)]
    fn native_a2a765843e29bf57(input: support::Input) -> usize {
        let result = native_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a2a765843e29bf57"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a2a765843e29bf57(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A2A765843E29BF57,
        GROUP_NAME,
        "count_rust_alert_prompt_confirm_cmd_a2a765843e29bf57"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a2a765843e29bf57)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a2a765843e29bf57)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a2a765843e29bf57)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a2a765843e29bf57)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a2a765843e29bf57)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a2a765843e29bf57)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a2a765843e29bf57)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a2a765843e29bf57)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a2a765843e29bf57)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a2a765843e29bf57)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a2a765843e29bf57)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a2a765843e29bf57)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a2a765843e29bf57)]
    fn rust_a2a765843e29bf57(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a2a765843e29bf57"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a2a765843e29bf57(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A2A765843E29BF57,
        GROUP_NAME,
        "count_rust_alert_prompt_confirm_cmd_a2a765843e29bf57"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a2a765843e29bf57)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a2a765843e29bf57)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a2a765843e29bf57)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a2a765843e29bf57)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a2a765843e29bf57)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a2a765843e29bf57)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a2a765843e29bf57)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a2a765843e29bf57)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a2a765843e29bf57)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a2a765843e29bf57)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a2a765843e29bf57)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a2a765843e29bf57)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a2a765843e29bf57)]
    fn reference_a2a765843e29bf57(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a2a765843e29bf57"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e00277c7a1686838(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E00277C7A1686838,
        GROUP_NAME,
        "count_pcre_alert_prompt_confirm_cmd_e00277c7a1686838"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e00277c7a1686838)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e00277c7a1686838)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e00277c7a1686838)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e00277c7a1686838)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e00277c7a1686838)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e00277c7a1686838)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e00277c7a1686838)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e00277c7a1686838)]
    #[bench::space_run(args = (8usize), setup = setup_native_e00277c7a1686838)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e00277c7a1686838)]
    #[bench::alternating(args = (10usize), setup = setup_native_e00277c7a1686838)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e00277c7a1686838)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e00277c7a1686838)]
    fn native_e00277c7a1686838(input: support::Input) -> usize {
        let result = native_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e00277c7a1686838"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e00277c7a1686838(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E00277C7A1686838,
        GROUP_NAME,
        "count_rust_alert_prompt_confirm_cmd_e00277c7a1686838"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e00277c7a1686838)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e00277c7a1686838)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e00277c7a1686838)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e00277c7a1686838)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e00277c7a1686838)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e00277c7a1686838)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e00277c7a1686838)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e00277c7a1686838)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e00277c7a1686838)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e00277c7a1686838)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e00277c7a1686838)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e00277c7a1686838)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e00277c7a1686838)]
    fn rust_e00277c7a1686838(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e00277c7a1686838"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e00277c7a1686838(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E00277C7A1686838,
        GROUP_NAME,
        "count_rust_alert_prompt_confirm_cmd_e00277c7a1686838"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e00277c7a1686838)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e00277c7a1686838)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e00277c7a1686838)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e00277c7a1686838)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e00277c7a1686838)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e00277c7a1686838)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e00277c7a1686838)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e00277c7a1686838)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e00277c7a1686838)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e00277c7a1686838)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e00277c7a1686838)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e00277c7a1686838)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e00277c7a1686838)]
    fn reference_e00277c7a1686838(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e00277c7a1686838"
        );
        std::hint::black_box(result)
    }
    fn setup_native_af0b97db86f553ba(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_AF0B97DB86F553BA,
        GROUP_NAME,
        "count_pcre_google_http_java_client_af0b97db86f553ba"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_af0b97db86f553ba)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_af0b97db86f553ba)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_af0b97db86f553ba)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_af0b97db86f553ba)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_af0b97db86f553ba)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_af0b97db86f553ba)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_af0b97db86f553ba)]
    #[bench::zero_run(args = (7usize), setup = setup_native_af0b97db86f553ba)]
    #[bench::space_run(args = (8usize), setup = setup_native_af0b97db86f553ba)]
    #[bench::newline_run(args = (9usize), setup = setup_native_af0b97db86f553ba)]
    #[bench::alternating(args = (10usize), setup = setup_native_af0b97db86f553ba)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_af0b97db86f553ba)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_af0b97db86f553ba)]
    fn native_af0b97db86f553ba(input: support::Input) -> usize {
        let result = native_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_af0b97db86f553ba"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_af0b97db86f553ba(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_AF0B97DB86F553BA,
        GROUP_NAME,
        "count_rust_google_http_java_client_af0b97db86f553ba"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_af0b97db86f553ba)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_af0b97db86f553ba)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_af0b97db86f553ba)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_af0b97db86f553ba)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_af0b97db86f553ba)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_af0b97db86f553ba)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_af0b97db86f553ba)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_af0b97db86f553ba)]
    #[bench::space_run(args = (8usize), setup = setup_rust_af0b97db86f553ba)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_af0b97db86f553ba)]
    #[bench::alternating(args = (10usize), setup = setup_rust_af0b97db86f553ba)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_af0b97db86f553ba)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_af0b97db86f553ba)]
    fn rust_af0b97db86f553ba(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_af0b97db86f553ba"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_af0b97db86f553ba(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_AF0B97DB86F553BA,
        GROUP_NAME,
        "count_rust_google_http_java_client_af0b97db86f553ba"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_af0b97db86f553ba)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_af0b97db86f553ba)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_af0b97db86f553ba)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_af0b97db86f553ba)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_af0b97db86f553ba)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_af0b97db86f553ba)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_af0b97db86f553ba)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_af0b97db86f553ba)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_af0b97db86f553ba)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_af0b97db86f553ba)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_af0b97db86f553ba)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_af0b97db86f553ba)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_af0b97db86f553ba)]
    fn reference_af0b97db86f553ba(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_af0b97db86f553ba"
        );
        std::hint::black_box(result)
    }
    fn setup_native_3129466c7d9f3aed(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_3129466C7D9F3AED,
        GROUP_NAME,
        "count_pcre_bingbot_bolt_adobeair_jasmin_3129466c7d9f3aed"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_3129466c7d9f3aed)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_3129466c7d9f3aed)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_3129466c7d9f3aed)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_3129466c7d9f3aed)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_3129466c7d9f3aed)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_3129466c7d9f3aed)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_3129466c7d9f3aed)]
    #[bench::zero_run(args = (7usize), setup = setup_native_3129466c7d9f3aed)]
    #[bench::space_run(args = (8usize), setup = setup_native_3129466c7d9f3aed)]
    #[bench::newline_run(args = (9usize), setup = setup_native_3129466c7d9f3aed)]
    #[bench::alternating(args = (10usize), setup = setup_native_3129466c7d9f3aed)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_3129466c7d9f3aed)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_3129466c7d9f3aed)]
    fn native_3129466c7d9f3aed(input: support::Input) -> usize {
        let result = native_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_3129466c7d9f3aed"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3129466c7d9f3aed(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3129466C7D9F3AED,
        GROUP_NAME,
        "count_rust_bingbot_bolt_adobeair_jasmin_3129466c7d9f3aed"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3129466c7d9f3aed)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3129466c7d9f3aed)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3129466c7d9f3aed)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3129466c7d9f3aed)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3129466c7d9f3aed)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3129466c7d9f3aed)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3129466c7d9f3aed)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3129466c7d9f3aed)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3129466c7d9f3aed)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3129466c7d9f3aed)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3129466c7d9f3aed)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3129466c7d9f3aed)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3129466c7d9f3aed)]
    fn rust_3129466c7d9f3aed(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3129466c7d9f3aed"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3129466c7d9f3aed(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3129466C7D9F3AED,
        GROUP_NAME,
        "count_rust_bingbot_bolt_adobeair_jasmin_3129466c7d9f3aed"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3129466c7d9f3aed)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3129466c7d9f3aed)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3129466c7d9f3aed)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3129466c7d9f3aed)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3129466c7d9f3aed)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3129466c7d9f3aed)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3129466c7d9f3aed)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3129466c7d9f3aed)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3129466c7d9f3aed)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3129466c7d9f3aed)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3129466c7d9f3aed)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3129466c7d9f3aed)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3129466c7d9f3aed)]
    fn reference_3129466c7d9f3aed(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3129466c7d9f3aed"
        );
        std::hint::black_box(result)
    }
    fn setup_native_520ee537f586051a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_520EE537F586051A,
        GROUP_NAME,
        "count_pcre_w_x_0_9a_520ee537f586051a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_520ee537f586051a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_520ee537f586051a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_520ee537f586051a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_520ee537f586051a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_520ee537f586051a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_520ee537f586051a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_520ee537f586051a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_520ee537f586051a)]
    #[bench::space_run(args = (8usize), setup = setup_native_520ee537f586051a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_520ee537f586051a)]
    #[bench::alternating(args = (10usize), setup = setup_native_520ee537f586051a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_520ee537f586051a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_520ee537f586051a)]
    fn native_520ee537f586051a(input: support::Input) -> usize {
        let result = native_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_520ee537f586051a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_520ee537f586051a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_520EE537F586051A,
        GROUP_NAME,
        "count_rust_w_x_0_9a_520ee537f586051a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_520ee537f586051a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_520ee537f586051a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_520ee537f586051a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_520ee537f586051a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_520ee537f586051a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_520ee537f586051a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_520ee537f586051a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_520ee537f586051a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_520ee537f586051a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_520ee537f586051a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_520ee537f586051a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_520ee537f586051a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_520ee537f586051a)]
    fn rust_520ee537f586051a(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_520ee537f586051a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_520ee537f586051a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_520EE537F586051A,
        GROUP_NAME,
        "count_rust_w_x_0_9a_520ee537f586051a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_520ee537f586051a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_520ee537f586051a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_520ee537f586051a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_520ee537f586051a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_520ee537f586051a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_520ee537f586051a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_520ee537f586051a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_520ee537f586051a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_520ee537f586051a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_520ee537f586051a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_520ee537f586051a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_520ee537f586051a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_520ee537f586051a)]
    fn reference_520ee537f586051a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_520ee537f586051a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_333a3a366f90bbc7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_333A3A366F90BBC7,
        GROUP_NAME,
        "count_pcre_x0a_x0d_iconfile_base_333a3a366f90bbc7"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_333a3a366f90bbc7)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_333a3a366f90bbc7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_333a3a366f90bbc7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_333a3a366f90bbc7)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_333a3a366f90bbc7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_333a3a366f90bbc7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_333a3a366f90bbc7)]
    #[bench::zero_run(args = (7usize), setup = setup_native_333a3a366f90bbc7)]
    #[bench::space_run(args = (8usize), setup = setup_native_333a3a366f90bbc7)]
    #[bench::newline_run(args = (9usize), setup = setup_native_333a3a366f90bbc7)]
    #[bench::alternating(args = (10usize), setup = setup_native_333a3a366f90bbc7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_333a3a366f90bbc7)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_333a3a366f90bbc7)]
    fn native_333a3a366f90bbc7(input: support::Input) -> usize {
        let result = native_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_333a3a366f90bbc7"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_333a3a366f90bbc7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_333A3A366F90BBC7,
        GROUP_NAME,
        "count_rust_x0a_x0d_iconfile_base_333a3a366f90bbc7"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_333a3a366f90bbc7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_333a3a366f90bbc7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_333a3a366f90bbc7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_333a3a366f90bbc7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_333a3a366f90bbc7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_333a3a366f90bbc7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_333a3a366f90bbc7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_333a3a366f90bbc7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_333a3a366f90bbc7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_333a3a366f90bbc7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_333a3a366f90bbc7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_333a3a366f90bbc7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_333a3a366f90bbc7)]
    fn rust_333a3a366f90bbc7(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_333a3a366f90bbc7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_333a3a366f90bbc7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_333A3A366F90BBC7,
        GROUP_NAME,
        "count_rust_x0a_x0d_iconfile_base_333a3a366f90bbc7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_333a3a366f90bbc7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_333a3a366f90bbc7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_333a3a366f90bbc7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_333a3a366f90bbc7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_333a3a366f90bbc7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_333a3a366f90bbc7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_333a3a366f90bbc7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_333a3a366f90bbc7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_333a3a366f90bbc7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_333a3a366f90bbc7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_333a3a366f90bbc7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_333a3a366f90bbc7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_333a3a366f90bbc7)]
    fn reference_333a3a366f90bbc7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_333a3a366f90bbc7"
        );
        std::hint::black_box(result)
    }
    fn setup_native_811f79415bb53198(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_811F79415BB53198,
        GROUP_NAME,
        "count_pcre_x0a_x0d_iconfile_base_811f79415bb53198"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_811f79415bb53198)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_811f79415bb53198)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_811f79415bb53198)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_811f79415bb53198)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_811f79415bb53198)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_811f79415bb53198)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_811f79415bb53198)]
    #[bench::zero_run(args = (7usize), setup = setup_native_811f79415bb53198)]
    #[bench::space_run(args = (8usize), setup = setup_native_811f79415bb53198)]
    #[bench::newline_run(args = (9usize), setup = setup_native_811f79415bb53198)]
    #[bench::alternating(args = (10usize), setup = setup_native_811f79415bb53198)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_811f79415bb53198)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_811f79415bb53198)]
    fn native_811f79415bb53198(input: support::Input) -> usize {
        let result = native_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_811f79415bb53198"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_811f79415bb53198(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_811F79415BB53198,
        GROUP_NAME,
        "count_rust_x0a_x0d_iconfile_base_811f79415bb53198"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_811f79415bb53198)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_811f79415bb53198)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_811f79415bb53198)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_811f79415bb53198)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_811f79415bb53198)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_811f79415bb53198)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_811f79415bb53198)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_811f79415bb53198)]
    #[bench::space_run(args = (8usize), setup = setup_rust_811f79415bb53198)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_811f79415bb53198)]
    #[bench::alternating(args = (10usize), setup = setup_rust_811f79415bb53198)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_811f79415bb53198)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_811f79415bb53198)]
    fn rust_811f79415bb53198(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_811f79415bb53198"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_811f79415bb53198(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_811F79415BB53198,
        GROUP_NAME,
        "count_rust_x0a_x0d_iconfile_base_811f79415bb53198"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_811f79415bb53198)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_811f79415bb53198)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_811f79415bb53198)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_811f79415bb53198)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_811f79415bb53198)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_811f79415bb53198)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_811f79415bb53198)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_811f79415bb53198)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_811f79415bb53198)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_811f79415bb53198)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_811f79415bb53198)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_811f79415bb53198)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_811f79415bb53198)]
    fn reference_811f79415bb53198(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_811f79415bb53198"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_02e8b5fe41f2a8f2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_02E8B5FE41F2A8F2,
        GROUP_NAME,
        "count_rust_x0a_x0d_iconfile_base_02e8b5fe41f2a8f2"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_02e8b5fe41f2a8f2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_02e8b5fe41f2a8f2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_02e8b5fe41f2a8f2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_02e8b5fe41f2a8f2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_02e8b5fe41f2a8f2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_02e8b5fe41f2a8f2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_02e8b5fe41f2a8f2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_02e8b5fe41f2a8f2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_02e8b5fe41f2a8f2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_02e8b5fe41f2a8f2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_02e8b5fe41f2a8f2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_02e8b5fe41f2a8f2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_02e8b5fe41f2a8f2)]
    fn rust_02e8b5fe41f2a8f2(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_02e8b5fe41f2a8f2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_02e8b5fe41f2a8f2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_02E8B5FE41F2A8F2,
        GROUP_NAME,
        "count_rust_x0a_x0d_iconfile_base_02e8b5fe41f2a8f2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_02e8b5fe41f2a8f2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_02e8b5fe41f2a8f2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_02e8b5fe41f2a8f2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_02e8b5fe41f2a8f2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_02e8b5fe41f2a8f2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_02e8b5fe41f2a8f2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_02e8b5fe41f2a8f2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_02e8b5fe41f2a8f2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_02e8b5fe41f2a8f2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_02e8b5fe41f2a8f2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_02e8b5fe41f2a8f2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_02e8b5fe41f2a8f2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_02e8b5fe41f2a8f2)]
    fn reference_02e8b5fe41f2a8f2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_02e8b5fe41f2a8f2"
        );
        std::hint::black_box(result)
    }
    fn setup_native_96d9bad8bc3e8876(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_96D9BAD8BC3E8876,
        GROUP_NAME,
        "count_pcre_x0a_x0d_iconfile_base_96d9bad8bc3e8876"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_96d9bad8bc3e8876)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_96d9bad8bc3e8876)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_96d9bad8bc3e8876)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_96d9bad8bc3e8876)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_96d9bad8bc3e8876)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_96d9bad8bc3e8876)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_96d9bad8bc3e8876)]
    #[bench::zero_run(args = (7usize), setup = setup_native_96d9bad8bc3e8876)]
    #[bench::space_run(args = (8usize), setup = setup_native_96d9bad8bc3e8876)]
    #[bench::newline_run(args = (9usize), setup = setup_native_96d9bad8bc3e8876)]
    #[bench::alternating(args = (10usize), setup = setup_native_96d9bad8bc3e8876)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_96d9bad8bc3e8876)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_96d9bad8bc3e8876)]
    fn native_96d9bad8bc3e8876(input: support::Input) -> usize {
        let result = native_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_96d9bad8bc3e8876"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_96d9bad8bc3e8876(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_96D9BAD8BC3E8876,
        GROUP_NAME,
        "count_rust_x0a_x0d_iconfile_base_96d9bad8bc3e8876"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_96d9bad8bc3e8876)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_96d9bad8bc3e8876)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_96d9bad8bc3e8876)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_96d9bad8bc3e8876)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_96d9bad8bc3e8876)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_96d9bad8bc3e8876)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_96d9bad8bc3e8876)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_96d9bad8bc3e8876)]
    #[bench::space_run(args = (8usize), setup = setup_rust_96d9bad8bc3e8876)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_96d9bad8bc3e8876)]
    #[bench::alternating(args = (10usize), setup = setup_rust_96d9bad8bc3e8876)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_96d9bad8bc3e8876)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_96d9bad8bc3e8876)]
    fn rust_96d9bad8bc3e8876(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_96d9bad8bc3e8876"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_96d9bad8bc3e8876(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_96D9BAD8BC3E8876,
        GROUP_NAME,
        "count_rust_x0a_x0d_iconfile_base_96d9bad8bc3e8876"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_96d9bad8bc3e8876)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_96d9bad8bc3e8876)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_96d9bad8bc3e8876)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_96d9bad8bc3e8876)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_96d9bad8bc3e8876)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_96d9bad8bc3e8876)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_96d9bad8bc3e8876)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_96d9bad8bc3e8876)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_96d9bad8bc3e8876)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_96d9bad8bc3e8876)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_96d9bad8bc3e8876)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_96d9bad8bc3e8876)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_96d9bad8bc3e8876)]
    fn reference_96d9bad8bc3e8876(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_96d9bad8bc3e8876"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7124197c7ab6addb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7124197C7AB6ADDB,
        GROUP_NAME,
        "count_rust_x0a_x0d_base_url_7124197c7ab6addb"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7124197c7ab6addb)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7124197c7ab6addb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7124197c7ab6addb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7124197c7ab6addb)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7124197c7ab6addb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7124197c7ab6addb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7124197c7ab6addb)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7124197c7ab6addb)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7124197c7ab6addb)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7124197c7ab6addb)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7124197c7ab6addb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7124197c7ab6addb)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7124197c7ab6addb)]
    fn rust_7124197c7ab6addb(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7124197c7ab6addb"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7124197c7ab6addb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7124197C7AB6ADDB,
        GROUP_NAME,
        "count_rust_x0a_x0d_base_url_7124197c7ab6addb"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7124197c7ab6addb)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7124197c7ab6addb)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7124197c7ab6addb)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7124197c7ab6addb)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7124197c7ab6addb)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7124197c7ab6addb)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7124197c7ab6addb)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7124197c7ab6addb)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7124197c7ab6addb)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7124197c7ab6addb)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7124197c7ab6addb)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7124197c7ab6addb)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7124197c7ab6addb)]
    fn reference_7124197c7ab6addb(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7124197c7ab6addb"
        );
        std::hint::black_box(result)
    }
    fn setup_native_06798d0dbff3b6c6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_06798D0DBFF3B6C6,
        GROUP_NAME,
        "count_pcre_p_page_id_attachment_06798d0dbff3b6c6"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_06798d0dbff3b6c6)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_06798d0dbff3b6c6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_06798d0dbff3b6c6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_06798d0dbff3b6c6)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_06798d0dbff3b6c6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_06798d0dbff3b6c6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_06798d0dbff3b6c6)]
    #[bench::zero_run(args = (7usize), setup = setup_native_06798d0dbff3b6c6)]
    #[bench::space_run(args = (8usize), setup = setup_native_06798d0dbff3b6c6)]
    #[bench::newline_run(args = (9usize), setup = setup_native_06798d0dbff3b6c6)]
    #[bench::alternating(args = (10usize), setup = setup_native_06798d0dbff3b6c6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_06798d0dbff3b6c6)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_06798d0dbff3b6c6)]
    fn native_06798d0dbff3b6c6(input: support::Input) -> usize {
        let result = native_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_06798d0dbff3b6c6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_06798d0dbff3b6c6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_06798D0DBFF3B6C6,
        GROUP_NAME,
        "count_rust_p_page_id_attachment_06798d0dbff3b6c6"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_06798d0dbff3b6c6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_06798d0dbff3b6c6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_06798d0dbff3b6c6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_06798d0dbff3b6c6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_06798d0dbff3b6c6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_06798d0dbff3b6c6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_06798d0dbff3b6c6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_06798d0dbff3b6c6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_06798d0dbff3b6c6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_06798d0dbff3b6c6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_06798d0dbff3b6c6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_06798d0dbff3b6c6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_06798d0dbff3b6c6)]
    fn rust_06798d0dbff3b6c6(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_06798d0dbff3b6c6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_06798d0dbff3b6c6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_06798D0DBFF3B6C6,
        GROUP_NAME,
        "count_rust_p_page_id_attachment_06798d0dbff3b6c6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_06798d0dbff3b6c6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_06798d0dbff3b6c6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_06798d0dbff3b6c6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_06798d0dbff3b6c6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_06798d0dbff3b6c6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_06798d0dbff3b6c6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_06798d0dbff3b6c6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_06798d0dbff3b6c6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_06798d0dbff3b6c6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_06798d0dbff3b6c6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_06798d0dbff3b6c6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_06798d0dbff3b6c6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_06798d0dbff3b6c6)]
    fn reference_06798d0dbff3b6c6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_06798d0dbff3b6c6"
        );
        std::hint::black_box(result)
    }
    fn setup_native_55473e68770f9efa(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_55473E68770F9EFA,
        GROUP_NAME,
        "count_pcre_0_2_l_d_55473e68770f9efa"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_55473e68770f9efa)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_55473e68770f9efa)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_55473e68770f9efa)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_55473e68770f9efa)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_55473e68770f9efa)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_55473e68770f9efa)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_55473e68770f9efa)]
    #[bench::zero_run(args = (7usize), setup = setup_native_55473e68770f9efa)]
    #[bench::space_run(args = (8usize), setup = setup_native_55473e68770f9efa)]
    #[bench::newline_run(args = (9usize), setup = setup_native_55473e68770f9efa)]
    #[bench::alternating(args = (10usize), setup = setup_native_55473e68770f9efa)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_55473e68770f9efa)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_55473e68770f9efa)]
    fn native_55473e68770f9efa(input: support::Input) -> usize {
        let result = native_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_55473e68770f9efa"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_55473e68770f9efa(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_55473E68770F9EFA,
        GROUP_NAME,
        "count_rust_0_2_l_d_55473e68770f9efa"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_55473e68770f9efa)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_55473e68770f9efa)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_55473e68770f9efa)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_55473e68770f9efa)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_55473e68770f9efa)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_55473e68770f9efa)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_55473e68770f9efa)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_55473e68770f9efa)]
    #[bench::space_run(args = (8usize), setup = setup_rust_55473e68770f9efa)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_55473e68770f9efa)]
    #[bench::alternating(args = (10usize), setup = setup_rust_55473e68770f9efa)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_55473e68770f9efa)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_55473e68770f9efa)]
    fn rust_55473e68770f9efa(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_55473e68770f9efa"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_55473e68770f9efa(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_55473E68770F9EFA,
        GROUP_NAME,
        "count_rust_0_2_l_d_55473e68770f9efa"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_55473e68770f9efa)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_55473e68770f9efa)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_55473e68770f9efa)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_55473e68770f9efa)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_55473e68770f9efa)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_55473e68770f9efa)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_55473e68770f9efa)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_55473e68770f9efa)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_55473e68770f9efa)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_55473e68770f9efa)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_55473e68770f9efa)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_55473e68770f9efa)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_55473e68770f9efa)]
    fn reference_55473e68770f9efa(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_55473e68770f9efa"
        );
        std::hint::black_box(result)
    }
    fn setup_native_bdf4b7d1f087dac6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_BDF4B7D1F087DAC6,
        GROUP_NAME,
        "count_pcre_x0a_x0d_iconfile_x0d_bdf4b7d1f087dac6"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_bdf4b7d1f087dac6)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_bdf4b7d1f087dac6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_bdf4b7d1f087dac6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_bdf4b7d1f087dac6)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_bdf4b7d1f087dac6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_bdf4b7d1f087dac6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_bdf4b7d1f087dac6)]
    #[bench::zero_run(args = (7usize), setup = setup_native_bdf4b7d1f087dac6)]
    #[bench::space_run(args = (8usize), setup = setup_native_bdf4b7d1f087dac6)]
    #[bench::newline_run(args = (9usize), setup = setup_native_bdf4b7d1f087dac6)]
    #[bench::alternating(args = (10usize), setup = setup_native_bdf4b7d1f087dac6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_bdf4b7d1f087dac6)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_bdf4b7d1f087dac6)]
    fn native_bdf4b7d1f087dac6(input: support::Input) -> usize {
        let result = native_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_bdf4b7d1f087dac6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_bdf4b7d1f087dac6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_BDF4B7D1F087DAC6,
        GROUP_NAME,
        "count_rust_x0a_x0d_iconfile_x0d_bdf4b7d1f087dac6"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_bdf4b7d1f087dac6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_bdf4b7d1f087dac6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_bdf4b7d1f087dac6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_bdf4b7d1f087dac6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_bdf4b7d1f087dac6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_bdf4b7d1f087dac6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_bdf4b7d1f087dac6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_bdf4b7d1f087dac6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_bdf4b7d1f087dac6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_bdf4b7d1f087dac6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_bdf4b7d1f087dac6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_bdf4b7d1f087dac6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_bdf4b7d1f087dac6)]
    fn rust_bdf4b7d1f087dac6(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_bdf4b7d1f087dac6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_bdf4b7d1f087dac6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BDF4B7D1F087DAC6,
        GROUP_NAME,
        "count_rust_x0a_x0d_iconfile_x0d_bdf4b7d1f087dac6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_bdf4b7d1f087dac6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_bdf4b7d1f087dac6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_bdf4b7d1f087dac6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_bdf4b7d1f087dac6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_bdf4b7d1f087dac6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_bdf4b7d1f087dac6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_bdf4b7d1f087dac6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_bdf4b7d1f087dac6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_bdf4b7d1f087dac6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_bdf4b7d1f087dac6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_bdf4b7d1f087dac6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_bdf4b7d1f087dac6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_bdf4b7d1f087dac6)]
    fn reference_bdf4b7d1f087dac6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_bdf4b7d1f087dac6"
        );
        std::hint::black_box(result)
    }
    fn setup_native_602b820c6ae1c66d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_602B820C6AE1C66D,
        GROUP_NAME,
        "count_pcre_vodafone_smarttab_ii_d_602b820c6ae1c66d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_602b820c6ae1c66d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_602b820c6ae1c66d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_602b820c6ae1c66d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_602b820c6ae1c66d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_602b820c6ae1c66d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_602b820c6ae1c66d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_602b820c6ae1c66d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_602b820c6ae1c66d)]
    #[bench::space_run(args = (8usize), setup = setup_native_602b820c6ae1c66d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_602b820c6ae1c66d)]
    #[bench::alternating(args = (10usize), setup = setup_native_602b820c6ae1c66d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_602b820c6ae1c66d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_602b820c6ae1c66d)]
    fn native_602b820c6ae1c66d(input: support::Input) -> usize {
        let result = native_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_602b820c6ae1c66d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_602b820c6ae1c66d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_602B820C6AE1C66D,
        GROUP_NAME,
        "count_rust_vodafone_smarttab_ii_d_602b820c6ae1c66d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_602b820c6ae1c66d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_602b820c6ae1c66d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_602b820c6ae1c66d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_602b820c6ae1c66d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_602b820c6ae1c66d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_602b820c6ae1c66d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_602b820c6ae1c66d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_602b820c6ae1c66d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_602b820c6ae1c66d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_602b820c6ae1c66d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_602b820c6ae1c66d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_602b820c6ae1c66d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_602b820c6ae1c66d)]
    fn rust_602b820c6ae1c66d(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_602b820c6ae1c66d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_602b820c6ae1c66d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_602B820C6AE1C66D,
        GROUP_NAME,
        "count_rust_vodafone_smarttab_ii_d_602b820c6ae1c66d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_602b820c6ae1c66d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_602b820c6ae1c66d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_602b820c6ae1c66d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_602b820c6ae1c66d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_602b820c6ae1c66d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_602b820c6ae1c66d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_602b820c6ae1c66d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_602b820c6ae1c66d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_602b820c6ae1c66d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_602b820c6ae1c66d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_602b820c6ae1c66d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_602b820c6ae1c66d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_602b820c6ae1c66d)]
    fn reference_602b820c6ae1c66d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_602b820c6ae1c66d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f2b5469a1977893a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F2B5469A1977893A,
        GROUP_NAME,
        "count_rust_i_bin_dist_stable_f2b5469a1977893a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f2b5469a1977893a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f2b5469a1977893a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f2b5469a1977893a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f2b5469a1977893a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f2b5469a1977893a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f2b5469a1977893a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f2b5469a1977893a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f2b5469a1977893a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f2b5469a1977893a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f2b5469a1977893a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f2b5469a1977893a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f2b5469a1977893a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f2b5469a1977893a)]
    fn rust_f2b5469a1977893a(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f2b5469a1977893a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f2b5469a1977893a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F2B5469A1977893A,
        GROUP_NAME,
        "count_rust_i_bin_dist_stable_f2b5469a1977893a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f2b5469a1977893a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f2b5469a1977893a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f2b5469a1977893a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f2b5469a1977893a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f2b5469a1977893a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f2b5469a1977893a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f2b5469a1977893a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f2b5469a1977893a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f2b5469a1977893a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f2b5469a1977893a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f2b5469a1977893a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f2b5469a1977893a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f2b5469a1977893a)]
    fn reference_f2b5469a1977893a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f2b5469a1977893a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_161b37dd0d74ef6d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_161B37DD0D74EF6D,
        GROUP_NAME,
        "count_rust_0_9_a_za_161b37dd0d74ef6d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_161b37dd0d74ef6d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_161b37dd0d74ef6d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_161b37dd0d74ef6d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_161b37dd0d74ef6d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_161b37dd0d74ef6d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_161b37dd0d74ef6d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_161b37dd0d74ef6d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_161b37dd0d74ef6d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_161b37dd0d74ef6d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_161b37dd0d74ef6d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_161b37dd0d74ef6d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_161b37dd0d74ef6d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_161b37dd0d74ef6d)]
    fn rust_161b37dd0d74ef6d(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_161b37dd0d74ef6d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_161b37dd0d74ef6d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_161B37DD0D74EF6D,
        GROUP_NAME,
        "count_rust_0_9_a_za_161b37dd0d74ef6d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_161b37dd0d74ef6d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_161b37dd0d74ef6d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_161b37dd0d74ef6d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_161b37dd0d74ef6d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_161b37dd0d74ef6d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_161b37dd0d74ef6d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_161b37dd0d74ef6d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_161b37dd0d74ef6d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_161b37dd0d74ef6d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_161b37dd0d74ef6d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_161b37dd0d74ef6d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_161b37dd0d74ef6d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_161b37dd0d74ef6d)]
    fn reference_161b37dd0d74ef6d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_161b37dd0d74ef6d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_50733be565cdffba(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_50733BE565CDFFBA,
        GROUP_NAME,
        "count_pcre_s_as_is_s_50733be565cdffba"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_50733be565cdffba)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_50733be565cdffba)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_50733be565cdffba)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_50733be565cdffba)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_50733be565cdffba)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_50733be565cdffba)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_50733be565cdffba)]
    #[bench::zero_run(args = (7usize), setup = setup_native_50733be565cdffba)]
    #[bench::space_run(args = (8usize), setup = setup_native_50733be565cdffba)]
    #[bench::newline_run(args = (9usize), setup = setup_native_50733be565cdffba)]
    #[bench::alternating(args = (10usize), setup = setup_native_50733be565cdffba)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_50733be565cdffba)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_50733be565cdffba)]
    fn native_50733be565cdffba(input: support::Input) -> usize {
        let result = native_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_50733be565cdffba"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_50733be565cdffba(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_50733BE565CDFFBA,
        GROUP_NAME,
        "count_rust_s_as_is_s_50733be565cdffba"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_50733be565cdffba)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_50733be565cdffba)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_50733be565cdffba)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_50733be565cdffba)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_50733be565cdffba)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_50733be565cdffba)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_50733be565cdffba)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_50733be565cdffba)]
    #[bench::space_run(args = (8usize), setup = setup_rust_50733be565cdffba)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_50733be565cdffba)]
    #[bench::alternating(args = (10usize), setup = setup_rust_50733be565cdffba)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_50733be565cdffba)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_50733be565cdffba)]
    fn rust_50733be565cdffba(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_50733be565cdffba"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_50733be565cdffba(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_50733BE565CDFFBA,
        GROUP_NAME,
        "count_rust_s_as_is_s_50733be565cdffba"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_50733be565cdffba)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_50733be565cdffba)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_50733be565cdffba)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_50733be565cdffba)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_50733be565cdffba)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_50733be565cdffba)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_50733be565cdffba)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_50733be565cdffba)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_50733be565cdffba)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_50733be565cdffba)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_50733be565cdffba)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_50733be565cdffba)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_50733be565cdffba)]
    fn reference_50733be565cdffba(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_50733be565cdffba"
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
                criterion::BenchmarkId::new(NATIVE_FCF5D171F78A2DDF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_fcf5d171f78a2ddf(regime);
                    bencher.iter(|| native_fcf5d171f78a2ddf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FCF5D171F78A2DDF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_fcf5d171f78a2ddf(regime);
                    bencher.iter(|| rust_fcf5d171f78a2ddf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FCF5D171F78A2DDF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_fcf5d171f78a2ddf(regime);
                    bencher.iter(|| reference_fcf5d171f78a2ddf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B5EB59DDA424B2E6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b5eb59dda424b2e6(regime);
                    bencher.iter(|| rust_b5eb59dda424b2e6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B5EB59DDA424B2E6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b5eb59dda424b2e6(regime);
                    bencher.iter(|| reference_b5eb59dda424b2e6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_CA1855FF9F7C441C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ca1855ff9f7c441c(regime);
                    bencher.iter(|| native_ca1855ff9f7c441c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CA1855FF9F7C441C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ca1855ff9f7c441c(regime);
                    bencher.iter(|| rust_ca1855ff9f7c441c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CA1855FF9F7C441C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ca1855ff9f7c441c(regime);
                    bencher.iter(|| reference_ca1855ff9f7c441c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_AD8E64CB27187352.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ad8e64cb27187352(regime);
                    bencher.iter(|| rust_ad8e64cb27187352(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_AD8E64CB27187352.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ad8e64cb27187352(regime);
                    bencher.iter(|| reference_ad8e64cb27187352(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_AEF4F9AC06958E79.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_aef4f9ac06958e79(regime);
                    bencher.iter(|| native_aef4f9ac06958e79(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_AEF4F9AC06958E79.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_aef4f9ac06958e79(regime);
                    bencher.iter(|| rust_aef4f9ac06958e79(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_AEF4F9AC06958E79.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_aef4f9ac06958e79(regime);
                    bencher.iter(|| reference_aef4f9ac06958e79(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_32530D9EA651F05C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_32530d9ea651f05c(regime);
                    bencher.iter(|| native_32530d9ea651f05c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_32530D9EA651F05C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_32530d9ea651f05c(regime);
                    bencher.iter(|| rust_32530d9ea651f05c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_32530D9EA651F05C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_32530d9ea651f05c(regime);
                    bencher.iter(|| reference_32530d9ea651f05c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D296F0BD46347946.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d296f0bd46347946(regime);
                    bencher.iter(|| native_d296f0bd46347946(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D296F0BD46347946.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d296f0bd46347946(regime);
                    bencher.iter(|| rust_d296f0bd46347946(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D296F0BD46347946.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d296f0bd46347946(regime);
                    bencher.iter(|| reference_d296f0bd46347946(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_AA4644735E2EF2FE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_aa4644735e2ef2fe(regime);
                    bencher.iter(|| native_aa4644735e2ef2fe(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_AA4644735E2EF2FE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_aa4644735e2ef2fe(regime);
                    bencher.iter(|| rust_aa4644735e2ef2fe(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_AA4644735E2EF2FE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_aa4644735e2ef2fe(regime);
                    bencher.iter(|| reference_aa4644735e2ef2fe(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_03F4A186B724079A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_03f4a186b724079a(regime);
                    bencher.iter(|| native_03f4a186b724079a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_03F4A186B724079A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_03f4a186b724079a(regime);
                    bencher.iter(|| rust_03f4a186b724079a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_03F4A186B724079A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_03f4a186b724079a(regime);
                    bencher.iter(|| reference_03f4a186b724079a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_AE0A4C613E2A8AC5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ae0a4c613e2a8ac5(regime);
                    bencher.iter(|| native_ae0a4c613e2a8ac5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_AE0A4C613E2A8AC5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ae0a4c613e2a8ac5(regime);
                    bencher.iter(|| rust_ae0a4c613e2a8ac5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_AE0A4C613E2A8AC5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ae0a4c613e2a8ac5(regime);
                    bencher.iter(|| reference_ae0a4c613e2a8ac5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_CF312A0344C18BAF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_cf312a0344c18baf(regime);
                    bencher.iter(|| native_cf312a0344c18baf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CF312A0344C18BAF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_cf312a0344c18baf(regime);
                    bencher.iter(|| rust_cf312a0344c18baf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CF312A0344C18BAF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_cf312a0344c18baf(regime);
                    bencher.iter(|| reference_cf312a0344c18baf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_6BA894B5831C1F33.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_6ba894b5831c1f33(regime);
                    bencher.iter(|| native_6ba894b5831c1f33(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6BA894B5831C1F33.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6ba894b5831c1f33(regime);
                    bencher.iter(|| rust_6ba894b5831c1f33(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6BA894B5831C1F33.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6ba894b5831c1f33(regime);
                    bencher.iter(|| reference_6ba894b5831c1f33(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_2F38188D1F6F9B17.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_2f38188d1f6f9b17(regime);
                    bencher.iter(|| native_2f38188d1f6f9b17(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2F38188D1F6F9B17.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2f38188d1f6f9b17(regime);
                    bencher.iter(|| rust_2f38188d1f6f9b17(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2F38188D1F6F9B17.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2f38188d1f6f9b17(regime);
                    bencher.iter(|| reference_2f38188d1f6f9b17(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A899CF0F144D9EAE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a899cf0f144d9eae(regime);
                    bencher.iter(|| native_a899cf0f144d9eae(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A899CF0F144D9EAE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a899cf0f144d9eae(regime);
                    bencher.iter(|| rust_a899cf0f144d9eae(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A899CF0F144D9EAE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a899cf0f144d9eae(regime);
                    bencher.iter(|| reference_a899cf0f144d9eae(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_6F0AB09A3290566D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_6f0ab09a3290566d(regime);
                    bencher.iter(|| native_6f0ab09a3290566d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6F0AB09A3290566D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6f0ab09a3290566d(regime);
                    bencher.iter(|| rust_6f0ab09a3290566d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6F0AB09A3290566D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6f0ab09a3290566d(regime);
                    bencher.iter(|| reference_6f0ab09a3290566d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A2A765843E29BF57.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a2a765843e29bf57(regime);
                    bencher.iter(|| native_a2a765843e29bf57(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A2A765843E29BF57.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a2a765843e29bf57(regime);
                    bencher.iter(|| rust_a2a765843e29bf57(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A2A765843E29BF57.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a2a765843e29bf57(regime);
                    bencher.iter(|| reference_a2a765843e29bf57(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E00277C7A1686838.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e00277c7a1686838(regime);
                    bencher.iter(|| native_e00277c7a1686838(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E00277C7A1686838.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e00277c7a1686838(regime);
                    bencher.iter(|| rust_e00277c7a1686838(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E00277C7A1686838.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e00277c7a1686838(regime);
                    bencher.iter(|| reference_e00277c7a1686838(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_AF0B97DB86F553BA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_af0b97db86f553ba(regime);
                    bencher.iter(|| native_af0b97db86f553ba(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_AF0B97DB86F553BA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_af0b97db86f553ba(regime);
                    bencher.iter(|| rust_af0b97db86f553ba(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_AF0B97DB86F553BA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_af0b97db86f553ba(regime);
                    bencher.iter(|| reference_af0b97db86f553ba(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_3129466C7D9F3AED.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_3129466c7d9f3aed(regime);
                    bencher.iter(|| native_3129466c7d9f3aed(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3129466C7D9F3AED.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3129466c7d9f3aed(regime);
                    bencher.iter(|| rust_3129466c7d9f3aed(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3129466C7D9F3AED.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3129466c7d9f3aed(regime);
                    bencher.iter(|| reference_3129466c7d9f3aed(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_520EE537F586051A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_520ee537f586051a(regime);
                    bencher.iter(|| native_520ee537f586051a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_520EE537F586051A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_520ee537f586051a(regime);
                    bencher.iter(|| rust_520ee537f586051a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_520EE537F586051A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_520ee537f586051a(regime);
                    bencher.iter(|| reference_520ee537f586051a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_333A3A366F90BBC7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_333a3a366f90bbc7(regime);
                    bencher.iter(|| native_333a3a366f90bbc7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_333A3A366F90BBC7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_333a3a366f90bbc7(regime);
                    bencher.iter(|| rust_333a3a366f90bbc7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_333A3A366F90BBC7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_333a3a366f90bbc7(regime);
                    bencher.iter(|| reference_333a3a366f90bbc7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_811F79415BB53198.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_811f79415bb53198(regime);
                    bencher.iter(|| native_811f79415bb53198(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_811F79415BB53198.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_811f79415bb53198(regime);
                    bencher.iter(|| rust_811f79415bb53198(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_811F79415BB53198.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_811f79415bb53198(regime);
                    bencher.iter(|| reference_811f79415bb53198(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_02E8B5FE41F2A8F2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_02e8b5fe41f2a8f2(regime);
                    bencher.iter(|| rust_02e8b5fe41f2a8f2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_02E8B5FE41F2A8F2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_02e8b5fe41f2a8f2(regime);
                    bencher.iter(|| reference_02e8b5fe41f2a8f2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_96D9BAD8BC3E8876.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_96d9bad8bc3e8876(regime);
                    bencher.iter(|| native_96d9bad8bc3e8876(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_96D9BAD8BC3E8876.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_96d9bad8bc3e8876(regime);
                    bencher.iter(|| rust_96d9bad8bc3e8876(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_96D9BAD8BC3E8876.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_96d9bad8bc3e8876(regime);
                    bencher.iter(|| reference_96d9bad8bc3e8876(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7124197C7AB6ADDB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7124197c7ab6addb(regime);
                    bencher.iter(|| rust_7124197c7ab6addb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7124197C7AB6ADDB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7124197c7ab6addb(regime);
                    bencher.iter(|| reference_7124197c7ab6addb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_06798D0DBFF3B6C6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_06798d0dbff3b6c6(regime);
                    bencher.iter(|| native_06798d0dbff3b6c6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_06798D0DBFF3B6C6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_06798d0dbff3b6c6(regime);
                    bencher.iter(|| rust_06798d0dbff3b6c6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_06798D0DBFF3B6C6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_06798d0dbff3b6c6(regime);
                    bencher.iter(|| reference_06798d0dbff3b6c6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_55473E68770F9EFA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_55473e68770f9efa(regime);
                    bencher.iter(|| native_55473e68770f9efa(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_55473E68770F9EFA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_55473e68770f9efa(regime);
                    bencher.iter(|| rust_55473e68770f9efa(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_55473E68770F9EFA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_55473e68770f9efa(regime);
                    bencher.iter(|| reference_55473e68770f9efa(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_BDF4B7D1F087DAC6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_bdf4b7d1f087dac6(regime);
                    bencher.iter(|| native_bdf4b7d1f087dac6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BDF4B7D1F087DAC6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_bdf4b7d1f087dac6(regime);
                    bencher.iter(|| rust_bdf4b7d1f087dac6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BDF4B7D1F087DAC6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_bdf4b7d1f087dac6(regime);
                    bencher.iter(|| reference_bdf4b7d1f087dac6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_602B820C6AE1C66D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_602b820c6ae1c66d(regime);
                    bencher.iter(|| native_602b820c6ae1c66d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_602B820C6AE1C66D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_602b820c6ae1c66d(regime);
                    bencher.iter(|| rust_602b820c6ae1c66d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_602B820C6AE1C66D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_602b820c6ae1c66d(regime);
                    bencher.iter(|| reference_602b820c6ae1c66d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F2B5469A1977893A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f2b5469a1977893a(regime);
                    bencher.iter(|| rust_f2b5469a1977893a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F2B5469A1977893A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f2b5469a1977893a(regime);
                    bencher.iter(|| reference_f2b5469a1977893a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_161B37DD0D74EF6D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_161b37dd0d74ef6d(regime);
                    bencher.iter(|| rust_161b37dd0d74ef6d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_161B37DD0D74EF6D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_161b37dd0d74ef6d(regime);
                    bencher.iter(|| reference_161b37dd0d74ef6d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_50733BE565CDFFBA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_50733be565cdffba(regime);
                    bencher.iter(|| native_50733be565cdffba(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_50733BE565CDFFBA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_50733be565cdffba(regime);
                    bencher.iter(|| rust_50733be565cdffba(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_50733BE565CDFFBA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_50733be565cdffba(regime);
                    bencher.iter(|| reference_50733be565cdffba(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_FCF5D171F78A2DDF , RUST_FCF5D171F78A2DDF , REFERENCE_FCF5D171F78A2DDF , RUST_B5EB59DDA424B2E6 , REFERENCE_B5EB59DDA424B2E6 , NATIVE_CA1855FF9F7C441C , RUST_CA1855FF9F7C441C , REFERENCE_CA1855FF9F7C441C , RUST_AD8E64CB27187352 , REFERENCE_AD8E64CB27187352 , NATIVE_AEF4F9AC06958E79 , RUST_AEF4F9AC06958E79 , REFERENCE_AEF4F9AC06958E79 , NATIVE_32530D9EA651F05C , RUST_32530D9EA651F05C , REFERENCE_32530D9EA651F05C , NATIVE_D296F0BD46347946 , RUST_D296F0BD46347946 , REFERENCE_D296F0BD46347946 , NATIVE_AA4644735E2EF2FE , RUST_AA4644735E2EF2FE , REFERENCE_AA4644735E2EF2FE , NATIVE_03F4A186B724079A , RUST_03F4A186B724079A , REFERENCE_03F4A186B724079A , NATIVE_AE0A4C613E2A8AC5 , RUST_AE0A4C613E2A8AC5 , REFERENCE_AE0A4C613E2A8AC5 , NATIVE_CF312A0344C18BAF , RUST_CF312A0344C18BAF , REFERENCE_CF312A0344C18BAF , NATIVE_6BA894B5831C1F33 , RUST_6BA894B5831C1F33 , REFERENCE_6BA894B5831C1F33 , NATIVE_2F38188D1F6F9B17 , RUST_2F38188D1F6F9B17 , REFERENCE_2F38188D1F6F9B17 , NATIVE_A899CF0F144D9EAE , RUST_A899CF0F144D9EAE , REFERENCE_A899CF0F144D9EAE , NATIVE_6F0AB09A3290566D , RUST_6F0AB09A3290566D , REFERENCE_6F0AB09A3290566D , NATIVE_A2A765843E29BF57 , RUST_A2A765843E29BF57 , REFERENCE_A2A765843E29BF57 , NATIVE_E00277C7A1686838 , RUST_E00277C7A1686838 , REFERENCE_E00277C7A1686838 , NATIVE_AF0B97DB86F553BA , RUST_AF0B97DB86F553BA , REFERENCE_AF0B97DB86F553BA , NATIVE_3129466C7D9F3AED , RUST_3129466C7D9F3AED , REFERENCE_3129466C7D9F3AED , NATIVE_520EE537F586051A , RUST_520EE537F586051A , REFERENCE_520EE537F586051A , NATIVE_333A3A366F90BBC7 , RUST_333A3A366F90BBC7 , REFERENCE_333A3A366F90BBC7 , NATIVE_811F79415BB53198 , RUST_811F79415BB53198 , REFERENCE_811F79415BB53198 , RUST_02E8B5FE41F2A8F2 , REFERENCE_02E8B5FE41F2A8F2 , NATIVE_96D9BAD8BC3E8876 , RUST_96D9BAD8BC3E8876 , REFERENCE_96D9BAD8BC3E8876 , RUST_7124197C7AB6ADDB , REFERENCE_7124197C7AB6ADDB , NATIVE_06798D0DBFF3B6C6 , RUST_06798D0DBFF3B6C6 , REFERENCE_06798D0DBFF3B6C6 , NATIVE_55473E68770F9EFA , RUST_55473E68770F9EFA , REFERENCE_55473E68770F9EFA , NATIVE_BDF4B7D1F087DAC6 , RUST_BDF4B7D1F087DAC6 , REFERENCE_BDF4B7D1F087DAC6 , NATIVE_602B820C6AE1C66D , RUST_602B820C6AE1C66D , REFERENCE_602B820C6AE1C66D , RUST_F2B5469A1977893A , REFERENCE_F2B5469A1977893A , RUST_161B37DD0D74EF6D , REFERENCE_161B37DD0D74EF6D , NATIVE_50733BE565CDFFBA , RUST_50733BE565CDFFBA , REFERENCE_50733BE565CDFFBA] , } , } ,);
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
