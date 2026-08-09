//! Count workloads for related pcre expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_pcre_alternation_unicode_anchored_006";
regexity::regex!(
    Native0,
    "\\b(ibm-cos-sdk-(?:core|java|js|python))/(\\d+)\\.(\\d+)(?:\\.(\\d+)|)",
    dialect = Pcre
);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(
    Rust0,
    "\\b(ibm-cos-sdk-(?:core|java|js|python))/(\\d+)\\.(\\d+)(?:\\.(\\d+)|)",
    dialect = Rust
);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(Native1, "\\b(for)\\s+(.+?)(\\bin\\b|(=))", dialect = Pcre);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "\\b(for)\\s+(.+?)(\\bin\\b|(=))", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(
    Native2,
    "\\b(HTTrack) (\\d+)\\.(\\d+)(?:[\\.\\-](\\d+)|)",
    dialect = Pcre
);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(
    Rust2,
    "\\b(HTTrack) (\\d+)\\.(\\d+)(?:[\\.\\-](\\d+)|)",
    dialect = Rust
);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(
    Native3,
    "\\b(Dolphin)(?: |HDCN/|/INT\\-)(\\d+)\\.(\\d+)(?:\\.(\\d+)|)",
    dialect = Pcre
);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(
    Rust3,
    "\\b(Dolphin)(?: |HDCN/|/INT\\-)(\\d+)\\.(\\d+)(?:\\.(\\d+)|)",
    dialect = Rust
);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(
    Native4,
    "\\b(?i)(ENTRY|DCL|PARM_LIST|PARM|PEND|EXT)\\b",
    dialect = Pcre
);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(
    Rust4,
    "\\b(?i)(ENTRY|DCL|PARM_LIST|PARM|PEND|EXT)\\b",
    dialect = Rust
);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(
    Native5,
    "\\b(?i)(PROCPTR|INSPTR|SPCPTR|SYSPTR|EXCM|CON|PTR|SPC|VAR|DD|OL)",
    dialect = Pcre
);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(
    Rust5,
    "\\b(?i)(PROCPTR|INSPTR|SPCPTR|SYSPTR|EXCM|CON|PTR|SPC|VAR|DD|OL)",
    dialect = Rust
);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(
    Native6,
    "(?i:\\b(grant(\\swith\\sgrant\\soption)?|revoke)\\b)",
    dialect = Pcre
);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(
    Rust6,
    "(?i:\\b(grant(\\swith\\sgrant\\soption)?|revoke)\\b)",
    dialect = Rust
);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(
    Native7,
    "\\b(?i)(BASPCO|STATIC|AUTO|BDRY|INIT|BAS|DEF|DIM)\\b",
    dialect = Pcre
);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(
    Rust7,
    "\\b(?i)(BASPCO|STATIC|AUTO|BDRY|INIT|BAS|DEF|DIM)\\b",
    dialect = Rust
);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(
    Native8,
    "\\b(iOS[ /]|iOS; |iPhone(?:/| v|[ _]OS[/,]|; | OS : |\\d,\\d/|\\d,\\d; )|iPad/)(\\d{1,2})[_\\.](\\d{1,2})(?:[_\\.](\\d+)|)",
    dialect = Pcre
);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(
    Rust8,
    "\\b(iOS[ /]|iOS; |iPhone(?:/| v|[ _]OS[/,]|; | OS : |\\d,\\d/|\\d,\\d; )|iPad/)(\\d{1,2})[_\\.](\\d{1,2})(?:[_\\.](\\d+)|)",
    dialect = Rust
);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(
    Native9,
    "\\b(INSERT\\s+INTO|DELETE\\s+FROM|REPLACE\\s+INTO)\\s+`?([a-z_]+)`?",
    dialect = Pcre
);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(
    Rust9,
    "\\b(INSERT\\s+INTO|DELETE\\s+FROM|REPLACE\\s+INTO)\\s+`?([a-z_]+)`?",
    dialect = Rust
);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(
    Native10,
    "\\b(T-Mobile ?|)(myTouch)[ _]?([34]G)[ _]?([^\\/]*) (?:Mozilla|Build)",
    dialect = Pcre
);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(
    Rust10,
    "\\b(T-Mobile ?|)(myTouch)[ _]?([34]G)[ _]?([^\\/]*) (?:Mozilla|Build)",
    dialect = Rust
);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(
    Native11,
    "\\b(Boto3?|JetS3t|aws-(?:cli|sdk-(?:cpp|go|go-v\\d|java|nodejs|ruby2?|dotnet-(?:\\d{1,2}|core)))|s3fs)/(\\d+)\\.(\\d+)(?:\\.(\\d+)|)",
    dialect = Pcre
);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(
    Rust11,
    "\\b(Boto3?|JetS3t|aws-(?:cli|sdk-(?:cpp|go|go-v\\d|java|nodejs|ruby2?|dotnet-(?:\\d{1,2}|core)))|s3fs)/(\\d+)\\.(\\d+)(?:\\.(\\d+)|)",
    dialect = Rust
);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(
    Native12,
    "\\b(true|false)\\s*[=!]=\\s*(length|count|value|match|search)\\s*\\([^)]*\\)",
    dialect = Pcre
);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(
    Rust12,
    "\\b(true|false)\\s*[=!]=\\s*(length|count|value|match|search)\\s*\\([^)]*\\)",
    dialect = Rust
);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(Native13, "\\b(md5|sha1)\\s*\\(", dialect = Pcre);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(Rust13, "\\b(md5|sha1)\\s*\\(", dialect = Rust);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(
    Native14,
    "\\b(performance_schema|information_schema|mysql)\\s*\\.",
    dialect = Pcre
);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(
    Rust14,
    "\\b(performance_schema|information_schema|mysql)\\s*\\.",
    dialect = Rust
);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(
    Native15,
    "\\b(Series 60|SymbOS|S60Version|S60V\\d|S60\\b)",
    dialect = Pcre
);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(
    Rust15,
    "\\b(Series 60|SymbOS|S60Version|S60V\\d|S60\\b)",
    dialect = Rust
);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(
    Native16,
    "\\b(length|count|value|match|search)\\s*\\([^)]*\\)\\s*[=!]=\\s*(true|false)\\b",
    dialect = Pcre
);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(
    Rust16,
    "\\b(length|count|value|match|search)\\s*\\([^)]*\\)\\s*[=!]=\\s*(true|false)\\b",
    dialect = Rust
);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(
    Native17,
    "\\b(exec|shell_exec|passthru|system|popen|proc_open|pcntl_exec|eval|assert)[\\t ]{0,300}(\\(base64_decode)?(\\(stripslashes)?[\\t ]{0,300}(\\(trim)?[\\t ]{0,300}\\(\\$(_POST|_GET|_REQUEST|_SERVER\\s?\\[['\"]HTTP_|GLOBALS\\[['\"]_(POST|GET|REQUEST))",
    dialect = Pcre
);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(
    Rust17,
    "\\b(exec|shell_exec|passthru|system|popen|proc_open|pcntl_exec|eval|assert)[\\t ]{0,300}(\\(base64_decode)?(\\(stripslashes)?[\\t ]{0,300}(\\(trim)?[\\t ]{0,300}\\(\\$(_POST|_GET|_REQUEST|_SERVER\\s?\\[['\"]HTTP_|GLOBALS\\[['\"]_(POST|GET|REQUEST))",
    dialect = Rust
);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(
    Native18,
    "\\b(008|Altresium|Argus|BaiduMobaider|BoardReader|DNSGroup|DataparkSearch|EDI|Goodzer|Grub|INGRID|Infohelfer|LinkedInBot|LOOQ|Nutch|OgScrper|Pandora|PathDefender|Peew|PostPost|Steeler|Twitterbot|VSE|WebCrunch|WebZIP|Y!J-BR[A-Z]|YahooSeeker|envolk|sproose|wminer)/(\\d+)(?:\\.(\\d+)|)(?:\\.(\\d+)|)",
    dialect = Pcre
);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(
    Rust18,
    "\\b(008|Altresium|Argus|BaiduMobaider|BoardReader|DNSGroup|DataparkSearch|EDI|Goodzer|Grub|INGRID|Infohelfer|LinkedInBot|LOOQ|Nutch|OgScrper|Pandora|PathDefender|Peew|PostPost|Steeler|Twitterbot|VSE|WebCrunch|WebZIP|Y!J-BR[A-Z]|YahooSeeker|envolk|sproose|wminer)/(\\d+)(?:\\.(\\d+)|)(?:\\.(\\d+)|)",
    dialect = Rust
);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(
    Native19,
    "\\b(Windows-Update-Agent|WindowsPowerShell|Microsoft-CryptoAPI|SophosUpdateManager|SophosAgent|Debian APT-HTTP|Ubuntu APT-HTTP|libcurl-agent|libwww-perl|urlgrabber|curl|PycURL|Wget|wget2|aria2|Axel|OpenBSD ftp|lftp|jupdate|insomnia|fetch libfetch|akka-http|got|CloudCockpitBackend|ReactorNetty|axios|Jersey|Vert.x-WebClient|Apache-CXF|Go-CF-client|go-resty|AHC|HTTPie)(?:[ /](\\d+)(?:\\.(\\d+)|)(?:\\.(\\d+)|)|)",
    dialect = Pcre
);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(
    Rust19,
    "\\b(Windows-Update-Agent|WindowsPowerShell|Microsoft-CryptoAPI|SophosUpdateManager|SophosAgent|Debian APT-HTTP|Ubuntu APT-HTTP|libcurl-agent|libwww-perl|urlgrabber|curl|PycURL|Wget|wget2|aria2|Axel|OpenBSD ftp|lftp|jupdate|insomnia|fetch libfetch|akka-http|got|CloudCockpitBackend|ReactorNetty|axios|Jersey|Vert.x-WebClient|Apache-CXF|Go-CF-client|go-resty|AHC|HTTPie)(?:[ /](\\d+)(?:\\.(\\d+)|)(?:\\.(\\d+)|)|)",
    dialect = Rust
);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(
    Native20,
    "\\b(MobileIron|FireWeb|Jasmine|ANTGalio|Midori|Fresco|Lobo|PaleMoon|Maxthon|Lynx|OmniWeb|Dillo|Camino|Demeter|Fluid|Fennec|Epiphany|Shiira|Sunrise|Spotify|Flock|Netscape|Lunascape|WebPilot|NetFront|Netfront|Konqueror|SeaMonkey|Kazehakase|Vienna|Iceape|Iceweasel|IceWeasel|Iron|K-Meleon|Sleipnir|Galeon|GranParadiso|Opera Mini|iCab|NetNewsWire|ThunderBrowse|Iris|UP\\.Browser|Bunjalloo|Google Earth|Raven for Mac|Openwave|MacOutlook|Electron|OktaMobile)/(\\d+)\\.(\\d+)\\.(\\d+)",
    dialect = Pcre
);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(
    Rust20,
    "\\b(MobileIron|FireWeb|Jasmine|ANTGalio|Midori|Fresco|Lobo|PaleMoon|Maxthon|Lynx|OmniWeb|Dillo|Camino|Demeter|Fluid|Fennec|Epiphany|Shiira|Sunrise|Spotify|Flock|Netscape|Lunascape|WebPilot|NetFront|Netfront|Konqueror|SeaMonkey|Kazehakase|Vienna|Iceape|Iceweasel|IceWeasel|Iron|K-Meleon|Sleipnir|Galeon|GranParadiso|Opera Mini|iCab|NetNewsWire|ThunderBrowse|Iris|UP\\.Browser|Bunjalloo|Google Earth|Raven for Mac|Openwave|MacOutlook|Electron|OktaMobile)/(\\d+)\\.(\\d+)\\.(\\d+)",
    dialect = Rust
);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(
    Native21,
    "\\b[^\\d ]+ \\d{1,2}(st|nd|rd|th)?\\b",
    dialect = Pcre
);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(
    Rust21,
    "\\b[^\\d ]+ \\d{1,2}(st|nd|rd|th)?\\b",
    dialect = Rust
);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(
    Native22,
    "\\b(?:Lenovo|LENOVO)+[ _\\-]?([^,;:/ ]+)",
    dialect = Pcre
);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(
    Rust22,
    "\\b(?:Lenovo|LENOVO)+[ _\\-]?([^,;:/ ]+)",
    dialect = Rust
);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(
    Native23,
    "\\b-?[0-9]+(\\.[0-9])?\\s*(ms|s|m|h|d|w|y)\\b",
    dialect = Pcre
);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(
    Rust23,
    "\\b-?[0-9]+(\\.[0-9])?\\s*(ms|s|m|h|d|w|y)\\b",
    dialect = Rust
);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(Native24, "\\bGetMethod\\((\"load|\\w)", dialect = Pcre);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(Rust24, "\\bGetMethod\\((\"load|\\w)", dialect = Rust);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(
    Native25,
    "\\bAES_(DE|EN)CRYPT\\(.{1,128}?,.??('|\").{1,128}?('|\")\\)",
    dialect = Pcre
);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(
    Rust25,
    "\\bAES_(DE|EN)CRYPT\\(.{1,128}?,.??('|\").{1,128}?('|\")\\)",
    dialect = Rust
);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(
    Native26,
    "\\baes_(de|en)crypt\\(.{1,128}?,.??('|\").{1,128}?('|\")\\)",
    dialect = Pcre
);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(
    Rust26,
    "\\baes_(de|en)crypt\\(.{1,128}?,.??('|\").{1,128}?('|\")\\)",
    dialect = Rust
);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(
    Native27,
    "\\bUPDATE\\s+`?([a-z_]+)`?\\s+SET\\s+(.+?)(?:\\s+WHERE\\b|\\s+ORDER\\s+BY\\b|\\s+LIMIT\\b|\\s*;|\\s*$)",
    dialect = Pcre
);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(
    Rust27,
    "\\bUPDATE\\s+`?([a-z_]+)`?\\s+SET\\s+(.+?)(?:\\s+WHERE\\b|\\s+ORDER\\s+BY\\b|\\s+LIMIT\\b|\\s*;|\\s*$)",
    dialect = Rust
);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(
    Native28,
    "\\bsqlite_create_aggregate[\\n\\t ]{0,500}(\\([^)]|\\/\\*)",
    dialect = Pcre
);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(
    Rust28,
    "\\bsqlite_create_aggregate[\\n\\t ]{0,500}(\\([^)]|\\/\\*)",
    dialect = Rust
);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(
    Native29,
    "\\barray_udiff[\\n\\t ]{0,500}(\\([^)]|\\/\\*)",
    dialect = Pcre
);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(
    Rust29,
    "\\barray_udiff[\\n\\t ]{0,500}(\\([^)]|\\/\\*)",
    dialect = Rust
);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(
    Native30,
    "\\busort[\\n\\t ]{0,500}(\\([^)]|\\/\\*)",
    dialect = Pcre
);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(
    Rust30,
    "\\busort[\\n\\t ]{0,500}(\\([^)]|\\/\\*)",
    dialect = Rust
);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(
    Native31,
    "\\bReflectionFunction[\\n\\t ]{0,500}(\\([^)]|\\/\\*)",
    dialect = Pcre
);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(
    Rust31,
    "\\bReflectionFunction[\\n\\t ]{0,500}(\\([^)]|\\/\\*)",
    dialect = Rust
);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 7705usize,
        id: "c5e178334122a8af",
        pattern: "\\b(ibm-cos-sdk-(?:core|java|js|python))/(\\d+)\\.(\\d+)(?:\\.(\\d+)|)",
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
        index: 7700usize,
        id: "a35fcf76bb77e85e",
        pattern: "\\b(for)\\s+(.+?)(\\bin\\b|(=))",
        engine: "Oniguruma (TextMate grammar)",
        url: "https://github.com/NightrainsRbx/RobloxLsp/blob/772b521ab63256bf93bbaa22218d985d8191649d/syntaxes/lua.tmLanguage.json",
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
        index: 7633usize,
        id: "efe13fe84a452bd6",
        pattern: "\\b(HTTrack) (\\d+)\\.(\\d+)(?:[\\.\\-](\\d+)|)",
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
        index: 7630usize,
        id: "d97d9ff7b5ad89ff",
        pattern: "\\b(Dolphin)(?: |HDCN/|/INT\\-)(\\d+)\\.(\\d+)(?:\\.(\\d+)|)",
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
        index: 7622usize,
        id: "3c16ef1bbb669f05",
        pattern: "\\b(?i)(ENTRY|DCL|PARM_LIST|PARM|PEND|EXT)\\b",
        engine: "Oniguruma (TextMate grammar)",
        url: "https://github.com/barrettotte/vscode-ibmi-languages/blob/49a32800fb6dc5c6fb89349156e32320f6c978f3/syntaxes/mi.tmLanguage.json",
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
        index: 7623usize,
        id: "f5c1da88aeaa49e3",
        pattern: "\\b(?i)(PROCPTR|INSPTR|SPCPTR|SYSPTR|EXCM|CON|PTR|SPC|VAR|DD|OL)",
        engine: "Oniguruma (TextMate grammar)",
        url: "https://github.com/barrettotte/vscode-ibmi-languages/blob/49a32800fb6dc5c6fb89349156e32320f6c978f3/syntaxes/mi.tmLanguage.json",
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
        index: 1605usize,
        id: "780075bb24a61471",
        pattern: "(?i:\\b(grant(\\swith\\sgrant\\soption)?|revoke)\\b)",
        engine: "Oniguruma (TextMate grammar)",
        url: "https://github.com/asg017/sqlite-vec/blob/04d28bd21773981e2d266bbf6aa4efbd011eb4f6/site/sqlite.tmlanguage.json",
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
        index: 7621usize,
        id: "e3f6def7c834a3c2",
        pattern: "\\b(?i)(BASPCO|STATIC|AUTO|BDRY|INIT|BAS|DEF|DIM)\\b",
        engine: "Oniguruma (TextMate grammar)",
        url: "https://github.com/barrettotte/vscode-ibmi-languages/blob/49a32800fb6dc5c6fb89349156e32320f6c978f3/syntaxes/mi.tmLanguage.json",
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
        index: 7704usize,
        id: "840280bbcdd15ba0",
        pattern: "\\b(iOS[ /]|iOS; |iPhone(?:/| v|[ _]OS[/,]|; | OS : |\\d,\\d/|\\d,\\d; )|iPad/)(\\d{1,2})[_\\.](\\d{1,2})(?:[_\\.](\\d+)|)",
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
        index: 7636usize,
        id: "907fa19963510907",
        pattern: "\\b(INSERT\\s+INTO|DELETE\\s+FROM|REPLACE\\s+INTO)\\s+`?([a-z_]+)`?",
        engine: "PHP PCRE2",
        url: "https://github.com/shopware/shopware/blob/2b5e54f0824ca8225a609e68529712bdcbb696e5/src/Core/Framework/Migration/MigrationIndexerSafeguard.php",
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
        index: 7641usize,
        id: "035b69251c5ea509",
        pattern: "\\b(T-Mobile ?|)(myTouch)[ _]?([34]G)[ _]?([^\\/]*) (?:Mozilla|Build)",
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
        index: 7627usize,
        id: "a42aba5240c65127",
        pattern: "\\b(Boto3?|JetS3t|aws-(?:cli|sdk-(?:cpp|go|go-v\\d|java|nodejs|ruby2?|dotnet-(?:\\d{1,2}|core)))|s3fs)/(\\d+)\\.(\\d+)(?:\\.(\\d+)|)",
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
        index: 7744usize,
        id: "e216542c727076f7",
        pattern: "\\b(true|false)\\s*[=!]=\\s*(length|count|value|match|search)\\s*\\([^)]*\\)",
        engine: "PHP PCRE2",
        url: "https://github.com/symfony/symfony/blob/93fcc92c8bf9b9e444da19e2e24d801d39634bde/src/Symfony/Component/JsonPath/Tokenizer/JsonPathTokenizer.php",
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
        index: 7720usize,
        id: "69d115c070c354bc",
        pattern: "\\b(md5|sha1)\\s*\\(",
        engine: "PHP PCRE2",
        url: "https://github.com/shopware/shopware/blob/2b5e54f0824ca8225a609e68529712bdcbb696e5/src/Core/DevOps/StaticAnalyze/PHPStan/Rules/NoLegacySqlHashFunctionRule.php",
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
        index: 7732usize,
        id: "fc7b6404a9c64d53",
        pattern: "\\b(performance_schema|information_schema|mysql)\\s*\\.",
        engine: "Perl Regexp",
        url: "https://github.com/major/MySQLTuner-perl/blob/7282fbaadda399e32dafda7e4f55e4b57d8596d8/build/check_sql_linter.pl",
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
        index: 7639usize,
        id: "6686083d14387f91",
        pattern: "\\b(Series 60|SymbOS|S60Version|S60V\\d|S60\\b)",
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
        index: 7713usize,
        id: "d86a98be7c5e839d",
        pattern: "\\b(length|count|value|match|search)\\s*\\([^)]*\\)\\s*[=!]=\\s*(true|false)\\b",
        engine: "PHP PCRE2",
        url: "https://github.com/symfony/symfony/blob/93fcc92c8bf9b9e444da19e2e24d801d39634bde/src/Symfony/Component/JsonPath/Tokenizer/JsonPathTokenizer.php",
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
        index: 7694usize,
        id: "70aa4188611aa5e5",
        pattern: "\\b(exec|shell_exec|passthru|system|popen|proc_open|pcntl_exec|eval|assert)[\\t ]{0,300}(\\(base64_decode)?(\\(stripslashes)?[\\t ]{0,300}(\\(trim)?[\\t ]{0,300}\\(\\$(_POST|_GET|_REQUEST|_SERVER\\s?\\[['\"]HTTP_|GLOBALS\\[['\"]_(POST|GET|REQUEST))",
        engine: "YARA regex",
        url: "https://github.com/Neo23x0/signature-base/blob/e737ebd96c27a52ee99485d4d3e02e9c256d1d3a/yara/gen_webshells.yar",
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
        index: 7572usize,
        id: "0855b6dcf96a4a42",
        pattern: "\\b(008|Altresium|Argus|BaiduMobaider|BoardReader|DNSGroup|DataparkSearch|EDI|Goodzer|Grub|INGRID|Infohelfer|LinkedInBot|LOOQ|Nutch|OgScrper|Pandora|PathDefender|Peew|PostPost|Steeler|Twitterbot|VSE|WebCrunch|WebZIP|Y!J-BR[A-Z]|YahooSeeker|envolk|sproose|wminer)/(\\d+)(?:\\.(\\d+)|)(?:\\.(\\d+)|)",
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
        index: 7647usize,
        id: "9dabb6f1189150e5",
        pattern: "\\b(Windows-Update-Agent|WindowsPowerShell|Microsoft-CryptoAPI|SophosUpdateManager|SophosAgent|Debian APT-HTTP|Ubuntu APT-HTTP|libcurl-agent|libwww-perl|urlgrabber|curl|PycURL|Wget|wget2|aria2|Axel|OpenBSD ftp|lftp|jupdate|insomnia|fetch libfetch|akka-http|got|CloudCockpitBackend|ReactorNetty|axios|Jersey|Vert.x-WebClient|Apache-CXF|Go-CF-client|go-resty|AHC|HTTPie)(?:[ /](\\d+)(?:\\.(\\d+)|)(?:\\.(\\d+)|)|)",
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
        index: 7638usize,
        id: "4e93f1bc5002760a",
        pattern: "\\b(MobileIron|FireWeb|Jasmine|ANTGalio|Midori|Fresco|Lobo|PaleMoon|Maxthon|Lynx|OmniWeb|Dillo|Camino|Demeter|Fluid|Fennec|Epiphany|Shiira|Sunrise|Spotify|Flock|Netscape|Lunascape|WebPilot|NetFront|Netfront|Konqueror|SeaMonkey|Kazehakase|Vienna|Iceape|Iceweasel|IceWeasel|Iron|K-Meleon|Sleipnir|Galeon|GranParadiso|Opera Mini|iCab|NetNewsWire|ThunderBrowse|Iris|UP\\.Browser|Bunjalloo|Google Earth|Raven for Mac|Openwave|MacOutlook|Electron|OktaMobile)/(\\d+)\\.(\\d+)\\.(\\d+)",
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
        index: 7833usize,
        id: "6ed01f7f499ac7a0",
        pattern: "\\b[^\\d ]+ \\d{1,2}(st|nd|rd|th)?\\b",
        engine: "PHP PCRE2",
        url: "https://github.com/WordPress/wordpress-develop/blob/3f5fdc537810c3b11f8084f3d35398edad5f8f35/src/wp-includes/functions.php",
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
        index: 7598usize,
        id: "99e7c35e7d29474b",
        pattern: "\\b(?:Lenovo|LENOVO)+[ _\\-]?([^,;:/ ]+)",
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
        index: 7755usize,
        id: "59fc5fc8726a3118",
        pattern: "\\b-?[0-9]+(\\.[0-9])?\\s*(ms|s|m|h|d|w|y)\\b",
        engine: "Oniguruma (TextMate grammar)",
        url: "https://github.com/fastly/vscode-fastly-vcl/blob/01f09f5392d82d3544fe33e086d5fd718083d4c6/syntaxes/vcl.tmLanguage.json",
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
        index: 7779usize,
        id: "00680b96475a712a",
        pattern: "\\bGetMethod\\((\"load|\\w)",
        engine: "YARA regex",
        url: "https://github.com/Neo23x0/signature-base/blob/e737ebd96c27a52ee99485d4d3e02e9c256d1d3a/yara/gen_webshells.yar",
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
        index: 7758usize,
        id: "235510c7f5bbc78f",
        pattern: "\\bAES_(DE|EN)CRYPT\\(.{1,128}?,.??('|\").{1,128}?('|\")\\)",
        engine: "YARA regex",
        url: "https://github.com/Neo23x0/signature-base/blob/e737ebd96c27a52ee99485d4d3e02e9c256d1d3a/yara/configured_vulns_ext_vars.yar",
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
        index: 7862usize,
        id: "34db874457f14e0f",
        pattern: "\\baes_(de|en)crypt\\(.{1,128}?,.??('|\").{1,128}?('|\")\\)",
        engine: "YARA regex",
        url: "https://github.com/Neo23x0/signature-base/blob/e737ebd96c27a52ee99485d4d3e02e9c256d1d3a/yara/configured_vulns_ext_vars.yar",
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
        index: 7810usize,
        id: "b0dc64ab8d31b5d6",
        pattern: "\\bUPDATE\\s+`?([a-z_]+)`?\\s+SET\\s+(.+?)(?:\\s+WHERE\\b|\\s+ORDER\\s+BY\\b|\\s+LIMIT\\b|\\s*;|\\s*$)",
        engine: "PHP PCRE2",
        url: "https://github.com/shopware/shopware/blob/2b5e54f0824ca8225a609e68529712bdcbb696e5/src/Core/Framework/Migration/MigrationIndexerSafeguard.php",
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
        index: 7982usize,
        id: "019c7013b84a15d8",
        pattern: "\\bsqlite_create_aggregate[\\n\\t ]{0,500}(\\([^)]|\\/\\*)",
        engine: "YARA regex",
        url: "https://github.com/Neo23x0/signature-base/blob/e737ebd96c27a52ee99485d4d3e02e9c256d1d3a/yara/gen_webshells.yar",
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
        index: 7871usize,
        id: "039ace58907c56a9",
        pattern: "\\barray_udiff[\\n\\t ]{0,500}(\\([^)]|\\/\\*)",
        engine: "YARA regex",
        url: "https://github.com/Neo23x0/signature-base/blob/e737ebd96c27a52ee99485d4d3e02e9c256d1d3a/yara/gen_webshells.yar",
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
        index: 8003usize,
        id: "08b9802c84c2e10e",
        pattern: "\\busort[\\n\\t ]{0,500}(\\([^)]|\\/\\*)",
        engine: "YARA regex",
        url: "https://github.com/Neo23x0/signature-base/blob/e737ebd96c27a52ee99485d4d3e02e9c256d1d3a/yara/gen_webshells.yar",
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
        index: 7800usize,
        id: "08e2a6fe54d5cc96",
        pattern: "\\bReflectionFunction[\\n\\t ]{0,500}(\\([^)]|\\/\\*)",
        engine: "YARA regex",
        url: "https://github.com/Neo23x0/signature-base/blob/e737ebd96c27a52ee99485d4d3e02e9c256d1d3a/yara/gen_webshells.yar",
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
    fn setup_native_c5e178334122a8af(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_C5E178334122A8AF,
        GROUP_NAME,
        "count_pcre_b_ibm_cos_sdk_c5e178334122a8af"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_c5e178334122a8af)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c5e178334122a8af)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c5e178334122a8af)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c5e178334122a8af)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c5e178334122a8af)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c5e178334122a8af)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c5e178334122a8af)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c5e178334122a8af)]
    #[bench::space_run(args = (8usize), setup = setup_native_c5e178334122a8af)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c5e178334122a8af)]
    #[bench::alternating(args = (10usize), setup = setup_native_c5e178334122a8af)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c5e178334122a8af)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c5e178334122a8af)]
    fn native_c5e178334122a8af(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c5e178334122a8af"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c5e178334122a8af(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C5E178334122A8AF,
        GROUP_NAME,
        "count_rust_b_ibm_cos_sdk_c5e178334122a8af"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c5e178334122a8af)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c5e178334122a8af)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c5e178334122a8af)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c5e178334122a8af)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c5e178334122a8af)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c5e178334122a8af)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c5e178334122a8af)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c5e178334122a8af)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c5e178334122a8af)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c5e178334122a8af)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c5e178334122a8af)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c5e178334122a8af)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c5e178334122a8af)]
    fn rust_c5e178334122a8af(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c5e178334122a8af"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c5e178334122a8af(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C5E178334122A8AF,
        GROUP_NAME,
        "count_rust_b_ibm_cos_sdk_c5e178334122a8af"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c5e178334122a8af)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c5e178334122a8af)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c5e178334122a8af)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c5e178334122a8af)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c5e178334122a8af)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c5e178334122a8af)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c5e178334122a8af)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c5e178334122a8af)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c5e178334122a8af)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c5e178334122a8af)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c5e178334122a8af)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c5e178334122a8af)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c5e178334122a8af)]
    fn reference_c5e178334122a8af(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c5e178334122a8af"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a35fcf76bb77e85e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A35FCF76BB77E85E,
        GROUP_NAME,
        "count_rust_b_for_s_bin_a35fcf76bb77e85e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a35fcf76bb77e85e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a35fcf76bb77e85e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a35fcf76bb77e85e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a35fcf76bb77e85e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a35fcf76bb77e85e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a35fcf76bb77e85e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a35fcf76bb77e85e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a35fcf76bb77e85e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a35fcf76bb77e85e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a35fcf76bb77e85e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a35fcf76bb77e85e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a35fcf76bb77e85e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a35fcf76bb77e85e)]
    fn rust_a35fcf76bb77e85e(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a35fcf76bb77e85e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a35fcf76bb77e85e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A35FCF76BB77E85E,
        GROUP_NAME,
        "count_rust_b_for_s_bin_a35fcf76bb77e85e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a35fcf76bb77e85e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a35fcf76bb77e85e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a35fcf76bb77e85e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a35fcf76bb77e85e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a35fcf76bb77e85e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a35fcf76bb77e85e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a35fcf76bb77e85e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a35fcf76bb77e85e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a35fcf76bb77e85e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a35fcf76bb77e85e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a35fcf76bb77e85e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a35fcf76bb77e85e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a35fcf76bb77e85e)]
    fn reference_a35fcf76bb77e85e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a35fcf76bb77e85e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_efe13fe84a452bd6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_EFE13FE84A452BD6,
        GROUP_NAME,
        "count_pcre_b_httrack_d_d_efe13fe84a452bd6"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_efe13fe84a452bd6)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_efe13fe84a452bd6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_efe13fe84a452bd6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_efe13fe84a452bd6)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_efe13fe84a452bd6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_efe13fe84a452bd6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_efe13fe84a452bd6)]
    #[bench::zero_run(args = (7usize), setup = setup_native_efe13fe84a452bd6)]
    #[bench::space_run(args = (8usize), setup = setup_native_efe13fe84a452bd6)]
    #[bench::newline_run(args = (9usize), setup = setup_native_efe13fe84a452bd6)]
    #[bench::alternating(args = (10usize), setup = setup_native_efe13fe84a452bd6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_efe13fe84a452bd6)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_efe13fe84a452bd6)]
    fn native_efe13fe84a452bd6(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_efe13fe84a452bd6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_efe13fe84a452bd6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_EFE13FE84A452BD6,
        GROUP_NAME,
        "count_rust_b_httrack_d_d_efe13fe84a452bd6"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_efe13fe84a452bd6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_efe13fe84a452bd6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_efe13fe84a452bd6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_efe13fe84a452bd6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_efe13fe84a452bd6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_efe13fe84a452bd6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_efe13fe84a452bd6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_efe13fe84a452bd6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_efe13fe84a452bd6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_efe13fe84a452bd6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_efe13fe84a452bd6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_efe13fe84a452bd6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_efe13fe84a452bd6)]
    fn rust_efe13fe84a452bd6(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_efe13fe84a452bd6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_efe13fe84a452bd6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_EFE13FE84A452BD6,
        GROUP_NAME,
        "count_rust_b_httrack_d_d_efe13fe84a452bd6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_efe13fe84a452bd6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_efe13fe84a452bd6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_efe13fe84a452bd6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_efe13fe84a452bd6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_efe13fe84a452bd6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_efe13fe84a452bd6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_efe13fe84a452bd6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_efe13fe84a452bd6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_efe13fe84a452bd6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_efe13fe84a452bd6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_efe13fe84a452bd6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_efe13fe84a452bd6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_efe13fe84a452bd6)]
    fn reference_efe13fe84a452bd6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_efe13fe84a452bd6"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d97d9ff7b5ad89ff(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D97D9FF7B5AD89FF,
        GROUP_NAME,
        "count_pcre_b_dolphin_hdcn_int_d97d9ff7b5ad89ff"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d97d9ff7b5ad89ff)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d97d9ff7b5ad89ff)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d97d9ff7b5ad89ff)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d97d9ff7b5ad89ff)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d97d9ff7b5ad89ff)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d97d9ff7b5ad89ff)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d97d9ff7b5ad89ff)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d97d9ff7b5ad89ff)]
    #[bench::space_run(args = (8usize), setup = setup_native_d97d9ff7b5ad89ff)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d97d9ff7b5ad89ff)]
    #[bench::alternating(args = (10usize), setup = setup_native_d97d9ff7b5ad89ff)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d97d9ff7b5ad89ff)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d97d9ff7b5ad89ff)]
    fn native_d97d9ff7b5ad89ff(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d97d9ff7b5ad89ff"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d97d9ff7b5ad89ff(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D97D9FF7B5AD89FF,
        GROUP_NAME,
        "count_rust_b_dolphin_hdcn_int_d97d9ff7b5ad89ff"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d97d9ff7b5ad89ff)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d97d9ff7b5ad89ff)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d97d9ff7b5ad89ff)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d97d9ff7b5ad89ff)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d97d9ff7b5ad89ff)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d97d9ff7b5ad89ff)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d97d9ff7b5ad89ff)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d97d9ff7b5ad89ff)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d97d9ff7b5ad89ff)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d97d9ff7b5ad89ff)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d97d9ff7b5ad89ff)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d97d9ff7b5ad89ff)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d97d9ff7b5ad89ff)]
    fn rust_d97d9ff7b5ad89ff(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d97d9ff7b5ad89ff"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d97d9ff7b5ad89ff(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D97D9FF7B5AD89FF,
        GROUP_NAME,
        "count_rust_b_dolphin_hdcn_int_d97d9ff7b5ad89ff"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d97d9ff7b5ad89ff)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d97d9ff7b5ad89ff)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d97d9ff7b5ad89ff)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d97d9ff7b5ad89ff)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d97d9ff7b5ad89ff)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d97d9ff7b5ad89ff)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d97d9ff7b5ad89ff)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d97d9ff7b5ad89ff)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d97d9ff7b5ad89ff)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d97d9ff7b5ad89ff)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d97d9ff7b5ad89ff)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d97d9ff7b5ad89ff)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d97d9ff7b5ad89ff)]
    fn reference_d97d9ff7b5ad89ff(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d97d9ff7b5ad89ff"
        );
        std::hint::black_box(result)
    }
    fn setup_native_3c16ef1bbb669f05(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_3C16EF1BBB669F05,
        GROUP_NAME,
        "count_pcre_b_i_entry_dcl_3c16ef1bbb669f05"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_3c16ef1bbb669f05)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_3c16ef1bbb669f05)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_3c16ef1bbb669f05)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_3c16ef1bbb669f05)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_3c16ef1bbb669f05)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_3c16ef1bbb669f05)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_3c16ef1bbb669f05)]
    #[bench::zero_run(args = (7usize), setup = setup_native_3c16ef1bbb669f05)]
    #[bench::space_run(args = (8usize), setup = setup_native_3c16ef1bbb669f05)]
    #[bench::newline_run(args = (9usize), setup = setup_native_3c16ef1bbb669f05)]
    #[bench::alternating(args = (10usize), setup = setup_native_3c16ef1bbb669f05)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_3c16ef1bbb669f05)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_3c16ef1bbb669f05)]
    fn native_3c16ef1bbb669f05(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_3c16ef1bbb669f05"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3c16ef1bbb669f05(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3C16EF1BBB669F05,
        GROUP_NAME,
        "count_rust_b_i_entry_dcl_3c16ef1bbb669f05"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3c16ef1bbb669f05)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3c16ef1bbb669f05)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3c16ef1bbb669f05)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3c16ef1bbb669f05)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3c16ef1bbb669f05)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3c16ef1bbb669f05)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3c16ef1bbb669f05)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3c16ef1bbb669f05)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3c16ef1bbb669f05)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3c16ef1bbb669f05)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3c16ef1bbb669f05)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3c16ef1bbb669f05)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3c16ef1bbb669f05)]
    fn rust_3c16ef1bbb669f05(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3c16ef1bbb669f05"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3c16ef1bbb669f05(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3C16EF1BBB669F05,
        GROUP_NAME,
        "count_rust_b_i_entry_dcl_3c16ef1bbb669f05"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3c16ef1bbb669f05)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3c16ef1bbb669f05)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3c16ef1bbb669f05)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3c16ef1bbb669f05)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3c16ef1bbb669f05)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3c16ef1bbb669f05)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3c16ef1bbb669f05)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3c16ef1bbb669f05)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3c16ef1bbb669f05)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3c16ef1bbb669f05)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3c16ef1bbb669f05)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3c16ef1bbb669f05)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3c16ef1bbb669f05)]
    fn reference_3c16ef1bbb669f05(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3c16ef1bbb669f05"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f5c1da88aeaa49e3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F5C1DA88AEAA49E3,
        GROUP_NAME,
        "count_rust_b_i_procptr_insptr_f5c1da88aeaa49e3"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f5c1da88aeaa49e3)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f5c1da88aeaa49e3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f5c1da88aeaa49e3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f5c1da88aeaa49e3)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f5c1da88aeaa49e3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f5c1da88aeaa49e3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f5c1da88aeaa49e3)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f5c1da88aeaa49e3)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f5c1da88aeaa49e3)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f5c1da88aeaa49e3)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f5c1da88aeaa49e3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f5c1da88aeaa49e3)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f5c1da88aeaa49e3)]
    fn rust_f5c1da88aeaa49e3(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f5c1da88aeaa49e3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f5c1da88aeaa49e3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F5C1DA88AEAA49E3,
        GROUP_NAME,
        "count_rust_b_i_procptr_insptr_f5c1da88aeaa49e3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f5c1da88aeaa49e3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f5c1da88aeaa49e3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f5c1da88aeaa49e3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f5c1da88aeaa49e3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f5c1da88aeaa49e3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f5c1da88aeaa49e3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f5c1da88aeaa49e3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f5c1da88aeaa49e3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f5c1da88aeaa49e3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f5c1da88aeaa49e3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f5c1da88aeaa49e3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f5c1da88aeaa49e3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f5c1da88aeaa49e3)]
    fn reference_f5c1da88aeaa49e3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f5c1da88aeaa49e3"
        );
        std::hint::black_box(result)
    }
    fn setup_native_780075bb24a61471(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_780075BB24A61471,
        GROUP_NAME,
        "count_pcre_i_b_grant_swith_780075bb24a61471"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_780075bb24a61471)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_780075bb24a61471)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_780075bb24a61471)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_780075bb24a61471)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_780075bb24a61471)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_780075bb24a61471)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_780075bb24a61471)]
    #[bench::zero_run(args = (7usize), setup = setup_native_780075bb24a61471)]
    #[bench::space_run(args = (8usize), setup = setup_native_780075bb24a61471)]
    #[bench::newline_run(args = (9usize), setup = setup_native_780075bb24a61471)]
    #[bench::alternating(args = (10usize), setup = setup_native_780075bb24a61471)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_780075bb24a61471)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_780075bb24a61471)]
    fn native_780075bb24a61471(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_780075bb24a61471"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_780075bb24a61471(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_780075BB24A61471,
        GROUP_NAME,
        "count_rust_i_b_grant_swith_780075bb24a61471"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_780075bb24a61471)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_780075bb24a61471)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_780075bb24a61471)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_780075bb24a61471)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_780075bb24a61471)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_780075bb24a61471)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_780075bb24a61471)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_780075bb24a61471)]
    #[bench::space_run(args = (8usize), setup = setup_rust_780075bb24a61471)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_780075bb24a61471)]
    #[bench::alternating(args = (10usize), setup = setup_rust_780075bb24a61471)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_780075bb24a61471)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_780075bb24a61471)]
    fn rust_780075bb24a61471(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_780075bb24a61471"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_780075bb24a61471(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_780075BB24A61471,
        GROUP_NAME,
        "count_rust_i_b_grant_swith_780075bb24a61471"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_780075bb24a61471)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_780075bb24a61471)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_780075bb24a61471)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_780075bb24a61471)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_780075bb24a61471)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_780075bb24a61471)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_780075bb24a61471)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_780075bb24a61471)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_780075bb24a61471)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_780075bb24a61471)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_780075bb24a61471)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_780075bb24a61471)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_780075bb24a61471)]
    fn reference_780075bb24a61471(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_780075bb24a61471"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e3f6def7c834a3c2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E3F6DEF7C834A3C2,
        GROUP_NAME,
        "count_pcre_b_i_baspco_static_e3f6def7c834a3c2"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e3f6def7c834a3c2)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e3f6def7c834a3c2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e3f6def7c834a3c2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e3f6def7c834a3c2)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e3f6def7c834a3c2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e3f6def7c834a3c2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e3f6def7c834a3c2)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e3f6def7c834a3c2)]
    #[bench::space_run(args = (8usize), setup = setup_native_e3f6def7c834a3c2)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e3f6def7c834a3c2)]
    #[bench::alternating(args = (10usize), setup = setup_native_e3f6def7c834a3c2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e3f6def7c834a3c2)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e3f6def7c834a3c2)]
    fn native_e3f6def7c834a3c2(input: support::Input) -> usize {
        let result = native_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e3f6def7c834a3c2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e3f6def7c834a3c2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E3F6DEF7C834A3C2,
        GROUP_NAME,
        "count_rust_b_i_baspco_static_e3f6def7c834a3c2"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e3f6def7c834a3c2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e3f6def7c834a3c2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e3f6def7c834a3c2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e3f6def7c834a3c2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e3f6def7c834a3c2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e3f6def7c834a3c2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e3f6def7c834a3c2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e3f6def7c834a3c2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e3f6def7c834a3c2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e3f6def7c834a3c2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e3f6def7c834a3c2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e3f6def7c834a3c2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e3f6def7c834a3c2)]
    fn rust_e3f6def7c834a3c2(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e3f6def7c834a3c2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e3f6def7c834a3c2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E3F6DEF7C834A3C2,
        GROUP_NAME,
        "count_rust_b_i_baspco_static_e3f6def7c834a3c2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e3f6def7c834a3c2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e3f6def7c834a3c2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e3f6def7c834a3c2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e3f6def7c834a3c2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e3f6def7c834a3c2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e3f6def7c834a3c2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e3f6def7c834a3c2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e3f6def7c834a3c2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e3f6def7c834a3c2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e3f6def7c834a3c2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e3f6def7c834a3c2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e3f6def7c834a3c2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e3f6def7c834a3c2)]
    fn reference_e3f6def7c834a3c2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e3f6def7c834a3c2"
        );
        std::hint::black_box(result)
    }
    fn setup_native_840280bbcdd15ba0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_840280BBCDD15BA0,
        GROUP_NAME,
        "count_pcre_b_ios_ios_iphone_840280bbcdd15ba0"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_840280bbcdd15ba0)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_840280bbcdd15ba0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_840280bbcdd15ba0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_840280bbcdd15ba0)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_840280bbcdd15ba0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_840280bbcdd15ba0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_840280bbcdd15ba0)]
    #[bench::zero_run(args = (7usize), setup = setup_native_840280bbcdd15ba0)]
    #[bench::space_run(args = (8usize), setup = setup_native_840280bbcdd15ba0)]
    #[bench::newline_run(args = (9usize), setup = setup_native_840280bbcdd15ba0)]
    #[bench::alternating(args = (10usize), setup = setup_native_840280bbcdd15ba0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_840280bbcdd15ba0)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_840280bbcdd15ba0)]
    fn native_840280bbcdd15ba0(input: support::Input) -> usize {
        let result = native_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_840280bbcdd15ba0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_840280bbcdd15ba0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_840280BBCDD15BA0,
        GROUP_NAME,
        "count_rust_b_ios_ios_iphone_840280bbcdd15ba0"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_840280bbcdd15ba0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_840280bbcdd15ba0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_840280bbcdd15ba0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_840280bbcdd15ba0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_840280bbcdd15ba0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_840280bbcdd15ba0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_840280bbcdd15ba0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_840280bbcdd15ba0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_840280bbcdd15ba0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_840280bbcdd15ba0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_840280bbcdd15ba0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_840280bbcdd15ba0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_840280bbcdd15ba0)]
    fn rust_840280bbcdd15ba0(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_840280bbcdd15ba0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_840280bbcdd15ba0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_840280BBCDD15BA0,
        GROUP_NAME,
        "count_rust_b_ios_ios_iphone_840280bbcdd15ba0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_840280bbcdd15ba0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_840280bbcdd15ba0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_840280bbcdd15ba0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_840280bbcdd15ba0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_840280bbcdd15ba0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_840280bbcdd15ba0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_840280bbcdd15ba0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_840280bbcdd15ba0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_840280bbcdd15ba0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_840280bbcdd15ba0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_840280bbcdd15ba0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_840280bbcdd15ba0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_840280bbcdd15ba0)]
    fn reference_840280bbcdd15ba0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_840280bbcdd15ba0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_907fa19963510907(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_907FA19963510907,
        GROUP_NAME,
        "count_rust_b_insert_s_into_907fa19963510907"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_907fa19963510907)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_907fa19963510907)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_907fa19963510907)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_907fa19963510907)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_907fa19963510907)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_907fa19963510907)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_907fa19963510907)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_907fa19963510907)]
    #[bench::space_run(args = (8usize), setup = setup_rust_907fa19963510907)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_907fa19963510907)]
    #[bench::alternating(args = (10usize), setup = setup_rust_907fa19963510907)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_907fa19963510907)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_907fa19963510907)]
    fn rust_907fa19963510907(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_907fa19963510907"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_907fa19963510907(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_907FA19963510907,
        GROUP_NAME,
        "count_rust_b_insert_s_into_907fa19963510907"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_907fa19963510907)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_907fa19963510907)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_907fa19963510907)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_907fa19963510907)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_907fa19963510907)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_907fa19963510907)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_907fa19963510907)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_907fa19963510907)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_907fa19963510907)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_907fa19963510907)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_907fa19963510907)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_907fa19963510907)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_907fa19963510907)]
    fn reference_907fa19963510907(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_907fa19963510907"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_035b69251c5ea509(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_035B69251C5EA509,
        GROUP_NAME,
        "count_rust_b_t_mobile_mytouch_035b69251c5ea509"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_035b69251c5ea509)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_035b69251c5ea509)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_035b69251c5ea509)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_035b69251c5ea509)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_035b69251c5ea509)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_035b69251c5ea509)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_035b69251c5ea509)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_035b69251c5ea509)]
    #[bench::space_run(args = (8usize), setup = setup_rust_035b69251c5ea509)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_035b69251c5ea509)]
    #[bench::alternating(args = (10usize), setup = setup_rust_035b69251c5ea509)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_035b69251c5ea509)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_035b69251c5ea509)]
    fn rust_035b69251c5ea509(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_035b69251c5ea509"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_035b69251c5ea509(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_035B69251C5EA509,
        GROUP_NAME,
        "count_rust_b_t_mobile_mytouch_035b69251c5ea509"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_035b69251c5ea509)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_035b69251c5ea509)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_035b69251c5ea509)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_035b69251c5ea509)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_035b69251c5ea509)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_035b69251c5ea509)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_035b69251c5ea509)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_035b69251c5ea509)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_035b69251c5ea509)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_035b69251c5ea509)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_035b69251c5ea509)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_035b69251c5ea509)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_035b69251c5ea509)]
    fn reference_035b69251c5ea509(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_035b69251c5ea509"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a42aba5240c65127(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A42ABA5240C65127,
        GROUP_NAME,
        "count_pcre_b_boto3_jets3t_aws_a42aba5240c65127"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a42aba5240c65127)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a42aba5240c65127)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a42aba5240c65127)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a42aba5240c65127)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a42aba5240c65127)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a42aba5240c65127)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a42aba5240c65127)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a42aba5240c65127)]
    #[bench::space_run(args = (8usize), setup = setup_native_a42aba5240c65127)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a42aba5240c65127)]
    #[bench::alternating(args = (10usize), setup = setup_native_a42aba5240c65127)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a42aba5240c65127)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a42aba5240c65127)]
    fn native_a42aba5240c65127(input: support::Input) -> usize {
        let result = native_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a42aba5240c65127"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a42aba5240c65127(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A42ABA5240C65127,
        GROUP_NAME,
        "count_rust_b_boto3_jets3t_aws_a42aba5240c65127"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a42aba5240c65127)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a42aba5240c65127)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a42aba5240c65127)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a42aba5240c65127)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a42aba5240c65127)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a42aba5240c65127)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a42aba5240c65127)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a42aba5240c65127)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a42aba5240c65127)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a42aba5240c65127)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a42aba5240c65127)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a42aba5240c65127)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a42aba5240c65127)]
    fn rust_a42aba5240c65127(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a42aba5240c65127"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a42aba5240c65127(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A42ABA5240C65127,
        GROUP_NAME,
        "count_rust_b_boto3_jets3t_aws_a42aba5240c65127"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a42aba5240c65127)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a42aba5240c65127)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a42aba5240c65127)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a42aba5240c65127)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a42aba5240c65127)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a42aba5240c65127)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a42aba5240c65127)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a42aba5240c65127)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a42aba5240c65127)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a42aba5240c65127)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a42aba5240c65127)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a42aba5240c65127)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a42aba5240c65127)]
    fn reference_a42aba5240c65127(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a42aba5240c65127"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e216542c727076f7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E216542C727076F7,
        GROUP_NAME,
        "count_rust_b_true_false_s_e216542c727076f7"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e216542c727076f7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e216542c727076f7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e216542c727076f7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e216542c727076f7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e216542c727076f7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e216542c727076f7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e216542c727076f7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e216542c727076f7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e216542c727076f7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e216542c727076f7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e216542c727076f7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e216542c727076f7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e216542c727076f7)]
    fn rust_e216542c727076f7(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e216542c727076f7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e216542c727076f7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E216542C727076F7,
        GROUP_NAME,
        "count_rust_b_true_false_s_e216542c727076f7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e216542c727076f7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e216542c727076f7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e216542c727076f7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e216542c727076f7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e216542c727076f7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e216542c727076f7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e216542c727076f7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e216542c727076f7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e216542c727076f7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e216542c727076f7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e216542c727076f7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e216542c727076f7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e216542c727076f7)]
    fn reference_e216542c727076f7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e216542c727076f7"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_69d115c070c354bc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_69D115C070C354BC,
        GROUP_NAME,
        "count_rust_b_md5_sha1_s_69d115c070c354bc"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_69d115c070c354bc)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_69d115c070c354bc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_69d115c070c354bc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_69d115c070c354bc)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_69d115c070c354bc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_69d115c070c354bc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_69d115c070c354bc)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_69d115c070c354bc)]
    #[bench::space_run(args = (8usize), setup = setup_rust_69d115c070c354bc)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_69d115c070c354bc)]
    #[bench::alternating(args = (10usize), setup = setup_rust_69d115c070c354bc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_69d115c070c354bc)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_69d115c070c354bc)]
    fn rust_69d115c070c354bc(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_69d115c070c354bc"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_69d115c070c354bc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_69D115C070C354BC,
        GROUP_NAME,
        "count_rust_b_md5_sha1_s_69d115c070c354bc"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_69d115c070c354bc)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_69d115c070c354bc)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_69d115c070c354bc)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_69d115c070c354bc)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_69d115c070c354bc)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_69d115c070c354bc)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_69d115c070c354bc)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_69d115c070c354bc)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_69d115c070c354bc)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_69d115c070c354bc)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_69d115c070c354bc)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_69d115c070c354bc)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_69d115c070c354bc)]
    fn reference_69d115c070c354bc(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_69d115c070c354bc"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_fc7b6404a9c64d53(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_FC7B6404A9C64D53,
        GROUP_NAME,
        "count_rust_b_performance_schema_informa_fc7b6404a9c64d53"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_fc7b6404a9c64d53)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_fc7b6404a9c64d53)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_fc7b6404a9c64d53)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_fc7b6404a9c64d53)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_fc7b6404a9c64d53)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_fc7b6404a9c64d53)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_fc7b6404a9c64d53)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_fc7b6404a9c64d53)]
    #[bench::space_run(args = (8usize), setup = setup_rust_fc7b6404a9c64d53)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_fc7b6404a9c64d53)]
    #[bench::alternating(args = (10usize), setup = setup_rust_fc7b6404a9c64d53)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_fc7b6404a9c64d53)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_fc7b6404a9c64d53)]
    fn rust_fc7b6404a9c64d53(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_fc7b6404a9c64d53"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_fc7b6404a9c64d53(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FC7B6404A9C64D53,
        GROUP_NAME,
        "count_rust_b_performance_schema_informa_fc7b6404a9c64d53"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_fc7b6404a9c64d53)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_fc7b6404a9c64d53)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_fc7b6404a9c64d53)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_fc7b6404a9c64d53)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_fc7b6404a9c64d53)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_fc7b6404a9c64d53)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_fc7b6404a9c64d53)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_fc7b6404a9c64d53)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_fc7b6404a9c64d53)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_fc7b6404a9c64d53)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_fc7b6404a9c64d53)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_fc7b6404a9c64d53)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_fc7b6404a9c64d53)]
    fn reference_fc7b6404a9c64d53(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_fc7b6404a9c64d53"
        );
        std::hint::black_box(result)
    }
    fn setup_native_6686083d14387f91(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_6686083D14387F91,
        GROUP_NAME,
        "count_pcre_b_series_60_symbos_6686083d14387f91"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_6686083d14387f91)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_6686083d14387f91)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_6686083d14387f91)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_6686083d14387f91)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_6686083d14387f91)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_6686083d14387f91)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_6686083d14387f91)]
    #[bench::zero_run(args = (7usize), setup = setup_native_6686083d14387f91)]
    #[bench::space_run(args = (8usize), setup = setup_native_6686083d14387f91)]
    #[bench::newline_run(args = (9usize), setup = setup_native_6686083d14387f91)]
    #[bench::alternating(args = (10usize), setup = setup_native_6686083d14387f91)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_6686083d14387f91)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_6686083d14387f91)]
    fn native_6686083d14387f91(input: support::Input) -> usize {
        let result = native_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_6686083d14387f91"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6686083d14387f91(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6686083D14387F91,
        GROUP_NAME,
        "count_rust_b_series_60_symbos_6686083d14387f91"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6686083d14387f91)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6686083d14387f91)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6686083d14387f91)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6686083d14387f91)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6686083d14387f91)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6686083d14387f91)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6686083d14387f91)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6686083d14387f91)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6686083d14387f91)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6686083d14387f91)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6686083d14387f91)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6686083d14387f91)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6686083d14387f91)]
    fn rust_6686083d14387f91(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6686083d14387f91"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6686083d14387f91(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6686083D14387F91,
        GROUP_NAME,
        "count_rust_b_series_60_symbos_6686083d14387f91"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6686083d14387f91)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6686083d14387f91)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6686083d14387f91)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6686083d14387f91)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6686083d14387f91)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6686083d14387f91)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6686083d14387f91)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6686083d14387f91)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6686083d14387f91)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6686083d14387f91)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6686083d14387f91)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6686083d14387f91)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6686083d14387f91)]
    fn reference_6686083d14387f91(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6686083d14387f91"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d86a98be7c5e839d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D86A98BE7C5E839D,
        GROUP_NAME,
        "count_rust_b_length_count_value_d86a98be7c5e839d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d86a98be7c5e839d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d86a98be7c5e839d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d86a98be7c5e839d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d86a98be7c5e839d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d86a98be7c5e839d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d86a98be7c5e839d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d86a98be7c5e839d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d86a98be7c5e839d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d86a98be7c5e839d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d86a98be7c5e839d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d86a98be7c5e839d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d86a98be7c5e839d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d86a98be7c5e839d)]
    fn rust_d86a98be7c5e839d(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d86a98be7c5e839d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d86a98be7c5e839d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D86A98BE7C5E839D,
        GROUP_NAME,
        "count_rust_b_length_count_value_d86a98be7c5e839d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d86a98be7c5e839d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d86a98be7c5e839d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d86a98be7c5e839d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d86a98be7c5e839d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d86a98be7c5e839d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d86a98be7c5e839d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d86a98be7c5e839d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d86a98be7c5e839d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d86a98be7c5e839d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d86a98be7c5e839d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d86a98be7c5e839d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d86a98be7c5e839d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d86a98be7c5e839d)]
    fn reference_d86a98be7c5e839d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d86a98be7c5e839d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_70aa4188611aa5e5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_70AA4188611AA5E5,
        GROUP_NAME,
        "count_pcre_b_exec_shell_exec_70aa4188611aa5e5"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_70aa4188611aa5e5)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_70aa4188611aa5e5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_70aa4188611aa5e5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_70aa4188611aa5e5)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_70aa4188611aa5e5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_70aa4188611aa5e5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_70aa4188611aa5e5)]
    #[bench::zero_run(args = (7usize), setup = setup_native_70aa4188611aa5e5)]
    #[bench::space_run(args = (8usize), setup = setup_native_70aa4188611aa5e5)]
    #[bench::newline_run(args = (9usize), setup = setup_native_70aa4188611aa5e5)]
    #[bench::alternating(args = (10usize), setup = setup_native_70aa4188611aa5e5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_70aa4188611aa5e5)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_70aa4188611aa5e5)]
    fn native_70aa4188611aa5e5(input: support::Input) -> usize {
        let result = native_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_70aa4188611aa5e5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_70aa4188611aa5e5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_70AA4188611AA5E5,
        GROUP_NAME,
        "count_rust_b_exec_shell_exec_70aa4188611aa5e5"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_70aa4188611aa5e5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_70aa4188611aa5e5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_70aa4188611aa5e5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_70aa4188611aa5e5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_70aa4188611aa5e5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_70aa4188611aa5e5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_70aa4188611aa5e5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_70aa4188611aa5e5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_70aa4188611aa5e5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_70aa4188611aa5e5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_70aa4188611aa5e5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_70aa4188611aa5e5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_70aa4188611aa5e5)]
    fn rust_70aa4188611aa5e5(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_70aa4188611aa5e5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_70aa4188611aa5e5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_70AA4188611AA5E5,
        GROUP_NAME,
        "count_rust_b_exec_shell_exec_70aa4188611aa5e5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_70aa4188611aa5e5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_70aa4188611aa5e5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_70aa4188611aa5e5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_70aa4188611aa5e5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_70aa4188611aa5e5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_70aa4188611aa5e5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_70aa4188611aa5e5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_70aa4188611aa5e5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_70aa4188611aa5e5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_70aa4188611aa5e5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_70aa4188611aa5e5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_70aa4188611aa5e5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_70aa4188611aa5e5)]
    fn reference_70aa4188611aa5e5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_70aa4188611aa5e5"
        );
        std::hint::black_box(result)
    }
    fn setup_native_0855b6dcf96a4a42(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_0855B6DCF96A4A42,
        GROUP_NAME,
        "count_pcre_b_008_altresium_argus_0855b6dcf96a4a42"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_0855b6dcf96a4a42)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_0855b6dcf96a4a42)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_0855b6dcf96a4a42)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_0855b6dcf96a4a42)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_0855b6dcf96a4a42)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_0855b6dcf96a4a42)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_0855b6dcf96a4a42)]
    #[bench::zero_run(args = (7usize), setup = setup_native_0855b6dcf96a4a42)]
    #[bench::space_run(args = (8usize), setup = setup_native_0855b6dcf96a4a42)]
    #[bench::newline_run(args = (9usize), setup = setup_native_0855b6dcf96a4a42)]
    #[bench::alternating(args = (10usize), setup = setup_native_0855b6dcf96a4a42)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_0855b6dcf96a4a42)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_0855b6dcf96a4a42)]
    fn native_0855b6dcf96a4a42(input: support::Input) -> usize {
        let result = native_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_0855b6dcf96a4a42"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0855b6dcf96a4a42(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0855B6DCF96A4A42,
        GROUP_NAME,
        "count_rust_b_008_altresium_argus_0855b6dcf96a4a42"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0855b6dcf96a4a42)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0855b6dcf96a4a42)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0855b6dcf96a4a42)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0855b6dcf96a4a42)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0855b6dcf96a4a42)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0855b6dcf96a4a42)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0855b6dcf96a4a42)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0855b6dcf96a4a42)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0855b6dcf96a4a42)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0855b6dcf96a4a42)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0855b6dcf96a4a42)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0855b6dcf96a4a42)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0855b6dcf96a4a42)]
    fn rust_0855b6dcf96a4a42(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0855b6dcf96a4a42"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0855b6dcf96a4a42(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0855B6DCF96A4A42,
        GROUP_NAME,
        "count_rust_b_008_altresium_argus_0855b6dcf96a4a42"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0855b6dcf96a4a42)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0855b6dcf96a4a42)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0855b6dcf96a4a42)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0855b6dcf96a4a42)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0855b6dcf96a4a42)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0855b6dcf96a4a42)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0855b6dcf96a4a42)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0855b6dcf96a4a42)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0855b6dcf96a4a42)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0855b6dcf96a4a42)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0855b6dcf96a4a42)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0855b6dcf96a4a42)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0855b6dcf96a4a42)]
    fn reference_0855b6dcf96a4a42(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0855b6dcf96a4a42"
        );
        std::hint::black_box(result)
    }
    fn setup_native_9dabb6f1189150e5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_9DABB6F1189150E5,
        GROUP_NAME,
        "count_pcre_b_windows_update_agent_9dabb6f1189150e5"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_9dabb6f1189150e5)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_9dabb6f1189150e5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_9dabb6f1189150e5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_9dabb6f1189150e5)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_9dabb6f1189150e5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_9dabb6f1189150e5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_9dabb6f1189150e5)]
    #[bench::zero_run(args = (7usize), setup = setup_native_9dabb6f1189150e5)]
    #[bench::space_run(args = (8usize), setup = setup_native_9dabb6f1189150e5)]
    #[bench::newline_run(args = (9usize), setup = setup_native_9dabb6f1189150e5)]
    #[bench::alternating(args = (10usize), setup = setup_native_9dabb6f1189150e5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_9dabb6f1189150e5)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_9dabb6f1189150e5)]
    fn native_9dabb6f1189150e5(input: support::Input) -> usize {
        let result = native_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_9dabb6f1189150e5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9dabb6f1189150e5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9DABB6F1189150E5,
        GROUP_NAME,
        "count_rust_b_windows_update_agent_9dabb6f1189150e5"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9dabb6f1189150e5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9dabb6f1189150e5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9dabb6f1189150e5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9dabb6f1189150e5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9dabb6f1189150e5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9dabb6f1189150e5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9dabb6f1189150e5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9dabb6f1189150e5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9dabb6f1189150e5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9dabb6f1189150e5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9dabb6f1189150e5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9dabb6f1189150e5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9dabb6f1189150e5)]
    fn rust_9dabb6f1189150e5(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9dabb6f1189150e5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9dabb6f1189150e5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9DABB6F1189150E5,
        GROUP_NAME,
        "count_rust_b_windows_update_agent_9dabb6f1189150e5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9dabb6f1189150e5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9dabb6f1189150e5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9dabb6f1189150e5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9dabb6f1189150e5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9dabb6f1189150e5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9dabb6f1189150e5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9dabb6f1189150e5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9dabb6f1189150e5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9dabb6f1189150e5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9dabb6f1189150e5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9dabb6f1189150e5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9dabb6f1189150e5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9dabb6f1189150e5)]
    fn reference_9dabb6f1189150e5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9dabb6f1189150e5"
        );
        std::hint::black_box(result)
    }
    fn setup_native_4e93f1bc5002760a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_4E93F1BC5002760A,
        GROUP_NAME,
        "count_pcre_b_mobileiron_fireweb_jasmine_4e93f1bc5002760a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_4e93f1bc5002760a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_4e93f1bc5002760a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_4e93f1bc5002760a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_4e93f1bc5002760a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_4e93f1bc5002760a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_4e93f1bc5002760a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_4e93f1bc5002760a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_4e93f1bc5002760a)]
    #[bench::space_run(args = (8usize), setup = setup_native_4e93f1bc5002760a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_4e93f1bc5002760a)]
    #[bench::alternating(args = (10usize), setup = setup_native_4e93f1bc5002760a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_4e93f1bc5002760a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_4e93f1bc5002760a)]
    fn native_4e93f1bc5002760a(input: support::Input) -> usize {
        let result = native_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_4e93f1bc5002760a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4e93f1bc5002760a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4E93F1BC5002760A,
        GROUP_NAME,
        "count_rust_b_mobileiron_fireweb_jasmine_4e93f1bc5002760a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4e93f1bc5002760a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4e93f1bc5002760a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4e93f1bc5002760a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4e93f1bc5002760a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4e93f1bc5002760a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4e93f1bc5002760a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4e93f1bc5002760a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4e93f1bc5002760a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4e93f1bc5002760a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4e93f1bc5002760a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4e93f1bc5002760a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4e93f1bc5002760a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4e93f1bc5002760a)]
    fn rust_4e93f1bc5002760a(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4e93f1bc5002760a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4e93f1bc5002760a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4E93F1BC5002760A,
        GROUP_NAME,
        "count_rust_b_mobileiron_fireweb_jasmine_4e93f1bc5002760a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4e93f1bc5002760a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4e93f1bc5002760a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4e93f1bc5002760a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4e93f1bc5002760a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4e93f1bc5002760a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4e93f1bc5002760a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4e93f1bc5002760a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4e93f1bc5002760a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4e93f1bc5002760a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4e93f1bc5002760a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4e93f1bc5002760a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4e93f1bc5002760a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4e93f1bc5002760a)]
    fn reference_4e93f1bc5002760a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4e93f1bc5002760a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_6ed01f7f499ac7a0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_6ED01F7F499AC7A0,
        GROUP_NAME,
        "count_pcre_b_d_d_1_6ed01f7f499ac7a0"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_6ed01f7f499ac7a0)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_6ed01f7f499ac7a0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_6ed01f7f499ac7a0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_6ed01f7f499ac7a0)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_6ed01f7f499ac7a0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_6ed01f7f499ac7a0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_6ed01f7f499ac7a0)]
    #[bench::zero_run(args = (7usize), setup = setup_native_6ed01f7f499ac7a0)]
    #[bench::space_run(args = (8usize), setup = setup_native_6ed01f7f499ac7a0)]
    #[bench::newline_run(args = (9usize), setup = setup_native_6ed01f7f499ac7a0)]
    #[bench::alternating(args = (10usize), setup = setup_native_6ed01f7f499ac7a0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_6ed01f7f499ac7a0)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_6ed01f7f499ac7a0)]
    fn native_6ed01f7f499ac7a0(input: support::Input) -> usize {
        let result = native_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_6ed01f7f499ac7a0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6ed01f7f499ac7a0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6ED01F7F499AC7A0,
        GROUP_NAME,
        "count_rust_b_d_d_1_6ed01f7f499ac7a0"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6ed01f7f499ac7a0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6ed01f7f499ac7a0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6ed01f7f499ac7a0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6ed01f7f499ac7a0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6ed01f7f499ac7a0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6ed01f7f499ac7a0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6ed01f7f499ac7a0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6ed01f7f499ac7a0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6ed01f7f499ac7a0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6ed01f7f499ac7a0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6ed01f7f499ac7a0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6ed01f7f499ac7a0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6ed01f7f499ac7a0)]
    fn rust_6ed01f7f499ac7a0(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6ed01f7f499ac7a0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6ed01f7f499ac7a0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6ED01F7F499AC7A0,
        GROUP_NAME,
        "count_rust_b_d_d_1_6ed01f7f499ac7a0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6ed01f7f499ac7a0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6ed01f7f499ac7a0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6ed01f7f499ac7a0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6ed01f7f499ac7a0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6ed01f7f499ac7a0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6ed01f7f499ac7a0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6ed01f7f499ac7a0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6ed01f7f499ac7a0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6ed01f7f499ac7a0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6ed01f7f499ac7a0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6ed01f7f499ac7a0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6ed01f7f499ac7a0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6ed01f7f499ac7a0)]
    fn reference_6ed01f7f499ac7a0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6ed01f7f499ac7a0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_99e7c35e7d29474b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_99E7C35E7D29474B,
        GROUP_NAME,
        "count_rust_b_lenovo_lenovo_99e7c35e7d29474b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_99e7c35e7d29474b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_99e7c35e7d29474b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_99e7c35e7d29474b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_99e7c35e7d29474b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_99e7c35e7d29474b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_99e7c35e7d29474b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_99e7c35e7d29474b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_99e7c35e7d29474b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_99e7c35e7d29474b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_99e7c35e7d29474b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_99e7c35e7d29474b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_99e7c35e7d29474b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_99e7c35e7d29474b)]
    fn rust_99e7c35e7d29474b(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_99e7c35e7d29474b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_99e7c35e7d29474b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_99E7C35E7D29474B,
        GROUP_NAME,
        "count_rust_b_lenovo_lenovo_99e7c35e7d29474b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_99e7c35e7d29474b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_99e7c35e7d29474b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_99e7c35e7d29474b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_99e7c35e7d29474b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_99e7c35e7d29474b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_99e7c35e7d29474b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_99e7c35e7d29474b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_99e7c35e7d29474b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_99e7c35e7d29474b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_99e7c35e7d29474b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_99e7c35e7d29474b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_99e7c35e7d29474b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_99e7c35e7d29474b)]
    fn reference_99e7c35e7d29474b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_99e7c35e7d29474b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_59fc5fc8726a3118(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_59FC5FC8726A3118,
        GROUP_NAME,
        "count_pcre_b_0_9_0_59fc5fc8726a3118"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_59fc5fc8726a3118)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_59fc5fc8726a3118)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_59fc5fc8726a3118)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_59fc5fc8726a3118)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_59fc5fc8726a3118)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_59fc5fc8726a3118)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_59fc5fc8726a3118)]
    #[bench::zero_run(args = (7usize), setup = setup_native_59fc5fc8726a3118)]
    #[bench::space_run(args = (8usize), setup = setup_native_59fc5fc8726a3118)]
    #[bench::newline_run(args = (9usize), setup = setup_native_59fc5fc8726a3118)]
    #[bench::alternating(args = (10usize), setup = setup_native_59fc5fc8726a3118)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_59fc5fc8726a3118)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_59fc5fc8726a3118)]
    fn native_59fc5fc8726a3118(input: support::Input) -> usize {
        let result = native_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_59fc5fc8726a3118"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_59fc5fc8726a3118(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_59FC5FC8726A3118,
        GROUP_NAME,
        "count_rust_b_0_9_0_59fc5fc8726a3118"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_59fc5fc8726a3118)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_59fc5fc8726a3118)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_59fc5fc8726a3118)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_59fc5fc8726a3118)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_59fc5fc8726a3118)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_59fc5fc8726a3118)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_59fc5fc8726a3118)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_59fc5fc8726a3118)]
    #[bench::space_run(args = (8usize), setup = setup_rust_59fc5fc8726a3118)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_59fc5fc8726a3118)]
    #[bench::alternating(args = (10usize), setup = setup_rust_59fc5fc8726a3118)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_59fc5fc8726a3118)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_59fc5fc8726a3118)]
    fn rust_59fc5fc8726a3118(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_59fc5fc8726a3118"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_59fc5fc8726a3118(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_59FC5FC8726A3118,
        GROUP_NAME,
        "count_rust_b_0_9_0_59fc5fc8726a3118"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_59fc5fc8726a3118)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_59fc5fc8726a3118)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_59fc5fc8726a3118)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_59fc5fc8726a3118)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_59fc5fc8726a3118)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_59fc5fc8726a3118)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_59fc5fc8726a3118)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_59fc5fc8726a3118)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_59fc5fc8726a3118)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_59fc5fc8726a3118)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_59fc5fc8726a3118)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_59fc5fc8726a3118)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_59fc5fc8726a3118)]
    fn reference_59fc5fc8726a3118(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_59fc5fc8726a3118"
        );
        std::hint::black_box(result)
    }
    fn setup_native_00680b96475a712a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_00680B96475A712A,
        GROUP_NAME,
        "count_pcre_bgetmethod_load_w_00680b96475a712a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_00680b96475a712a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_00680b96475a712a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_00680b96475a712a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_00680b96475a712a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_00680b96475a712a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_00680b96475a712a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_00680b96475a712a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_00680b96475a712a)]
    #[bench::space_run(args = (8usize), setup = setup_native_00680b96475a712a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_00680b96475a712a)]
    #[bench::alternating(args = (10usize), setup = setup_native_00680b96475a712a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_00680b96475a712a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_00680b96475a712a)]
    fn native_00680b96475a712a(input: support::Input) -> usize {
        let result = native_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_00680b96475a712a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_00680b96475a712a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_00680B96475A712A,
        GROUP_NAME,
        "count_rust_bgetmethod_load_w_00680b96475a712a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_00680b96475a712a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_00680b96475a712a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_00680b96475a712a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_00680b96475a712a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_00680b96475a712a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_00680b96475a712a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_00680b96475a712a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_00680b96475a712a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_00680b96475a712a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_00680b96475a712a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_00680b96475a712a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_00680b96475a712a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_00680b96475a712a)]
    fn rust_00680b96475a712a(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_00680b96475a712a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_00680b96475a712a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_00680B96475A712A,
        GROUP_NAME,
        "count_rust_bgetmethod_load_w_00680b96475a712a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_00680b96475a712a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_00680b96475a712a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_00680b96475a712a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_00680b96475a712a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_00680b96475a712a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_00680b96475a712a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_00680b96475a712a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_00680b96475a712a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_00680b96475a712a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_00680b96475a712a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_00680b96475a712a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_00680b96475a712a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_00680b96475a712a)]
    fn reference_00680b96475a712a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_00680b96475a712a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_235510c7f5bbc78f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_235510C7F5BBC78F,
        GROUP_NAME,
        "count_pcre_baes_de_en_crypt_235510c7f5bbc78f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_235510c7f5bbc78f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_235510c7f5bbc78f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_235510c7f5bbc78f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_235510c7f5bbc78f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_235510c7f5bbc78f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_235510c7f5bbc78f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_235510c7f5bbc78f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_235510c7f5bbc78f)]
    #[bench::space_run(args = (8usize), setup = setup_native_235510c7f5bbc78f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_235510c7f5bbc78f)]
    #[bench::alternating(args = (10usize), setup = setup_native_235510c7f5bbc78f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_235510c7f5bbc78f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_235510c7f5bbc78f)]
    fn native_235510c7f5bbc78f(input: support::Input) -> usize {
        let result = native_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_235510c7f5bbc78f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_235510c7f5bbc78f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_235510C7F5BBC78F,
        GROUP_NAME,
        "count_rust_baes_de_en_crypt_235510c7f5bbc78f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_235510c7f5bbc78f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_235510c7f5bbc78f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_235510c7f5bbc78f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_235510c7f5bbc78f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_235510c7f5bbc78f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_235510c7f5bbc78f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_235510c7f5bbc78f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_235510c7f5bbc78f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_235510c7f5bbc78f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_235510c7f5bbc78f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_235510c7f5bbc78f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_235510c7f5bbc78f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_235510c7f5bbc78f)]
    fn rust_235510c7f5bbc78f(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_235510c7f5bbc78f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_235510c7f5bbc78f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_235510C7F5BBC78F,
        GROUP_NAME,
        "count_rust_baes_de_en_crypt_235510c7f5bbc78f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_235510c7f5bbc78f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_235510c7f5bbc78f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_235510c7f5bbc78f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_235510c7f5bbc78f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_235510c7f5bbc78f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_235510c7f5bbc78f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_235510c7f5bbc78f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_235510c7f5bbc78f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_235510c7f5bbc78f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_235510c7f5bbc78f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_235510c7f5bbc78f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_235510c7f5bbc78f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_235510c7f5bbc78f)]
    fn reference_235510c7f5bbc78f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_235510c7f5bbc78f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_34db874457f14e0f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_34DB874457F14E0F,
        GROUP_NAME,
        "count_pcre_baes_de_en_crypt_34db874457f14e0f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_34db874457f14e0f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_34db874457f14e0f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_34db874457f14e0f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_34db874457f14e0f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_34db874457f14e0f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_34db874457f14e0f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_34db874457f14e0f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_34db874457f14e0f)]
    #[bench::space_run(args = (8usize), setup = setup_native_34db874457f14e0f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_34db874457f14e0f)]
    #[bench::alternating(args = (10usize), setup = setup_native_34db874457f14e0f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_34db874457f14e0f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_34db874457f14e0f)]
    fn native_34db874457f14e0f(input: support::Input) -> usize {
        let result = native_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_34db874457f14e0f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_34db874457f14e0f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_34DB874457F14E0F,
        GROUP_NAME,
        "count_rust_baes_de_en_crypt_34db874457f14e0f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_34db874457f14e0f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_34db874457f14e0f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_34db874457f14e0f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_34db874457f14e0f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_34db874457f14e0f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_34db874457f14e0f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_34db874457f14e0f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_34db874457f14e0f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_34db874457f14e0f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_34db874457f14e0f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_34db874457f14e0f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_34db874457f14e0f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_34db874457f14e0f)]
    fn rust_34db874457f14e0f(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_34db874457f14e0f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_34db874457f14e0f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_34DB874457F14E0F,
        GROUP_NAME,
        "count_rust_baes_de_en_crypt_34db874457f14e0f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_34db874457f14e0f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_34db874457f14e0f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_34db874457f14e0f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_34db874457f14e0f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_34db874457f14e0f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_34db874457f14e0f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_34db874457f14e0f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_34db874457f14e0f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_34db874457f14e0f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_34db874457f14e0f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_34db874457f14e0f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_34db874457f14e0f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_34db874457f14e0f)]
    fn reference_34db874457f14e0f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_34db874457f14e0f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b0dc64ab8d31b5d6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B0DC64AB8D31B5D6,
        GROUP_NAME,
        "count_pcre_bupdate_s_a_z_b0dc64ab8d31b5d6"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b0dc64ab8d31b5d6)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b0dc64ab8d31b5d6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b0dc64ab8d31b5d6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b0dc64ab8d31b5d6)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b0dc64ab8d31b5d6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b0dc64ab8d31b5d6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b0dc64ab8d31b5d6)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b0dc64ab8d31b5d6)]
    #[bench::space_run(args = (8usize), setup = setup_native_b0dc64ab8d31b5d6)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b0dc64ab8d31b5d6)]
    #[bench::alternating(args = (10usize), setup = setup_native_b0dc64ab8d31b5d6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b0dc64ab8d31b5d6)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b0dc64ab8d31b5d6)]
    fn native_b0dc64ab8d31b5d6(input: support::Input) -> usize {
        let result = native_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b0dc64ab8d31b5d6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b0dc64ab8d31b5d6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B0DC64AB8D31B5D6,
        GROUP_NAME,
        "count_rust_bupdate_s_a_z_b0dc64ab8d31b5d6"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b0dc64ab8d31b5d6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b0dc64ab8d31b5d6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b0dc64ab8d31b5d6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b0dc64ab8d31b5d6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b0dc64ab8d31b5d6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b0dc64ab8d31b5d6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b0dc64ab8d31b5d6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b0dc64ab8d31b5d6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b0dc64ab8d31b5d6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b0dc64ab8d31b5d6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b0dc64ab8d31b5d6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b0dc64ab8d31b5d6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b0dc64ab8d31b5d6)]
    fn rust_b0dc64ab8d31b5d6(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b0dc64ab8d31b5d6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b0dc64ab8d31b5d6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B0DC64AB8D31B5D6,
        GROUP_NAME,
        "count_rust_bupdate_s_a_z_b0dc64ab8d31b5d6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b0dc64ab8d31b5d6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b0dc64ab8d31b5d6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b0dc64ab8d31b5d6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b0dc64ab8d31b5d6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b0dc64ab8d31b5d6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b0dc64ab8d31b5d6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b0dc64ab8d31b5d6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b0dc64ab8d31b5d6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b0dc64ab8d31b5d6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b0dc64ab8d31b5d6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b0dc64ab8d31b5d6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b0dc64ab8d31b5d6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b0dc64ab8d31b5d6)]
    fn reference_b0dc64ab8d31b5d6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b0dc64ab8d31b5d6"
        );
        std::hint::black_box(result)
    }
    fn setup_native_019c7013b84a15d8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_019C7013B84A15D8,
        GROUP_NAME,
        "count_pcre_bsqlite_create_aggregate_n_019c7013b84a15d8"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_019c7013b84a15d8)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_019c7013b84a15d8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_019c7013b84a15d8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_019c7013b84a15d8)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_019c7013b84a15d8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_019c7013b84a15d8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_019c7013b84a15d8)]
    #[bench::zero_run(args = (7usize), setup = setup_native_019c7013b84a15d8)]
    #[bench::space_run(args = (8usize), setup = setup_native_019c7013b84a15d8)]
    #[bench::newline_run(args = (9usize), setup = setup_native_019c7013b84a15d8)]
    #[bench::alternating(args = (10usize), setup = setup_native_019c7013b84a15d8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_019c7013b84a15d8)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_019c7013b84a15d8)]
    fn native_019c7013b84a15d8(input: support::Input) -> usize {
        let result = native_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_019c7013b84a15d8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_019c7013b84a15d8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_019C7013B84A15D8,
        GROUP_NAME,
        "count_rust_bsqlite_create_aggregate_n_019c7013b84a15d8"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_019c7013b84a15d8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_019c7013b84a15d8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_019c7013b84a15d8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_019c7013b84a15d8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_019c7013b84a15d8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_019c7013b84a15d8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_019c7013b84a15d8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_019c7013b84a15d8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_019c7013b84a15d8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_019c7013b84a15d8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_019c7013b84a15d8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_019c7013b84a15d8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_019c7013b84a15d8)]
    fn rust_019c7013b84a15d8(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_019c7013b84a15d8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_019c7013b84a15d8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_019C7013B84A15D8,
        GROUP_NAME,
        "count_rust_bsqlite_create_aggregate_n_019c7013b84a15d8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_019c7013b84a15d8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_019c7013b84a15d8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_019c7013b84a15d8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_019c7013b84a15d8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_019c7013b84a15d8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_019c7013b84a15d8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_019c7013b84a15d8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_019c7013b84a15d8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_019c7013b84a15d8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_019c7013b84a15d8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_019c7013b84a15d8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_019c7013b84a15d8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_019c7013b84a15d8)]
    fn reference_019c7013b84a15d8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_019c7013b84a15d8"
        );
        std::hint::black_box(result)
    }
    fn setup_native_039ace58907c56a9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_039ACE58907C56A9,
        GROUP_NAME,
        "count_pcre_barray_udiff_n_t_039ace58907c56a9"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_039ace58907c56a9)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_039ace58907c56a9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_039ace58907c56a9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_039ace58907c56a9)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_039ace58907c56a9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_039ace58907c56a9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_039ace58907c56a9)]
    #[bench::zero_run(args = (7usize), setup = setup_native_039ace58907c56a9)]
    #[bench::space_run(args = (8usize), setup = setup_native_039ace58907c56a9)]
    #[bench::newline_run(args = (9usize), setup = setup_native_039ace58907c56a9)]
    #[bench::alternating(args = (10usize), setup = setup_native_039ace58907c56a9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_039ace58907c56a9)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_039ace58907c56a9)]
    fn native_039ace58907c56a9(input: support::Input) -> usize {
        let result = native_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_039ace58907c56a9"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_039ace58907c56a9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_039ACE58907C56A9,
        GROUP_NAME,
        "count_rust_barray_udiff_n_t_039ace58907c56a9"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_039ace58907c56a9)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_039ace58907c56a9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_039ace58907c56a9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_039ace58907c56a9)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_039ace58907c56a9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_039ace58907c56a9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_039ace58907c56a9)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_039ace58907c56a9)]
    #[bench::space_run(args = (8usize), setup = setup_rust_039ace58907c56a9)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_039ace58907c56a9)]
    #[bench::alternating(args = (10usize), setup = setup_rust_039ace58907c56a9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_039ace58907c56a9)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_039ace58907c56a9)]
    fn rust_039ace58907c56a9(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_039ace58907c56a9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_039ace58907c56a9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_039ACE58907C56A9,
        GROUP_NAME,
        "count_rust_barray_udiff_n_t_039ace58907c56a9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_039ace58907c56a9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_039ace58907c56a9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_039ace58907c56a9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_039ace58907c56a9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_039ace58907c56a9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_039ace58907c56a9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_039ace58907c56a9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_039ace58907c56a9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_039ace58907c56a9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_039ace58907c56a9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_039ace58907c56a9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_039ace58907c56a9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_039ace58907c56a9)]
    fn reference_039ace58907c56a9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_039ace58907c56a9"
        );
        std::hint::black_box(result)
    }
    fn setup_native_08b9802c84c2e10e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_08B9802C84C2E10E,
        GROUP_NAME,
        "count_pcre_busort_n_t_0_08b9802c84c2e10e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_08b9802c84c2e10e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_08b9802c84c2e10e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_08b9802c84c2e10e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_08b9802c84c2e10e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_08b9802c84c2e10e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_08b9802c84c2e10e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_08b9802c84c2e10e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_08b9802c84c2e10e)]
    #[bench::space_run(args = (8usize), setup = setup_native_08b9802c84c2e10e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_08b9802c84c2e10e)]
    #[bench::alternating(args = (10usize), setup = setup_native_08b9802c84c2e10e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_08b9802c84c2e10e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_08b9802c84c2e10e)]
    fn native_08b9802c84c2e10e(input: support::Input) -> usize {
        let result = native_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_08b9802c84c2e10e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_08b9802c84c2e10e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_08B9802C84C2E10E,
        GROUP_NAME,
        "count_rust_busort_n_t_0_08b9802c84c2e10e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_08b9802c84c2e10e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_08b9802c84c2e10e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_08b9802c84c2e10e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_08b9802c84c2e10e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_08b9802c84c2e10e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_08b9802c84c2e10e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_08b9802c84c2e10e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_08b9802c84c2e10e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_08b9802c84c2e10e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_08b9802c84c2e10e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_08b9802c84c2e10e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_08b9802c84c2e10e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_08b9802c84c2e10e)]
    fn rust_08b9802c84c2e10e(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_08b9802c84c2e10e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_08b9802c84c2e10e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_08B9802C84C2E10E,
        GROUP_NAME,
        "count_rust_busort_n_t_0_08b9802c84c2e10e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_08b9802c84c2e10e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_08b9802c84c2e10e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_08b9802c84c2e10e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_08b9802c84c2e10e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_08b9802c84c2e10e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_08b9802c84c2e10e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_08b9802c84c2e10e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_08b9802c84c2e10e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_08b9802c84c2e10e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_08b9802c84c2e10e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_08b9802c84c2e10e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_08b9802c84c2e10e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_08b9802c84c2e10e)]
    fn reference_08b9802c84c2e10e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_08b9802c84c2e10e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_08e2a6fe54d5cc96(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_08E2A6FE54D5CC96,
        GROUP_NAME,
        "count_pcre_breflectionfunction_n_t_0_08e2a6fe54d5cc96"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_08e2a6fe54d5cc96)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_08e2a6fe54d5cc96)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_08e2a6fe54d5cc96)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_08e2a6fe54d5cc96)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_08e2a6fe54d5cc96)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_08e2a6fe54d5cc96)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_08e2a6fe54d5cc96)]
    #[bench::zero_run(args = (7usize), setup = setup_native_08e2a6fe54d5cc96)]
    #[bench::space_run(args = (8usize), setup = setup_native_08e2a6fe54d5cc96)]
    #[bench::newline_run(args = (9usize), setup = setup_native_08e2a6fe54d5cc96)]
    #[bench::alternating(args = (10usize), setup = setup_native_08e2a6fe54d5cc96)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_08e2a6fe54d5cc96)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_08e2a6fe54d5cc96)]
    fn native_08e2a6fe54d5cc96(input: support::Input) -> usize {
        let result = native_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_08e2a6fe54d5cc96"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_08e2a6fe54d5cc96(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_08E2A6FE54D5CC96,
        GROUP_NAME,
        "count_rust_breflectionfunction_n_t_0_08e2a6fe54d5cc96"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_08e2a6fe54d5cc96)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_08e2a6fe54d5cc96)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_08e2a6fe54d5cc96)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_08e2a6fe54d5cc96)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_08e2a6fe54d5cc96)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_08e2a6fe54d5cc96)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_08e2a6fe54d5cc96)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_08e2a6fe54d5cc96)]
    #[bench::space_run(args = (8usize), setup = setup_rust_08e2a6fe54d5cc96)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_08e2a6fe54d5cc96)]
    #[bench::alternating(args = (10usize), setup = setup_rust_08e2a6fe54d5cc96)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_08e2a6fe54d5cc96)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_08e2a6fe54d5cc96)]
    fn rust_08e2a6fe54d5cc96(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_08e2a6fe54d5cc96"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_08e2a6fe54d5cc96(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_08E2A6FE54D5CC96,
        GROUP_NAME,
        "count_rust_breflectionfunction_n_t_0_08e2a6fe54d5cc96"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_08e2a6fe54d5cc96)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_08e2a6fe54d5cc96)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_08e2a6fe54d5cc96)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_08e2a6fe54d5cc96)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_08e2a6fe54d5cc96)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_08e2a6fe54d5cc96)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_08e2a6fe54d5cc96)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_08e2a6fe54d5cc96)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_08e2a6fe54d5cc96)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_08e2a6fe54d5cc96)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_08e2a6fe54d5cc96)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_08e2a6fe54d5cc96)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_08e2a6fe54d5cc96)]
    fn reference_08e2a6fe54d5cc96(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_08e2a6fe54d5cc96"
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
                criterion::BenchmarkId::new(NATIVE_C5E178334122A8AF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c5e178334122a8af(regime);
                    bencher.iter(|| native_c5e178334122a8af(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C5E178334122A8AF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c5e178334122a8af(regime);
                    bencher.iter(|| rust_c5e178334122a8af(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C5E178334122A8AF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c5e178334122a8af(regime);
                    bencher.iter(|| reference_c5e178334122a8af(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A35FCF76BB77E85E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a35fcf76bb77e85e(regime);
                    bencher.iter(|| rust_a35fcf76bb77e85e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A35FCF76BB77E85E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a35fcf76bb77e85e(regime);
                    bencher.iter(|| reference_a35fcf76bb77e85e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_EFE13FE84A452BD6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_efe13fe84a452bd6(regime);
                    bencher.iter(|| native_efe13fe84a452bd6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_EFE13FE84A452BD6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_efe13fe84a452bd6(regime);
                    bencher.iter(|| rust_efe13fe84a452bd6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_EFE13FE84A452BD6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_efe13fe84a452bd6(regime);
                    bencher.iter(|| reference_efe13fe84a452bd6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D97D9FF7B5AD89FF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d97d9ff7b5ad89ff(regime);
                    bencher.iter(|| native_d97d9ff7b5ad89ff(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D97D9FF7B5AD89FF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d97d9ff7b5ad89ff(regime);
                    bencher.iter(|| rust_d97d9ff7b5ad89ff(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D97D9FF7B5AD89FF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d97d9ff7b5ad89ff(regime);
                    bencher.iter(|| reference_d97d9ff7b5ad89ff(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_3C16EF1BBB669F05.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_3c16ef1bbb669f05(regime);
                    bencher.iter(|| native_3c16ef1bbb669f05(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3C16EF1BBB669F05.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3c16ef1bbb669f05(regime);
                    bencher.iter(|| rust_3c16ef1bbb669f05(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3C16EF1BBB669F05.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3c16ef1bbb669f05(regime);
                    bencher.iter(|| reference_3c16ef1bbb669f05(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F5C1DA88AEAA49E3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f5c1da88aeaa49e3(regime);
                    bencher.iter(|| rust_f5c1da88aeaa49e3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F5C1DA88AEAA49E3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f5c1da88aeaa49e3(regime);
                    bencher.iter(|| reference_f5c1da88aeaa49e3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_780075BB24A61471.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_780075bb24a61471(regime);
                    bencher.iter(|| native_780075bb24a61471(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_780075BB24A61471.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_780075bb24a61471(regime);
                    bencher.iter(|| rust_780075bb24a61471(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_780075BB24A61471.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_780075bb24a61471(regime);
                    bencher.iter(|| reference_780075bb24a61471(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E3F6DEF7C834A3C2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e3f6def7c834a3c2(regime);
                    bencher.iter(|| native_e3f6def7c834a3c2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E3F6DEF7C834A3C2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e3f6def7c834a3c2(regime);
                    bencher.iter(|| rust_e3f6def7c834a3c2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E3F6DEF7C834A3C2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e3f6def7c834a3c2(regime);
                    bencher.iter(|| reference_e3f6def7c834a3c2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_840280BBCDD15BA0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_840280bbcdd15ba0(regime);
                    bencher.iter(|| native_840280bbcdd15ba0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_840280BBCDD15BA0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_840280bbcdd15ba0(regime);
                    bencher.iter(|| rust_840280bbcdd15ba0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_840280BBCDD15BA0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_840280bbcdd15ba0(regime);
                    bencher.iter(|| reference_840280bbcdd15ba0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_907FA19963510907.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_907fa19963510907(regime);
                    bencher.iter(|| rust_907fa19963510907(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_907FA19963510907.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_907fa19963510907(regime);
                    bencher.iter(|| reference_907fa19963510907(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_035B69251C5EA509.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_035b69251c5ea509(regime);
                    bencher.iter(|| rust_035b69251c5ea509(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_035B69251C5EA509.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_035b69251c5ea509(regime);
                    bencher.iter(|| reference_035b69251c5ea509(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A42ABA5240C65127.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a42aba5240c65127(regime);
                    bencher.iter(|| native_a42aba5240c65127(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A42ABA5240C65127.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a42aba5240c65127(regime);
                    bencher.iter(|| rust_a42aba5240c65127(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A42ABA5240C65127.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a42aba5240c65127(regime);
                    bencher.iter(|| reference_a42aba5240c65127(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E216542C727076F7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e216542c727076f7(regime);
                    bencher.iter(|| rust_e216542c727076f7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E216542C727076F7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e216542c727076f7(regime);
                    bencher.iter(|| reference_e216542c727076f7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_69D115C070C354BC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_69d115c070c354bc(regime);
                    bencher.iter(|| rust_69d115c070c354bc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_69D115C070C354BC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_69d115c070c354bc(regime);
                    bencher.iter(|| reference_69d115c070c354bc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FC7B6404A9C64D53.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_fc7b6404a9c64d53(regime);
                    bencher.iter(|| rust_fc7b6404a9c64d53(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FC7B6404A9C64D53.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_fc7b6404a9c64d53(regime);
                    bencher.iter(|| reference_fc7b6404a9c64d53(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_6686083D14387F91.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_6686083d14387f91(regime);
                    bencher.iter(|| native_6686083d14387f91(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6686083D14387F91.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6686083d14387f91(regime);
                    bencher.iter(|| rust_6686083d14387f91(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6686083D14387F91.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6686083d14387f91(regime);
                    bencher.iter(|| reference_6686083d14387f91(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D86A98BE7C5E839D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d86a98be7c5e839d(regime);
                    bencher.iter(|| rust_d86a98be7c5e839d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D86A98BE7C5E839D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d86a98be7c5e839d(regime);
                    bencher.iter(|| reference_d86a98be7c5e839d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_70AA4188611AA5E5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_70aa4188611aa5e5(regime);
                    bencher.iter(|| native_70aa4188611aa5e5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_70AA4188611AA5E5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_70aa4188611aa5e5(regime);
                    bencher.iter(|| rust_70aa4188611aa5e5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_70AA4188611AA5E5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_70aa4188611aa5e5(regime);
                    bencher.iter(|| reference_70aa4188611aa5e5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_0855B6DCF96A4A42.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_0855b6dcf96a4a42(regime);
                    bencher.iter(|| native_0855b6dcf96a4a42(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0855B6DCF96A4A42.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0855b6dcf96a4a42(regime);
                    bencher.iter(|| rust_0855b6dcf96a4a42(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0855B6DCF96A4A42.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0855b6dcf96a4a42(regime);
                    bencher.iter(|| reference_0855b6dcf96a4a42(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_9DABB6F1189150E5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_9dabb6f1189150e5(regime);
                    bencher.iter(|| native_9dabb6f1189150e5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9DABB6F1189150E5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9dabb6f1189150e5(regime);
                    bencher.iter(|| rust_9dabb6f1189150e5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9DABB6F1189150E5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9dabb6f1189150e5(regime);
                    bencher.iter(|| reference_9dabb6f1189150e5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_4E93F1BC5002760A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_4e93f1bc5002760a(regime);
                    bencher.iter(|| native_4e93f1bc5002760a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4E93F1BC5002760A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4e93f1bc5002760a(regime);
                    bencher.iter(|| rust_4e93f1bc5002760a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4E93F1BC5002760A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4e93f1bc5002760a(regime);
                    bencher.iter(|| reference_4e93f1bc5002760a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_6ED01F7F499AC7A0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_6ed01f7f499ac7a0(regime);
                    bencher.iter(|| native_6ed01f7f499ac7a0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6ED01F7F499AC7A0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6ed01f7f499ac7a0(regime);
                    bencher.iter(|| rust_6ed01f7f499ac7a0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6ED01F7F499AC7A0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6ed01f7f499ac7a0(regime);
                    bencher.iter(|| reference_6ed01f7f499ac7a0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_99E7C35E7D29474B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_99e7c35e7d29474b(regime);
                    bencher.iter(|| rust_99e7c35e7d29474b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_99E7C35E7D29474B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_99e7c35e7d29474b(regime);
                    bencher.iter(|| reference_99e7c35e7d29474b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_59FC5FC8726A3118.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_59fc5fc8726a3118(regime);
                    bencher.iter(|| native_59fc5fc8726a3118(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_59FC5FC8726A3118.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_59fc5fc8726a3118(regime);
                    bencher.iter(|| rust_59fc5fc8726a3118(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_59FC5FC8726A3118.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_59fc5fc8726a3118(regime);
                    bencher.iter(|| reference_59fc5fc8726a3118(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_00680B96475A712A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_00680b96475a712a(regime);
                    bencher.iter(|| native_00680b96475a712a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_00680B96475A712A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_00680b96475a712a(regime);
                    bencher.iter(|| rust_00680b96475a712a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_00680B96475A712A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_00680b96475a712a(regime);
                    bencher.iter(|| reference_00680b96475a712a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_235510C7F5BBC78F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_235510c7f5bbc78f(regime);
                    bencher.iter(|| native_235510c7f5bbc78f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_235510C7F5BBC78F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_235510c7f5bbc78f(regime);
                    bencher.iter(|| rust_235510c7f5bbc78f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_235510C7F5BBC78F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_235510c7f5bbc78f(regime);
                    bencher.iter(|| reference_235510c7f5bbc78f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_34DB874457F14E0F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_34db874457f14e0f(regime);
                    bencher.iter(|| native_34db874457f14e0f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_34DB874457F14E0F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_34db874457f14e0f(regime);
                    bencher.iter(|| rust_34db874457f14e0f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_34DB874457F14E0F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_34db874457f14e0f(regime);
                    bencher.iter(|| reference_34db874457f14e0f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B0DC64AB8D31B5D6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b0dc64ab8d31b5d6(regime);
                    bencher.iter(|| native_b0dc64ab8d31b5d6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B0DC64AB8D31B5D6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b0dc64ab8d31b5d6(regime);
                    bencher.iter(|| rust_b0dc64ab8d31b5d6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B0DC64AB8D31B5D6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b0dc64ab8d31b5d6(regime);
                    bencher.iter(|| reference_b0dc64ab8d31b5d6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_019C7013B84A15D8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_019c7013b84a15d8(regime);
                    bencher.iter(|| native_019c7013b84a15d8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_019C7013B84A15D8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_019c7013b84a15d8(regime);
                    bencher.iter(|| rust_019c7013b84a15d8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_019C7013B84A15D8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_019c7013b84a15d8(regime);
                    bencher.iter(|| reference_019c7013b84a15d8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_039ACE58907C56A9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_039ace58907c56a9(regime);
                    bencher.iter(|| native_039ace58907c56a9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_039ACE58907C56A9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_039ace58907c56a9(regime);
                    bencher.iter(|| rust_039ace58907c56a9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_039ACE58907C56A9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_039ace58907c56a9(regime);
                    bencher.iter(|| reference_039ace58907c56a9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_08B9802C84C2E10E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_08b9802c84c2e10e(regime);
                    bencher.iter(|| native_08b9802c84c2e10e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_08B9802C84C2E10E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_08b9802c84c2e10e(regime);
                    bencher.iter(|| rust_08b9802c84c2e10e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_08B9802C84C2E10E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_08b9802c84c2e10e(regime);
                    bencher.iter(|| reference_08b9802c84c2e10e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_08E2A6FE54D5CC96.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_08e2a6fe54d5cc96(regime);
                    bencher.iter(|| native_08e2a6fe54d5cc96(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_08E2A6FE54D5CC96.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_08e2a6fe54d5cc96(regime);
                    bencher.iter(|| rust_08e2a6fe54d5cc96(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_08E2A6FE54D5CC96.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_08e2a6fe54d5cc96(regime);
                    bencher.iter(|| reference_08e2a6fe54d5cc96(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_C5E178334122A8AF , RUST_C5E178334122A8AF , REFERENCE_C5E178334122A8AF , RUST_A35FCF76BB77E85E , REFERENCE_A35FCF76BB77E85E , NATIVE_EFE13FE84A452BD6 , RUST_EFE13FE84A452BD6 , REFERENCE_EFE13FE84A452BD6 , NATIVE_D97D9FF7B5AD89FF , RUST_D97D9FF7B5AD89FF , REFERENCE_D97D9FF7B5AD89FF , NATIVE_3C16EF1BBB669F05 , RUST_3C16EF1BBB669F05 , REFERENCE_3C16EF1BBB669F05 , RUST_F5C1DA88AEAA49E3 , REFERENCE_F5C1DA88AEAA49E3 , NATIVE_780075BB24A61471 , RUST_780075BB24A61471 , REFERENCE_780075BB24A61471 , NATIVE_E3F6DEF7C834A3C2 , RUST_E3F6DEF7C834A3C2 , REFERENCE_E3F6DEF7C834A3C2 , NATIVE_840280BBCDD15BA0 , RUST_840280BBCDD15BA0 , REFERENCE_840280BBCDD15BA0 , RUST_907FA19963510907 , REFERENCE_907FA19963510907 , RUST_035B69251C5EA509 , REFERENCE_035B69251C5EA509 , NATIVE_A42ABA5240C65127 , RUST_A42ABA5240C65127 , REFERENCE_A42ABA5240C65127 , RUST_E216542C727076F7 , REFERENCE_E216542C727076F7 , RUST_69D115C070C354BC , REFERENCE_69D115C070C354BC , RUST_FC7B6404A9C64D53 , REFERENCE_FC7B6404A9C64D53 , NATIVE_6686083D14387F91 , RUST_6686083D14387F91 , REFERENCE_6686083D14387F91 , RUST_D86A98BE7C5E839D , REFERENCE_D86A98BE7C5E839D , NATIVE_70AA4188611AA5E5 , RUST_70AA4188611AA5E5 , REFERENCE_70AA4188611AA5E5 , NATIVE_0855B6DCF96A4A42 , RUST_0855B6DCF96A4A42 , REFERENCE_0855B6DCF96A4A42 , NATIVE_9DABB6F1189150E5 , RUST_9DABB6F1189150E5 , REFERENCE_9DABB6F1189150E5 , NATIVE_4E93F1BC5002760A , RUST_4E93F1BC5002760A , REFERENCE_4E93F1BC5002760A , NATIVE_6ED01F7F499AC7A0 , RUST_6ED01F7F499AC7A0 , REFERENCE_6ED01F7F499AC7A0 , RUST_99E7C35E7D29474B , REFERENCE_99E7C35E7D29474B , NATIVE_59FC5FC8726A3118 , RUST_59FC5FC8726A3118 , REFERENCE_59FC5FC8726A3118 , NATIVE_00680B96475A712A , RUST_00680B96475A712A , REFERENCE_00680B96475A712A , NATIVE_235510C7F5BBC78F , RUST_235510C7F5BBC78F , REFERENCE_235510C7F5BBC78F , NATIVE_34DB874457F14E0F , RUST_34DB874457F14E0F , REFERENCE_34DB874457F14E0F , NATIVE_B0DC64AB8D31B5D6 , RUST_B0DC64AB8D31B5D6 , REFERENCE_B0DC64AB8D31B5D6 , NATIVE_019C7013B84A15D8 , RUST_019C7013B84A15D8 , REFERENCE_019C7013B84A15D8 , NATIVE_039ACE58907C56A9 , RUST_039ACE58907C56A9 , REFERENCE_039ACE58907C56A9 , NATIVE_08B9802C84C2E10E , RUST_08B9802C84C2E10E , REFERENCE_08B9802C84C2E10E , NATIVE_08E2A6FE54D5CC96 , RUST_08E2A6FE54D5CC96 , REFERENCE_08E2A6FE54D5CC96] , } , } ,);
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
