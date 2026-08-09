//! Count workloads for related pcre expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_pcre_alternation_ascii_002";
regexity::regex!(Native0, "(?<id>[0-9-]+|latest)/extended", dialect = Pcre);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "(?<id>[0-9-]+|latest)/extended", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(
    Native1,
    "(|Trace|Debug|Info|Warn|Error|Fatal)(,(Trace|Debug|Info|Warn|Error|Fatal))*",
    dialect = Pcre
);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(
    Rust1,
    "(|Trace|Debug|Info|Warn|Error|Fatal)(,(Trace|Debug|Info|Warn|Error|Fatal))*",
    dialect = Rust
);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(Native2, "(WIN|WINDOWS)([0-9]+)", dialect = Pcre);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, "(WIN|WINDOWS)([0-9]+)", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(Native3, "(last|previous)([0-9]*)", dialect = Pcre);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Rust3, "(last|previous)([0-9]*)", dialect = Rust);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(
    Native4,
    "(%23|#)(access(?:_|%5f)callback|pre(?:_|%5f)render|post(?:_|%5f)render|lazy(?:_|%5f)builder)",
    dialect = Pcre
);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(
    Rust4,
    "(%23|#)(access(?:_|%5f)callback|pre(?:_|%5f)render|post(?:_|%5f)render|lazy(?:_|%5f)builder)",
    dialect = Rust
);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(
    Native5,
    "(\\\\97|\\\\x61)(s|\\\\115|\\\\x73)(s|\\\\115|\\\\x73)(e|\\\\101|\\\\x65)(r|\\\\114|\\\\x72)(t|\\\\116|\\\\x74)(\\(|\\\\x28|\\\\40)",
    dialect = Pcre
);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(
    Rust5,
    "(\\\\97|\\\\x61)(s|\\\\115|\\\\x73)(s|\\\\115|\\\\x73)(e|\\\\101|\\\\x65)(r|\\\\114|\\\\x72)(t|\\\\116|\\\\x74)(\\(|\\\\x28|\\\\40)",
    dialect = Rust
);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(
    Native6,
    "(\\\\x65|\\\\101)(v|\\\\x76|\\\\118)(a|\\\\x61|\\\\97)(l|\\\\x6c|\\\\108)(\\(|\\\\x28|\\\\40)",
    dialect = Pcre
);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(
    Rust6,
    "(\\\\x65|\\\\101)(v|\\\\x76|\\\\118)(a|\\\\x61|\\\\97)(l|\\\\x6c|\\\\108)(\\(|\\\\x28|\\\\40)",
    dialect = Rust
);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(Native7, "(&#|\\\\)[xX]([0-9a-fA-F]+);?", dialect = Pcre);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Rust7, "(&#|\\\\)[xX]([0-9a-fA-F]+);?", dialect = Rust);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(Native8, "(!|%21)(-|%2D|)+(>|%3E)", dialect = Pcre);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Rust8, "(!|%21)(-|%2D|)+(>|%3E)", dialect = Rust);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(Native9, "(version|safari)\\/([0-9.]+)", dialect = Pcre);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Rust9, "(version|safari)\\/([0-9.]+)", dialect = Rust);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(Native10, "(en|de)crypt(ion|ed\\.)", dialect = Pcre);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Rust10, "(en|de)crypt(ion|ed\\.)", dialect = Rust);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(Native11, "(name|manifest) unknown", dialect = Pcre);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Rust11, "(name|manifest) unknown", dialect = Rust);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(
    Native12,
    "(a|\\\\97|\\\\x61)(\\\\115|\\\\x73)(s|\\\\115|\\\\x73)(e|\\\\101|\\\\x65)(r|\\\\114|\\\\x72)(t|\\\\116|\\\\x74)(\\(|\\\\x28|\\\\40)",
    dialect = Pcre
);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(
    Rust12,
    "(a|\\\\97|\\\\x61)(\\\\115|\\\\x73)(s|\\\\115|\\\\x73)(e|\\\\101|\\\\x65)(r|\\\\114|\\\\x72)(t|\\\\116|\\\\x74)(\\(|\\\\x28|\\\\40)",
    dialect = Rust
);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(
    Native13,
    "(e|\\\\x65|\\\\101)(\\\\x76|\\\\118)(a|\\\\x61|\\\\97)(l|\\\\x6c|\\\\108)(\\(|\\\\x28|\\\\40)",
    dialect = Pcre
);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(
    Rust13,
    "(e|\\\\x65|\\\\101)(\\\\x76|\\\\118)(a|\\\\x61|\\\\97)(l|\\\\x6c|\\\\108)(\\(|\\\\x28|\\\\40)",
    dialect = Rust
);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(
    Native14,
    "(public|protected|private)\\((set)\\)",
    dialect = Pcre
);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(
    Rust14,
    "(public|protected|private)\\((set)\\)",
    dialect = Rust
);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(Native15, "(%2523|%23|#)type", dialect = Pcre);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Rust15, "(%2523|%23|#)type", dialect = Rust);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(Native16, "(iPhone|iPad|iPod); Opera", dialect = Pcre);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(Rust16, "(iPhone|iPad|iPod); Opera", dialect = Rust);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(Native17, "(%2523|%23|#)markup", dialect = Pcre);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(Rust17, "(%2523|%23|#)markup", dialect = Rust);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(
    Native18,
    "(1411|1421|1431|1451)[0-9A-F]{8}\\.dat",
    dialect = Pcre
);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(
    Rust18,
    "(1411|1421|1431|1451)[0-9A-F]{8}\\.dat",
    dialect = Rust
);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(Native19, "(image|audio|video|model)/", dialect = Pcre);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(Rust19, "(image|audio|video|model)/", dialect = Rust);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(
    Native20,
    "(ldap|rmi|ldaps|dns):\\/[\\/]?(127\\.0\\.0\\.1|192\\.168\\.|172\\.[1-3][0-9]\\.|10\\.)",
    dialect = Pcre
);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(
    Rust20,
    "(ldap|rmi|ldaps|dns):\\/[\\/]?(127\\.0\\.0\\.1|192\\.168\\.|172\\.[1-3][0-9]\\.|10\\.)",
    dialect = Rust
);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(Native21, "(app|config|db|lib|test)\\/", dialect = Pcre);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(Rust21, "(app|config|db|lib|test)\\/", dialect = Rust);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(
    Native22,
    "(IN|OUT|MAC|TTL|SRC|TOS|PREC|SPT)=",
    dialect = Pcre
);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(Rust22, "(IN|OUT|MAC|TTL|SRC|TOS|PREC|SPT)=", dialect = Rust);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(
    Native23,
    "(ldap|ldaps|rmi|dns|iiop|http|nis|nds|corba):\\/\\/[a-zA-Z0-9\\.]{7,80}:[0-9]{2,5}\\/(Basic\\/Command\\/Base64|Basic\\/ReverseShell|Basic\\/TomcatMemshell|Basic\\/JBossMemshell|Basic\\/WebsphereMemshell|Basic\\/SpringMemshell|Basic\\/Command|Deserialization\\/CommonsCollectionsK|Deserialization\\/CommonsBeanutils|Deserialization\\/Jre8u20\\/TomcatMemshell|Deserialization\\/CVE_2020_2555\\/WeblogicMemshell|TomcatBypass|GroovyBypass|WebsphereBypass)\\/",
    dialect = Pcre
);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(
    Rust23,
    "(ldap|ldaps|rmi|dns|iiop|http|nis|nds|corba):\\/\\/[a-zA-Z0-9\\.]{7,80}:[0-9]{2,5}\\/(Basic\\/Command\\/Base64|Basic\\/ReverseShell|Basic\\/TomcatMemshell|Basic\\/JBossMemshell|Basic\\/WebsphereMemshell|Basic\\/SpringMemshell|Basic\\/Command|Deserialization\\/CommonsCollectionsK|Deserialization\\/CommonsBeanutils|Deserialization\\/Jre8u20\\/TomcatMemshell|Deserialization\\/CVE_2020_2555\\/WeblogicMemshell|TomcatBypass|GroovyBypass|WebsphereBypass)\\/",
    dialect = Rust
);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(Native24, "[?&](?:t|start)=([0-9hms]+)", dialect = Pcre);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(Rust24, "[?&](?:t|start)=([0-9hms]+)", dialect = Rust);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(
    Native25,
    " (ATP[0-9]{4})(?: Build|\\) AppleWebKit)",
    dialect = Pcre
);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(
    Rust25,
    " (ATP[0-9]{4})(?: Build|\\) AppleWebKit)",
    dialect = Rust
);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(
    Native26,
    "; (OnePlus[ a-zA-z0-9]{0,50})((?: Build|\\) AppleWebKit))",
    dialect = Pcre
);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(
    Rust26,
    "; (OnePlus[ a-zA-z0-9]{0,50})((?: Build|\\) AppleWebKit))",
    dialect = Rust
);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(
    Native27,
    "; PHICOMM (i800)(?: Build|\\) AppleWebKit)",
    dialect = Pcre
);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(
    Rust27,
    "; PHICOMM (i800)(?: Build|\\) AppleWebKit)",
    dialect = Rust
);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(Native28, "(?i)\\[(debug|dbug|dbg|de|d)\\]", dialect = Pcre);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(Rust28, "(?i)\\[(debug|dbug|dbg|de|d)\\]", dialect = Rust);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(
    Native29,
    "(?i)\\[(information|info|inf|in|i)\\]",
    dialect = Pcre
);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(
    Rust29,
    "(?i)\\[(information|info|inf|in|i)\\]",
    dialect = Rust
);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(
    Native30,
    "GWTEST FORMS SSO: Parse=0; URLLEN=([2-9][0-9]{2}|[0-9]{4,20}); Event: start=0x",
    dialect = Pcre
);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(
    Rust30,
    "GWTEST FORMS SSO: Parse=0; URLLEN=([2-9][0-9]{2}|[0-9]{4,20}); Event: start=0x",
    dialect = Rust
);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(
    Native31,
    "%(2[1-9A-Fa-f]|[3-7][0-9A-Fa-f]|61|62|64|65|66|7[AB]|5F)",
    dialect = Pcre
);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(
    Rust31,
    "%(2[1-9A-Fa-f]|[3-7][0-9A-Fa-f]|61|62|64|65|66|7[AB]|5F)",
    dialect = Rust
);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 1328usize,
        id: "611071b0acc68a17",
        pattern: "(?<id>[0-9-]+|latest)/extended",
        engine: "PHP PCRE2",
        url: "https://github.com/getgrav/grav/blob/893845561609a74f92cc08a2dd6ed458bcf3734c/system/src/Grav/Common/Debugger.php",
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
        index: 3257usize,
        id: "80635be0ef8f0cde",
        pattern: "(|Trace|Debug|Info|Warn|Error|Fatal)(,(Trace|Debug|Info|Warn|Error|Fatal))*",
        engine: "W3C XML Schema regex",
        url: "https://github.com/ElevenPaths/FOCA/blob/754453ad7f9579a6021c484d5014a3cd12fd0e35/FOCA/NLog.xsd",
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
        index: 2234usize,
        id: "e9b46394d35e3cfd",
        pattern: "(WIN|WINDOWS)([0-9]+)",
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
        index: 3117usize,
        id: "8a8137f297d1e8a2",
        pattern: "(last|previous)([0-9]*)",
        engine: "PHP PCRE2",
        url: "https://github.com/matomo-org/matomo/blob/0dc026007b69a7da2294e3f8ae51270937ec9206/core/Period/Range.php",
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
        index: 517usize,
        id: "c8983cf58ec9bcb5",
        pattern: "(%23|#)(access(?:_|%5f)callback|pre(?:_|%5f)render|post(?:_|%5f)render|lazy(?:_|%5f)builder)",
        engine: "Suricata PCRE",
        url: "https://github.com/ptresearch/AttackDetection/blob/c97fab325bba4baaf7a80d1c2e398ffe7161a163/CVE-2018-7600/cve-2018-7600.rules",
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
        index: 2703usize,
        id: "f33452e43e3d0b5b",
        pattern: "(\\\\97|\\\\x61)(s|\\\\115|\\\\x73)(s|\\\\115|\\\\x73)(e|\\\\101|\\\\x65)(r|\\\\114|\\\\x72)(t|\\\\116|\\\\x74)(\\(|\\\\x28|\\\\40)",
        engine: "YARA regex",
        url: "https://github.com/Neo23x0/signature-base/blob/e737ebd96c27a52ee99485d4d3e02e9c256d1d3a/yara/gen_webshells.yar",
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
        index: 2706usize,
        id: "068f77334a29b850",
        pattern: "(\\\\x65|\\\\101)(v|\\\\x76|\\\\118)(a|\\\\x61|\\\\97)(l|\\\\x6c|\\\\108)(\\(|\\\\x28|\\\\40)",
        engine: "YARA regex",
        url: "https://github.com/Neo23x0/signature-base/blob/e737ebd96c27a52ee99485d4d3e02e9c256d1d3a/yara/gen_webshells.yar",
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
        index: 529usize,
        id: "7792246fef95b99d",
        pattern: "(&#|\\\\)[xX]([0-9a-fA-F]+);?",
        engine: "PHP PCRE2",
        url: "https://github.com/getgrav/grav/blob/893845561609a74f92cc08a2dd6ed458bcf3734c/system/src/Grav/Common/Security.php",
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
        index: 499usize,
        id: "e017f6eeb3175f8d",
        pattern: "(!|%21)(-|%2D|)+(>|%3E)",
        engine: "Suricata PCRE",
        url: "https://github.com/ptresearch/AttackDetection/blob/c97fab325bba4baaf7a80d1c2e398ffe7161a163/CVE-2019-0227/cve-2019-0227.rules",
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
        index: 3233usize,
        id: "1e8acaebca1c5d71",
        pattern: "(version|safari)\\/([0-9.]+)",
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
        index: 3043usize,
        id: "4905da29a2bb8522",
        pattern: "(en|de)crypt(ion|ed\\.)",
        engine: "YARA regex",
        url: "https://github.com/Yara-Rules/rules/blob/0f93570194a80d2f2032869055808b0ddcdfb360/malware/RANSOM_Petya_MS17_010.yar",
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
        index: 3154usize,
        id: "3e36bb1254191546",
        pattern: "(name|manifest) unknown",
        engine: "Ruby Onigmo",
        url: "https://github.com/Homebrew/brew/blob/129222b69eba9db6099742c4d1fd3ff49866b452/Library/Homebrew/github_packages.rb",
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
        index: 3009usize,
        id: "f3d675ea7395231d",
        pattern: "(a|\\\\97|\\\\x61)(\\\\115|\\\\x73)(s|\\\\115|\\\\x73)(e|\\\\101|\\\\x65)(r|\\\\114|\\\\x72)(t|\\\\116|\\\\x74)(\\(|\\\\x28|\\\\40)",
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
        index: 3050usize,
        id: "577aa7c7ac5cf085",
        pattern: "(e|\\\\x65|\\\\101)(\\\\x76|\\\\118)(a|\\\\x61|\\\\97)(l|\\\\x6c|\\\\108)(\\(|\\\\x28|\\\\40)",
        engine: "YARA regex",
        url: "https://github.com/Neo23x0/signature-base/blob/e737ebd96c27a52ee99485d4d3e02e9c256d1d3a/yara/gen_webshells.yar",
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
        index: 3173usize,
        id: "b357329674f83522",
        pattern: "(public|protected|private)\\((set)\\)",
        engine: "PHP PCRE2",
        url: "https://github.com/nikic/PHP-Parser/blob/1aa08bf07171e5237490f05e9db648f50abfce0a/lib/PhpParser/Lexer/TokenEmulator/AsymmetricVisibilityTokenEmulator.php",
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
        index: 519usize,
        id: "413c28682a3471e4",
        pattern: "(%2523|%23|#)type",
        engine: "Suricata PCRE",
        url: "https://github.com/ptresearch/AttackDetection/blob/c97fab325bba4baaf7a80d1c2e398ffe7161a163/CVE-2018-7602/cve-2018-7602.rules",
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
        index: 3087usize,
        id: "a4be9c150af92143",
        pattern: "(iPhone|iPad|iPod); Opera",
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
        index: 518usize,
        id: "fd1a434e4a705640",
        pattern: "(%2523|%23|#)markup",
        engine: "Suricata PCRE",
        url: "https://github.com/ptresearch/AttackDetection/blob/c97fab325bba4baaf7a80d1c2e398ffe7161a163/CVE-2018-7602/cve-2018-7602.rules",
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
        index: 752usize,
        id: "f0f839595b36e414",
        pattern: "(1411|1421|1431|1451)[0-9A-F]{8}\\.dat",
        engine: "YARA regex",
        url: "https://github.com/Yara-Rules/rules/blob/0f93570194a80d2f2032869055808b0ddcdfb360/malware/TOOLKIT_FinFisher_.yar",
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
        index: 3108usize,
        id: "f7be2d0a88d2ac70",
        pattern: "(image|audio|video|model)/",
        engine: "PHP PCRE2",
        url: "https://github.com/WordPress/wordpress-develop/blob/3f5fdc537810c3b11f8084f3d35398edad5f8f35/src/wp-includes/comment.php",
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
        index: 3119usize,
        id: "be7586c7392e111c",
        pattern: "(ldap|rmi|ldaps|dns):\\/[\\/]?(127\\.0\\.0\\.1|192\\.168\\.|172\\.[1-3][0-9]\\.|10\\.)",
        engine: "YARA regex",
        url: "https://github.com/Neo23x0/signature-base/blob/e737ebd96c27a52ee99485d4d3e02e9c256d1d3a/yara/expl_log4j_cve_2021_44228.yar",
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
        index: 3000usize,
        id: "bd88335ebb143f33",
        pattern: "(app|config|db|lib|test)\\/",
        engine: "Ruby Onigmo",
        url: "https://github.com/rails/rails/blob/e1f496d774049d0125b6128525d1bd3bff10e8f8/guides/rails_guides/markdown/renderer.rb",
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
        index: 1986usize,
        id: "2c4d98ea0186e19c",
        pattern: "(IN|OUT|MAC|TTL|SRC|TOS|PREC|SPT)=",
        engine: "PCRE",
        url: "https://github.com/cornet/ccze/blob/da40b194db910de610faccbabe559ed79c0b4411/src/mod_ulogd.c",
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
        index: 3118usize,
        id: "e824bcfde6d7f4f5",
        pattern: "(ldap|ldaps|rmi|dns|iiop|http|nis|nds|corba):\\/\\/[a-zA-Z0-9\\.]{7,80}:[0-9]{2,5}\\/(Basic\\/Command\\/Base64|Basic\\/ReverseShell|Basic\\/TomcatMemshell|Basic\\/JBossMemshell|Basic\\/WebsphereMemshell|Basic\\/SpringMemshell|Basic\\/Command|Deserialization\\/CommonsCollectionsK|Deserialization\\/CommonsBeanutils|Deserialization\\/Jre8u20\\/TomcatMemshell|Deserialization\\/CVE_2020_2555\\/WeblogicMemshell|TomcatBypass|GroovyBypass|WebsphereBypass)\\/",
        engine: "YARA regex",
        url: "https://github.com/Neo23x0/signature-base/blob/e737ebd96c27a52ee99485d4d3e02e9c256d1d3a/yara/expl_log4j_cve_2021_44228.yar",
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
        index: 5553usize,
        id: "80f67a1f9ebe26ab",
        pattern: "[?&](?:t|start)=([0-9hms]+)",
        engine: "Ruby Onigmo",
        url: "https://github.com/forem/forem/blob/e42bbe20603b18de948f38532650e7a11694af92/app/liquid_tags/youtube_tag.rb",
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
        index: 111usize,
        id: "951390026455de1e",
        pattern: " (ATP[0-9]{4})(?: Build|\\) AppleWebKit)",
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
        index: 3745usize,
        id: "af91240e89c9404e",
        pattern: "; (OnePlus[ a-zA-z0-9]{0,50})((?: Build|\\) AppleWebKit))",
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
        index: 3772usize,
        id: "80acf5b0ea5d876c",
        pattern: "; PHICOMM (i800)(?: Build|\\) AppleWebKit)",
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
        index: 1489usize,
        id: "751f6b3dd86e9f50",
        pattern: "(?i)\\[(debug|dbug|dbg|de|d)\\]",
        engine: "Oniguruma (TextMate grammar)",
        url: "https://github.com/TerosTechnology/vscode-terosHDL/blob/504877a59819644f9c7ae204fbe88cc5854951e5/syntaxes/log.tmLanguage.json",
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
        index: 1490usize,
        id: "1f26eb89bfac5cc8",
        pattern: "(?i)\\[(information|info|inf|in|i)\\]",
        engine: "Oniguruma (TextMate grammar)",
        url: "https://github.com/TerosTechnology/vscode-terosHDL/blob/504877a59819644f9c7ae204fbe88cc5854951e5/syntaxes/log.tmLanguage.json",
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
        index: 4860usize,
        id: "82b8ddfe853fc820",
        pattern: "GWTEST FORMS SSO: Parse=0; URLLEN=([2-9][0-9]{2}|[0-9]{4,20}); Event: start=0x",
        engine: "YARA regex",
        url: "https://github.com/Neo23x0/signature-base/blob/e737ebd96c27a52ee99485d4d3e02e9c256d1d3a/yara/expl_citrix_netscaler_adc_exploitation_cve_2023_3519.yar",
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
        index: 349usize,
        id: "72c3e42a3485d6f4",
        pattern: "%(2[1-9A-Fa-f]|[3-7][0-9A-Fa-f]|61|62|64|65|66|7[AB]|5F)",
        engine: "PHP PCRE2",
        url: "https://github.com/symfony/symfony/blob/93fcc92c8bf9b9e444da19e2e24d801d39634bde/src/Symfony/Component/HtmlSanitizer/TextSanitizer/UrlSanitizer.php",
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
    fn setup_rust_611071b0acc68a17(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_611071B0ACC68A17,
        GROUP_NAME,
        "count_rust_id_0_9_latest_611071b0acc68a17"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_611071b0acc68a17)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_611071b0acc68a17)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_611071b0acc68a17)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_611071b0acc68a17)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_611071b0acc68a17)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_611071b0acc68a17)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_611071b0acc68a17)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_611071b0acc68a17)]
    #[bench::space_run(args = (8usize), setup = setup_rust_611071b0acc68a17)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_611071b0acc68a17)]
    #[bench::alternating(args = (10usize), setup = setup_rust_611071b0acc68a17)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_611071b0acc68a17)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_611071b0acc68a17)]
    fn rust_611071b0acc68a17(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_611071b0acc68a17"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_611071b0acc68a17(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_611071B0ACC68A17,
        GROUP_NAME,
        "count_rust_id_0_9_latest_611071b0acc68a17"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_611071b0acc68a17)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_611071b0acc68a17)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_611071b0acc68a17)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_611071b0acc68a17)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_611071b0acc68a17)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_611071b0acc68a17)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_611071b0acc68a17)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_611071b0acc68a17)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_611071b0acc68a17)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_611071b0acc68a17)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_611071b0acc68a17)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_611071b0acc68a17)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_611071b0acc68a17)]
    fn reference_611071b0acc68a17(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_611071b0acc68a17"
        );
        std::hint::black_box(result)
    }
    fn setup_native_80635be0ef8f0cde(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_80635BE0EF8F0CDE,
        GROUP_NAME,
        "count_pcre_trace_debug_info_warn_80635be0ef8f0cde"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_80635be0ef8f0cde)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_80635be0ef8f0cde)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_80635be0ef8f0cde)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_80635be0ef8f0cde)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_80635be0ef8f0cde)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_80635be0ef8f0cde)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_80635be0ef8f0cde)]
    #[bench::zero_run(args = (7usize), setup = setup_native_80635be0ef8f0cde)]
    #[bench::space_run(args = (8usize), setup = setup_native_80635be0ef8f0cde)]
    #[bench::newline_run(args = (9usize), setup = setup_native_80635be0ef8f0cde)]
    #[bench::alternating(args = (10usize), setup = setup_native_80635be0ef8f0cde)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_80635be0ef8f0cde)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_80635be0ef8f0cde)]
    fn native_80635be0ef8f0cde(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_80635be0ef8f0cde"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_80635be0ef8f0cde(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_80635BE0EF8F0CDE,
        GROUP_NAME,
        "count_rust_trace_debug_info_warn_80635be0ef8f0cde"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_80635be0ef8f0cde)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_80635be0ef8f0cde)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_80635be0ef8f0cde)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_80635be0ef8f0cde)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_80635be0ef8f0cde)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_80635be0ef8f0cde)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_80635be0ef8f0cde)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_80635be0ef8f0cde)]
    #[bench::space_run(args = (8usize), setup = setup_rust_80635be0ef8f0cde)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_80635be0ef8f0cde)]
    #[bench::alternating(args = (10usize), setup = setup_rust_80635be0ef8f0cde)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_80635be0ef8f0cde)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_80635be0ef8f0cde)]
    fn rust_80635be0ef8f0cde(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_80635be0ef8f0cde"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_80635be0ef8f0cde(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_80635BE0EF8F0CDE,
        GROUP_NAME,
        "count_rust_trace_debug_info_warn_80635be0ef8f0cde"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_80635be0ef8f0cde)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_80635be0ef8f0cde)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_80635be0ef8f0cde)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_80635be0ef8f0cde)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_80635be0ef8f0cde)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_80635be0ef8f0cde)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_80635be0ef8f0cde)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_80635be0ef8f0cde)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_80635be0ef8f0cde)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_80635be0ef8f0cde)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_80635be0ef8f0cde)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_80635be0ef8f0cde)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_80635be0ef8f0cde)]
    fn reference_80635be0ef8f0cde(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_80635be0ef8f0cde"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e9b46394d35e3cfd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E9B46394D35E3CFD,
        GROUP_NAME,
        "count_rust_win_windows_0_9_e9b46394d35e3cfd"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e9b46394d35e3cfd)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e9b46394d35e3cfd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e9b46394d35e3cfd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e9b46394d35e3cfd)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e9b46394d35e3cfd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e9b46394d35e3cfd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e9b46394d35e3cfd)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e9b46394d35e3cfd)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e9b46394d35e3cfd)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e9b46394d35e3cfd)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e9b46394d35e3cfd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e9b46394d35e3cfd)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e9b46394d35e3cfd)]
    fn rust_e9b46394d35e3cfd(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e9b46394d35e3cfd"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e9b46394d35e3cfd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E9B46394D35E3CFD,
        GROUP_NAME,
        "count_rust_win_windows_0_9_e9b46394d35e3cfd"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e9b46394d35e3cfd)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e9b46394d35e3cfd)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e9b46394d35e3cfd)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e9b46394d35e3cfd)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e9b46394d35e3cfd)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e9b46394d35e3cfd)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e9b46394d35e3cfd)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e9b46394d35e3cfd)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e9b46394d35e3cfd)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e9b46394d35e3cfd)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e9b46394d35e3cfd)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e9b46394d35e3cfd)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e9b46394d35e3cfd)]
    fn reference_e9b46394d35e3cfd(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e9b46394d35e3cfd"
        );
        std::hint::black_box(result)
    }
    fn setup_native_8a8137f297d1e8a2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_8A8137F297D1E8A2,
        GROUP_NAME,
        "count_pcre_last_previous_0_9_8a8137f297d1e8a2"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_8a8137f297d1e8a2)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_8a8137f297d1e8a2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_8a8137f297d1e8a2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_8a8137f297d1e8a2)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_8a8137f297d1e8a2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_8a8137f297d1e8a2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_8a8137f297d1e8a2)]
    #[bench::zero_run(args = (7usize), setup = setup_native_8a8137f297d1e8a2)]
    #[bench::space_run(args = (8usize), setup = setup_native_8a8137f297d1e8a2)]
    #[bench::newline_run(args = (9usize), setup = setup_native_8a8137f297d1e8a2)]
    #[bench::alternating(args = (10usize), setup = setup_native_8a8137f297d1e8a2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_8a8137f297d1e8a2)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_8a8137f297d1e8a2)]
    fn native_8a8137f297d1e8a2(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_8a8137f297d1e8a2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8a8137f297d1e8a2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8A8137F297D1E8A2,
        GROUP_NAME,
        "count_rust_last_previous_0_9_8a8137f297d1e8a2"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8a8137f297d1e8a2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8a8137f297d1e8a2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8a8137f297d1e8a2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8a8137f297d1e8a2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8a8137f297d1e8a2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8a8137f297d1e8a2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8a8137f297d1e8a2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8a8137f297d1e8a2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8a8137f297d1e8a2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8a8137f297d1e8a2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8a8137f297d1e8a2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8a8137f297d1e8a2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8a8137f297d1e8a2)]
    fn rust_8a8137f297d1e8a2(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8a8137f297d1e8a2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8a8137f297d1e8a2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8A8137F297D1E8A2,
        GROUP_NAME,
        "count_rust_last_previous_0_9_8a8137f297d1e8a2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8a8137f297d1e8a2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8a8137f297d1e8a2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8a8137f297d1e8a2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8a8137f297d1e8a2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8a8137f297d1e8a2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8a8137f297d1e8a2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8a8137f297d1e8a2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8a8137f297d1e8a2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8a8137f297d1e8a2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8a8137f297d1e8a2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8a8137f297d1e8a2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8a8137f297d1e8a2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8a8137f297d1e8a2)]
    fn reference_8a8137f297d1e8a2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8a8137f297d1e8a2"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c8983cf58ec9bcb5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_C8983CF58EC9BCB5,
        GROUP_NAME,
        "count_pcre_23_access_5f_callback_c8983cf58ec9bcb5"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_c8983cf58ec9bcb5)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c8983cf58ec9bcb5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c8983cf58ec9bcb5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c8983cf58ec9bcb5)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c8983cf58ec9bcb5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c8983cf58ec9bcb5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c8983cf58ec9bcb5)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c8983cf58ec9bcb5)]
    #[bench::space_run(args = (8usize), setup = setup_native_c8983cf58ec9bcb5)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c8983cf58ec9bcb5)]
    #[bench::alternating(args = (10usize), setup = setup_native_c8983cf58ec9bcb5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c8983cf58ec9bcb5)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c8983cf58ec9bcb5)]
    fn native_c8983cf58ec9bcb5(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c8983cf58ec9bcb5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c8983cf58ec9bcb5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C8983CF58EC9BCB5,
        GROUP_NAME,
        "count_rust_23_access_5f_callback_c8983cf58ec9bcb5"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c8983cf58ec9bcb5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c8983cf58ec9bcb5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c8983cf58ec9bcb5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c8983cf58ec9bcb5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c8983cf58ec9bcb5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c8983cf58ec9bcb5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c8983cf58ec9bcb5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c8983cf58ec9bcb5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c8983cf58ec9bcb5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c8983cf58ec9bcb5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c8983cf58ec9bcb5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c8983cf58ec9bcb5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c8983cf58ec9bcb5)]
    fn rust_c8983cf58ec9bcb5(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c8983cf58ec9bcb5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c8983cf58ec9bcb5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C8983CF58EC9BCB5,
        GROUP_NAME,
        "count_rust_23_access_5f_callback_c8983cf58ec9bcb5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c8983cf58ec9bcb5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c8983cf58ec9bcb5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c8983cf58ec9bcb5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c8983cf58ec9bcb5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c8983cf58ec9bcb5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c8983cf58ec9bcb5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c8983cf58ec9bcb5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c8983cf58ec9bcb5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c8983cf58ec9bcb5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c8983cf58ec9bcb5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c8983cf58ec9bcb5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c8983cf58ec9bcb5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c8983cf58ec9bcb5)]
    fn reference_c8983cf58ec9bcb5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c8983cf58ec9bcb5"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f33452e43e3d0b5b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F33452E43E3D0B5B,
        GROUP_NAME,
        "count_pcre_97_x61_s_115_f33452e43e3d0b5b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f33452e43e3d0b5b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f33452e43e3d0b5b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f33452e43e3d0b5b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f33452e43e3d0b5b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f33452e43e3d0b5b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f33452e43e3d0b5b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f33452e43e3d0b5b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f33452e43e3d0b5b)]
    #[bench::space_run(args = (8usize), setup = setup_native_f33452e43e3d0b5b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f33452e43e3d0b5b)]
    #[bench::alternating(args = (10usize), setup = setup_native_f33452e43e3d0b5b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f33452e43e3d0b5b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f33452e43e3d0b5b)]
    fn native_f33452e43e3d0b5b(input: support::Input) -> usize {
        let result = native_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f33452e43e3d0b5b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f33452e43e3d0b5b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F33452E43E3D0B5B,
        GROUP_NAME,
        "count_rust_97_x61_s_115_f33452e43e3d0b5b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f33452e43e3d0b5b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f33452e43e3d0b5b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f33452e43e3d0b5b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f33452e43e3d0b5b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f33452e43e3d0b5b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f33452e43e3d0b5b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f33452e43e3d0b5b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f33452e43e3d0b5b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f33452e43e3d0b5b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f33452e43e3d0b5b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f33452e43e3d0b5b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f33452e43e3d0b5b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f33452e43e3d0b5b)]
    fn rust_f33452e43e3d0b5b(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f33452e43e3d0b5b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f33452e43e3d0b5b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F33452E43E3D0B5B,
        GROUP_NAME,
        "count_rust_97_x61_s_115_f33452e43e3d0b5b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f33452e43e3d0b5b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f33452e43e3d0b5b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f33452e43e3d0b5b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f33452e43e3d0b5b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f33452e43e3d0b5b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f33452e43e3d0b5b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f33452e43e3d0b5b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f33452e43e3d0b5b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f33452e43e3d0b5b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f33452e43e3d0b5b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f33452e43e3d0b5b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f33452e43e3d0b5b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f33452e43e3d0b5b)]
    fn reference_f33452e43e3d0b5b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f33452e43e3d0b5b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_068f77334a29b850(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_068F77334A29B850,
        GROUP_NAME,
        "count_pcre_x65_101_v_x76_068f77334a29b850"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_068f77334a29b850)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_068f77334a29b850)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_068f77334a29b850)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_068f77334a29b850)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_068f77334a29b850)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_068f77334a29b850)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_068f77334a29b850)]
    #[bench::zero_run(args = (7usize), setup = setup_native_068f77334a29b850)]
    #[bench::space_run(args = (8usize), setup = setup_native_068f77334a29b850)]
    #[bench::newline_run(args = (9usize), setup = setup_native_068f77334a29b850)]
    #[bench::alternating(args = (10usize), setup = setup_native_068f77334a29b850)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_068f77334a29b850)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_068f77334a29b850)]
    fn native_068f77334a29b850(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_068f77334a29b850"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_068f77334a29b850(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_068F77334A29B850,
        GROUP_NAME,
        "count_rust_x65_101_v_x76_068f77334a29b850"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_068f77334a29b850)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_068f77334a29b850)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_068f77334a29b850)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_068f77334a29b850)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_068f77334a29b850)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_068f77334a29b850)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_068f77334a29b850)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_068f77334a29b850)]
    #[bench::space_run(args = (8usize), setup = setup_rust_068f77334a29b850)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_068f77334a29b850)]
    #[bench::alternating(args = (10usize), setup = setup_rust_068f77334a29b850)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_068f77334a29b850)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_068f77334a29b850)]
    fn rust_068f77334a29b850(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_068f77334a29b850"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_068f77334a29b850(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_068F77334A29B850,
        GROUP_NAME,
        "count_rust_x65_101_v_x76_068f77334a29b850"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_068f77334a29b850)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_068f77334a29b850)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_068f77334a29b850)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_068f77334a29b850)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_068f77334a29b850)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_068f77334a29b850)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_068f77334a29b850)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_068f77334a29b850)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_068f77334a29b850)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_068f77334a29b850)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_068f77334a29b850)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_068f77334a29b850)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_068f77334a29b850)]
    fn reference_068f77334a29b850(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_068f77334a29b850"
        );
        std::hint::black_box(result)
    }
    fn setup_native_7792246fef95b99d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_7792246FEF95B99D,
        GROUP_NAME,
        "count_pcre_xx_0_9a_fa_7792246fef95b99d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_7792246fef95b99d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_7792246fef95b99d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_7792246fef95b99d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_7792246fef95b99d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_7792246fef95b99d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_7792246fef95b99d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_7792246fef95b99d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_7792246fef95b99d)]
    #[bench::space_run(args = (8usize), setup = setup_native_7792246fef95b99d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_7792246fef95b99d)]
    #[bench::alternating(args = (10usize), setup = setup_native_7792246fef95b99d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_7792246fef95b99d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_7792246fef95b99d)]
    fn native_7792246fef95b99d(input: support::Input) -> usize {
        let result = native_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_7792246fef95b99d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7792246fef95b99d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7792246FEF95B99D,
        GROUP_NAME,
        "count_rust_xx_0_9a_fa_7792246fef95b99d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7792246fef95b99d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7792246fef95b99d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7792246fef95b99d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7792246fef95b99d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7792246fef95b99d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7792246fef95b99d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7792246fef95b99d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7792246fef95b99d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7792246fef95b99d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7792246fef95b99d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7792246fef95b99d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7792246fef95b99d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7792246fef95b99d)]
    fn rust_7792246fef95b99d(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7792246fef95b99d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7792246fef95b99d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7792246FEF95B99D,
        GROUP_NAME,
        "count_rust_xx_0_9a_fa_7792246fef95b99d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7792246fef95b99d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7792246fef95b99d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7792246fef95b99d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7792246fef95b99d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7792246fef95b99d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7792246fef95b99d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7792246fef95b99d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7792246fef95b99d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7792246fef95b99d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7792246fef95b99d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7792246fef95b99d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7792246fef95b99d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7792246fef95b99d)]
    fn reference_7792246fef95b99d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7792246fef95b99d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e017f6eeb3175f8d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E017F6EEB3175F8D,
        GROUP_NAME,
        "count_pcre_21_2d_3e_e017f6eeb3175f8d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e017f6eeb3175f8d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e017f6eeb3175f8d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e017f6eeb3175f8d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e017f6eeb3175f8d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e017f6eeb3175f8d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e017f6eeb3175f8d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e017f6eeb3175f8d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e017f6eeb3175f8d)]
    #[bench::space_run(args = (8usize), setup = setup_native_e017f6eeb3175f8d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e017f6eeb3175f8d)]
    #[bench::alternating(args = (10usize), setup = setup_native_e017f6eeb3175f8d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e017f6eeb3175f8d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e017f6eeb3175f8d)]
    fn native_e017f6eeb3175f8d(input: support::Input) -> usize {
        let result = native_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e017f6eeb3175f8d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e017f6eeb3175f8d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E017F6EEB3175F8D,
        GROUP_NAME,
        "count_rust_21_2d_3e_e017f6eeb3175f8d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e017f6eeb3175f8d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e017f6eeb3175f8d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e017f6eeb3175f8d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e017f6eeb3175f8d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e017f6eeb3175f8d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e017f6eeb3175f8d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e017f6eeb3175f8d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e017f6eeb3175f8d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e017f6eeb3175f8d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e017f6eeb3175f8d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e017f6eeb3175f8d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e017f6eeb3175f8d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e017f6eeb3175f8d)]
    fn rust_e017f6eeb3175f8d(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e017f6eeb3175f8d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e017f6eeb3175f8d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E017F6EEB3175F8D,
        GROUP_NAME,
        "count_rust_21_2d_3e_e017f6eeb3175f8d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e017f6eeb3175f8d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e017f6eeb3175f8d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e017f6eeb3175f8d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e017f6eeb3175f8d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e017f6eeb3175f8d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e017f6eeb3175f8d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e017f6eeb3175f8d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e017f6eeb3175f8d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e017f6eeb3175f8d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e017f6eeb3175f8d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e017f6eeb3175f8d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e017f6eeb3175f8d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e017f6eeb3175f8d)]
    fn reference_e017f6eeb3175f8d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e017f6eeb3175f8d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_1e8acaebca1c5d71(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_1E8ACAEBCA1C5D71,
        GROUP_NAME,
        "count_pcre_version_safari_0_9_1e8acaebca1c5d71"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_1e8acaebca1c5d71)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_1e8acaebca1c5d71)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_1e8acaebca1c5d71)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_1e8acaebca1c5d71)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_1e8acaebca1c5d71)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_1e8acaebca1c5d71)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_1e8acaebca1c5d71)]
    #[bench::zero_run(args = (7usize), setup = setup_native_1e8acaebca1c5d71)]
    #[bench::space_run(args = (8usize), setup = setup_native_1e8acaebca1c5d71)]
    #[bench::newline_run(args = (9usize), setup = setup_native_1e8acaebca1c5d71)]
    #[bench::alternating(args = (10usize), setup = setup_native_1e8acaebca1c5d71)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_1e8acaebca1c5d71)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_1e8acaebca1c5d71)]
    fn native_1e8acaebca1c5d71(input: support::Input) -> usize {
        let result = native_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_1e8acaebca1c5d71"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1e8acaebca1c5d71(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1E8ACAEBCA1C5D71,
        GROUP_NAME,
        "count_rust_version_safari_0_9_1e8acaebca1c5d71"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1e8acaebca1c5d71)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1e8acaebca1c5d71)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1e8acaebca1c5d71)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1e8acaebca1c5d71)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1e8acaebca1c5d71)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1e8acaebca1c5d71)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1e8acaebca1c5d71)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1e8acaebca1c5d71)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1e8acaebca1c5d71)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1e8acaebca1c5d71)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1e8acaebca1c5d71)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1e8acaebca1c5d71)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1e8acaebca1c5d71)]
    fn rust_1e8acaebca1c5d71(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1e8acaebca1c5d71"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1e8acaebca1c5d71(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1E8ACAEBCA1C5D71,
        GROUP_NAME,
        "count_rust_version_safari_0_9_1e8acaebca1c5d71"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1e8acaebca1c5d71)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1e8acaebca1c5d71)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1e8acaebca1c5d71)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1e8acaebca1c5d71)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1e8acaebca1c5d71)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1e8acaebca1c5d71)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1e8acaebca1c5d71)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1e8acaebca1c5d71)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1e8acaebca1c5d71)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1e8acaebca1c5d71)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1e8acaebca1c5d71)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1e8acaebca1c5d71)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1e8acaebca1c5d71)]
    fn reference_1e8acaebca1c5d71(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1e8acaebca1c5d71"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4905da29a2bb8522(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4905DA29A2BB8522,
        GROUP_NAME,
        "count_rust_en_de_crypt_ion_4905da29a2bb8522"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4905da29a2bb8522)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4905da29a2bb8522)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4905da29a2bb8522)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4905da29a2bb8522)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4905da29a2bb8522)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4905da29a2bb8522)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4905da29a2bb8522)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4905da29a2bb8522)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4905da29a2bb8522)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4905da29a2bb8522)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4905da29a2bb8522)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4905da29a2bb8522)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4905da29a2bb8522)]
    fn rust_4905da29a2bb8522(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4905da29a2bb8522"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4905da29a2bb8522(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4905DA29A2BB8522,
        GROUP_NAME,
        "count_rust_en_de_crypt_ion_4905da29a2bb8522"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4905da29a2bb8522)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4905da29a2bb8522)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4905da29a2bb8522)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4905da29a2bb8522)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4905da29a2bb8522)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4905da29a2bb8522)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4905da29a2bb8522)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4905da29a2bb8522)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4905da29a2bb8522)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4905da29a2bb8522)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4905da29a2bb8522)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4905da29a2bb8522)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4905da29a2bb8522)]
    fn reference_4905da29a2bb8522(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4905da29a2bb8522"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3e36bb1254191546(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3E36BB1254191546,
        GROUP_NAME,
        "count_rust_name_manifest_unknown_3e36bb1254191546"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3e36bb1254191546)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3e36bb1254191546)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3e36bb1254191546)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3e36bb1254191546)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3e36bb1254191546)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3e36bb1254191546)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3e36bb1254191546)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3e36bb1254191546)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3e36bb1254191546)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3e36bb1254191546)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3e36bb1254191546)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3e36bb1254191546)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3e36bb1254191546)]
    fn rust_3e36bb1254191546(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3e36bb1254191546"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3e36bb1254191546(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3E36BB1254191546,
        GROUP_NAME,
        "count_rust_name_manifest_unknown_3e36bb1254191546"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3e36bb1254191546)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3e36bb1254191546)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3e36bb1254191546)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3e36bb1254191546)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3e36bb1254191546)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3e36bb1254191546)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3e36bb1254191546)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3e36bb1254191546)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3e36bb1254191546)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3e36bb1254191546)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3e36bb1254191546)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3e36bb1254191546)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3e36bb1254191546)]
    fn reference_3e36bb1254191546(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3e36bb1254191546"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f3d675ea7395231d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F3D675EA7395231D,
        GROUP_NAME,
        "count_pcre_a_97_x61_115_f3d675ea7395231d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f3d675ea7395231d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f3d675ea7395231d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f3d675ea7395231d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f3d675ea7395231d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f3d675ea7395231d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f3d675ea7395231d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f3d675ea7395231d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f3d675ea7395231d)]
    #[bench::space_run(args = (8usize), setup = setup_native_f3d675ea7395231d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f3d675ea7395231d)]
    #[bench::alternating(args = (10usize), setup = setup_native_f3d675ea7395231d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f3d675ea7395231d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f3d675ea7395231d)]
    fn native_f3d675ea7395231d(input: support::Input) -> usize {
        let result = native_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f3d675ea7395231d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f3d675ea7395231d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F3D675EA7395231D,
        GROUP_NAME,
        "count_rust_a_97_x61_115_f3d675ea7395231d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f3d675ea7395231d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f3d675ea7395231d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f3d675ea7395231d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f3d675ea7395231d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f3d675ea7395231d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f3d675ea7395231d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f3d675ea7395231d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f3d675ea7395231d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f3d675ea7395231d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f3d675ea7395231d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f3d675ea7395231d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f3d675ea7395231d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f3d675ea7395231d)]
    fn rust_f3d675ea7395231d(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f3d675ea7395231d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f3d675ea7395231d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F3D675EA7395231D,
        GROUP_NAME,
        "count_rust_a_97_x61_115_f3d675ea7395231d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f3d675ea7395231d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f3d675ea7395231d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f3d675ea7395231d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f3d675ea7395231d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f3d675ea7395231d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f3d675ea7395231d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f3d675ea7395231d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f3d675ea7395231d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f3d675ea7395231d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f3d675ea7395231d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f3d675ea7395231d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f3d675ea7395231d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f3d675ea7395231d)]
    fn reference_f3d675ea7395231d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f3d675ea7395231d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_577aa7c7ac5cf085(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_577AA7C7AC5CF085,
        GROUP_NAME,
        "count_pcre_e_x65_101_x76_577aa7c7ac5cf085"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_577aa7c7ac5cf085)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_577aa7c7ac5cf085)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_577aa7c7ac5cf085)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_577aa7c7ac5cf085)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_577aa7c7ac5cf085)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_577aa7c7ac5cf085)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_577aa7c7ac5cf085)]
    #[bench::zero_run(args = (7usize), setup = setup_native_577aa7c7ac5cf085)]
    #[bench::space_run(args = (8usize), setup = setup_native_577aa7c7ac5cf085)]
    #[bench::newline_run(args = (9usize), setup = setup_native_577aa7c7ac5cf085)]
    #[bench::alternating(args = (10usize), setup = setup_native_577aa7c7ac5cf085)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_577aa7c7ac5cf085)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_577aa7c7ac5cf085)]
    fn native_577aa7c7ac5cf085(input: support::Input) -> usize {
        let result = native_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_577aa7c7ac5cf085"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_577aa7c7ac5cf085(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_577AA7C7AC5CF085,
        GROUP_NAME,
        "count_rust_e_x65_101_x76_577aa7c7ac5cf085"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_577aa7c7ac5cf085)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_577aa7c7ac5cf085)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_577aa7c7ac5cf085)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_577aa7c7ac5cf085)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_577aa7c7ac5cf085)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_577aa7c7ac5cf085)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_577aa7c7ac5cf085)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_577aa7c7ac5cf085)]
    #[bench::space_run(args = (8usize), setup = setup_rust_577aa7c7ac5cf085)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_577aa7c7ac5cf085)]
    #[bench::alternating(args = (10usize), setup = setup_rust_577aa7c7ac5cf085)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_577aa7c7ac5cf085)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_577aa7c7ac5cf085)]
    fn rust_577aa7c7ac5cf085(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_577aa7c7ac5cf085"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_577aa7c7ac5cf085(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_577AA7C7AC5CF085,
        GROUP_NAME,
        "count_rust_e_x65_101_x76_577aa7c7ac5cf085"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_577aa7c7ac5cf085)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_577aa7c7ac5cf085)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_577aa7c7ac5cf085)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_577aa7c7ac5cf085)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_577aa7c7ac5cf085)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_577aa7c7ac5cf085)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_577aa7c7ac5cf085)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_577aa7c7ac5cf085)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_577aa7c7ac5cf085)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_577aa7c7ac5cf085)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_577aa7c7ac5cf085)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_577aa7c7ac5cf085)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_577aa7c7ac5cf085)]
    fn reference_577aa7c7ac5cf085(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_577aa7c7ac5cf085"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b357329674f83522(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B357329674F83522,
        GROUP_NAME,
        "count_pcre_public_protected_private_set_b357329674f83522"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b357329674f83522)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b357329674f83522)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b357329674f83522)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b357329674f83522)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b357329674f83522)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b357329674f83522)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b357329674f83522)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b357329674f83522)]
    #[bench::space_run(args = (8usize), setup = setup_native_b357329674f83522)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b357329674f83522)]
    #[bench::alternating(args = (10usize), setup = setup_native_b357329674f83522)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b357329674f83522)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b357329674f83522)]
    fn native_b357329674f83522(input: support::Input) -> usize {
        let result = native_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b357329674f83522"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b357329674f83522(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B357329674F83522,
        GROUP_NAME,
        "count_rust_public_protected_private_set_b357329674f83522"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b357329674f83522)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b357329674f83522)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b357329674f83522)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b357329674f83522)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b357329674f83522)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b357329674f83522)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b357329674f83522)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b357329674f83522)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b357329674f83522)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b357329674f83522)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b357329674f83522)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b357329674f83522)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b357329674f83522)]
    fn rust_b357329674f83522(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b357329674f83522"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b357329674f83522(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B357329674F83522,
        GROUP_NAME,
        "count_rust_public_protected_private_set_b357329674f83522"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b357329674f83522)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b357329674f83522)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b357329674f83522)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b357329674f83522)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b357329674f83522)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b357329674f83522)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b357329674f83522)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b357329674f83522)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b357329674f83522)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b357329674f83522)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b357329674f83522)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b357329674f83522)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b357329674f83522)]
    fn reference_b357329674f83522(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b357329674f83522"
        );
        std::hint::black_box(result)
    }
    fn setup_native_413c28682a3471e4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_413C28682A3471E4,
        GROUP_NAME,
        "count_pcre_2523_23_type_413c28682a3471e4"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_413c28682a3471e4)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_413c28682a3471e4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_413c28682a3471e4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_413c28682a3471e4)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_413c28682a3471e4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_413c28682a3471e4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_413c28682a3471e4)]
    #[bench::zero_run(args = (7usize), setup = setup_native_413c28682a3471e4)]
    #[bench::space_run(args = (8usize), setup = setup_native_413c28682a3471e4)]
    #[bench::newline_run(args = (9usize), setup = setup_native_413c28682a3471e4)]
    #[bench::alternating(args = (10usize), setup = setup_native_413c28682a3471e4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_413c28682a3471e4)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_413c28682a3471e4)]
    fn native_413c28682a3471e4(input: support::Input) -> usize {
        let result = native_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_413c28682a3471e4"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_413c28682a3471e4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_413C28682A3471E4,
        GROUP_NAME,
        "count_rust_2523_23_type_413c28682a3471e4"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_413c28682a3471e4)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_413c28682a3471e4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_413c28682a3471e4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_413c28682a3471e4)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_413c28682a3471e4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_413c28682a3471e4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_413c28682a3471e4)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_413c28682a3471e4)]
    #[bench::space_run(args = (8usize), setup = setup_rust_413c28682a3471e4)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_413c28682a3471e4)]
    #[bench::alternating(args = (10usize), setup = setup_rust_413c28682a3471e4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_413c28682a3471e4)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_413c28682a3471e4)]
    fn rust_413c28682a3471e4(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_413c28682a3471e4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_413c28682a3471e4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_413C28682A3471E4,
        GROUP_NAME,
        "count_rust_2523_23_type_413c28682a3471e4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_413c28682a3471e4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_413c28682a3471e4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_413c28682a3471e4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_413c28682a3471e4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_413c28682a3471e4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_413c28682a3471e4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_413c28682a3471e4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_413c28682a3471e4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_413c28682a3471e4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_413c28682a3471e4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_413c28682a3471e4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_413c28682a3471e4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_413c28682a3471e4)]
    fn reference_413c28682a3471e4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_413c28682a3471e4"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a4be9c150af92143(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A4BE9C150AF92143,
        GROUP_NAME,
        "count_pcre_iphone_ipad_ipod_opera_a4be9c150af92143"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a4be9c150af92143)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a4be9c150af92143)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a4be9c150af92143)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a4be9c150af92143)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a4be9c150af92143)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a4be9c150af92143)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a4be9c150af92143)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a4be9c150af92143)]
    #[bench::space_run(args = (8usize), setup = setup_native_a4be9c150af92143)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a4be9c150af92143)]
    #[bench::alternating(args = (10usize), setup = setup_native_a4be9c150af92143)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a4be9c150af92143)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a4be9c150af92143)]
    fn native_a4be9c150af92143(input: support::Input) -> usize {
        let result = native_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a4be9c150af92143"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a4be9c150af92143(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A4BE9C150AF92143,
        GROUP_NAME,
        "count_rust_iphone_ipad_ipod_opera_a4be9c150af92143"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a4be9c150af92143)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a4be9c150af92143)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a4be9c150af92143)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a4be9c150af92143)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a4be9c150af92143)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a4be9c150af92143)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a4be9c150af92143)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a4be9c150af92143)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a4be9c150af92143)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a4be9c150af92143)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a4be9c150af92143)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a4be9c150af92143)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a4be9c150af92143)]
    fn rust_a4be9c150af92143(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a4be9c150af92143"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a4be9c150af92143(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A4BE9C150AF92143,
        GROUP_NAME,
        "count_rust_iphone_ipad_ipod_opera_a4be9c150af92143"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a4be9c150af92143)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a4be9c150af92143)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a4be9c150af92143)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a4be9c150af92143)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a4be9c150af92143)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a4be9c150af92143)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a4be9c150af92143)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a4be9c150af92143)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a4be9c150af92143)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a4be9c150af92143)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a4be9c150af92143)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a4be9c150af92143)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a4be9c150af92143)]
    fn reference_a4be9c150af92143(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a4be9c150af92143"
        );
        std::hint::black_box(result)
    }
    fn setup_native_fd1a434e4a705640(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_FD1A434E4A705640,
        GROUP_NAME,
        "count_pcre_2523_23_markup_fd1a434e4a705640"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_fd1a434e4a705640)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_fd1a434e4a705640)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_fd1a434e4a705640)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_fd1a434e4a705640)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_fd1a434e4a705640)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_fd1a434e4a705640)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_fd1a434e4a705640)]
    #[bench::zero_run(args = (7usize), setup = setup_native_fd1a434e4a705640)]
    #[bench::space_run(args = (8usize), setup = setup_native_fd1a434e4a705640)]
    #[bench::newline_run(args = (9usize), setup = setup_native_fd1a434e4a705640)]
    #[bench::alternating(args = (10usize), setup = setup_native_fd1a434e4a705640)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_fd1a434e4a705640)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_fd1a434e4a705640)]
    fn native_fd1a434e4a705640(input: support::Input) -> usize {
        let result = native_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_fd1a434e4a705640"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_fd1a434e4a705640(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_FD1A434E4A705640,
        GROUP_NAME,
        "count_rust_2523_23_markup_fd1a434e4a705640"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_fd1a434e4a705640)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_fd1a434e4a705640)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_fd1a434e4a705640)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_fd1a434e4a705640)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_fd1a434e4a705640)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_fd1a434e4a705640)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_fd1a434e4a705640)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_fd1a434e4a705640)]
    #[bench::space_run(args = (8usize), setup = setup_rust_fd1a434e4a705640)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_fd1a434e4a705640)]
    #[bench::alternating(args = (10usize), setup = setup_rust_fd1a434e4a705640)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_fd1a434e4a705640)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_fd1a434e4a705640)]
    fn rust_fd1a434e4a705640(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_fd1a434e4a705640"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_fd1a434e4a705640(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FD1A434E4A705640,
        GROUP_NAME,
        "count_rust_2523_23_markup_fd1a434e4a705640"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_fd1a434e4a705640)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_fd1a434e4a705640)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_fd1a434e4a705640)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_fd1a434e4a705640)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_fd1a434e4a705640)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_fd1a434e4a705640)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_fd1a434e4a705640)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_fd1a434e4a705640)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_fd1a434e4a705640)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_fd1a434e4a705640)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_fd1a434e4a705640)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_fd1a434e4a705640)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_fd1a434e4a705640)]
    fn reference_fd1a434e4a705640(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_fd1a434e4a705640"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f0f839595b36e414(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F0F839595B36E414,
        GROUP_NAME,
        "count_pcre_1411_1421_1431_1451_f0f839595b36e414"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f0f839595b36e414)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f0f839595b36e414)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f0f839595b36e414)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f0f839595b36e414)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f0f839595b36e414)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f0f839595b36e414)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f0f839595b36e414)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f0f839595b36e414)]
    #[bench::space_run(args = (8usize), setup = setup_native_f0f839595b36e414)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f0f839595b36e414)]
    #[bench::alternating(args = (10usize), setup = setup_native_f0f839595b36e414)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f0f839595b36e414)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f0f839595b36e414)]
    fn native_f0f839595b36e414(input: support::Input) -> usize {
        let result = native_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f0f839595b36e414"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f0f839595b36e414(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F0F839595B36E414,
        GROUP_NAME,
        "count_rust_1411_1421_1431_1451_f0f839595b36e414"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f0f839595b36e414)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f0f839595b36e414)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f0f839595b36e414)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f0f839595b36e414)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f0f839595b36e414)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f0f839595b36e414)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f0f839595b36e414)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f0f839595b36e414)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f0f839595b36e414)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f0f839595b36e414)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f0f839595b36e414)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f0f839595b36e414)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f0f839595b36e414)]
    fn rust_f0f839595b36e414(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f0f839595b36e414"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f0f839595b36e414(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F0F839595B36E414,
        GROUP_NAME,
        "count_rust_1411_1421_1431_1451_f0f839595b36e414"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f0f839595b36e414)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f0f839595b36e414)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f0f839595b36e414)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f0f839595b36e414)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f0f839595b36e414)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f0f839595b36e414)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f0f839595b36e414)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f0f839595b36e414)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f0f839595b36e414)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f0f839595b36e414)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f0f839595b36e414)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f0f839595b36e414)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f0f839595b36e414)]
    fn reference_f0f839595b36e414(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f0f839595b36e414"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f7be2d0a88d2ac70(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F7BE2D0A88D2AC70,
        GROUP_NAME,
        "count_rust_image_audio_video_model_f7be2d0a88d2ac70"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f7be2d0a88d2ac70)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f7be2d0a88d2ac70)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f7be2d0a88d2ac70)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f7be2d0a88d2ac70)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f7be2d0a88d2ac70)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f7be2d0a88d2ac70)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f7be2d0a88d2ac70)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f7be2d0a88d2ac70)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f7be2d0a88d2ac70)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f7be2d0a88d2ac70)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f7be2d0a88d2ac70)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f7be2d0a88d2ac70)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f7be2d0a88d2ac70)]
    fn rust_f7be2d0a88d2ac70(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f7be2d0a88d2ac70"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f7be2d0a88d2ac70(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F7BE2D0A88D2AC70,
        GROUP_NAME,
        "count_rust_image_audio_video_model_f7be2d0a88d2ac70"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f7be2d0a88d2ac70)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f7be2d0a88d2ac70)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f7be2d0a88d2ac70)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f7be2d0a88d2ac70)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f7be2d0a88d2ac70)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f7be2d0a88d2ac70)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f7be2d0a88d2ac70)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f7be2d0a88d2ac70)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f7be2d0a88d2ac70)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f7be2d0a88d2ac70)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f7be2d0a88d2ac70)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f7be2d0a88d2ac70)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f7be2d0a88d2ac70)]
    fn reference_f7be2d0a88d2ac70(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f7be2d0a88d2ac70"
        );
        std::hint::black_box(result)
    }
    fn setup_native_be7586c7392e111c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_BE7586C7392E111C,
        GROUP_NAME,
        "count_pcre_ldap_rmi_ldaps_dns_be7586c7392e111c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_be7586c7392e111c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_be7586c7392e111c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_be7586c7392e111c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_be7586c7392e111c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_be7586c7392e111c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_be7586c7392e111c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_be7586c7392e111c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_be7586c7392e111c)]
    #[bench::space_run(args = (8usize), setup = setup_native_be7586c7392e111c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_be7586c7392e111c)]
    #[bench::alternating(args = (10usize), setup = setup_native_be7586c7392e111c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_be7586c7392e111c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_be7586c7392e111c)]
    fn native_be7586c7392e111c(input: support::Input) -> usize {
        let result = native_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_be7586c7392e111c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_be7586c7392e111c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_BE7586C7392E111C,
        GROUP_NAME,
        "count_rust_ldap_rmi_ldaps_dns_be7586c7392e111c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_be7586c7392e111c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_be7586c7392e111c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_be7586c7392e111c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_be7586c7392e111c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_be7586c7392e111c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_be7586c7392e111c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_be7586c7392e111c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_be7586c7392e111c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_be7586c7392e111c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_be7586c7392e111c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_be7586c7392e111c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_be7586c7392e111c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_be7586c7392e111c)]
    fn rust_be7586c7392e111c(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_be7586c7392e111c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_be7586c7392e111c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BE7586C7392E111C,
        GROUP_NAME,
        "count_rust_ldap_rmi_ldaps_dns_be7586c7392e111c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_be7586c7392e111c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_be7586c7392e111c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_be7586c7392e111c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_be7586c7392e111c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_be7586c7392e111c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_be7586c7392e111c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_be7586c7392e111c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_be7586c7392e111c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_be7586c7392e111c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_be7586c7392e111c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_be7586c7392e111c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_be7586c7392e111c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_be7586c7392e111c)]
    fn reference_be7586c7392e111c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_be7586c7392e111c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_bd88335ebb143f33(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_BD88335EBB143F33,
        GROUP_NAME,
        "count_rust_app_config_db_lib_bd88335ebb143f33"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_bd88335ebb143f33)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_bd88335ebb143f33)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_bd88335ebb143f33)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_bd88335ebb143f33)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_bd88335ebb143f33)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_bd88335ebb143f33)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_bd88335ebb143f33)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_bd88335ebb143f33)]
    #[bench::space_run(args = (8usize), setup = setup_rust_bd88335ebb143f33)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_bd88335ebb143f33)]
    #[bench::alternating(args = (10usize), setup = setup_rust_bd88335ebb143f33)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_bd88335ebb143f33)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_bd88335ebb143f33)]
    fn rust_bd88335ebb143f33(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_bd88335ebb143f33"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_bd88335ebb143f33(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BD88335EBB143F33,
        GROUP_NAME,
        "count_rust_app_config_db_lib_bd88335ebb143f33"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_bd88335ebb143f33)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_bd88335ebb143f33)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_bd88335ebb143f33)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_bd88335ebb143f33)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_bd88335ebb143f33)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_bd88335ebb143f33)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_bd88335ebb143f33)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_bd88335ebb143f33)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_bd88335ebb143f33)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_bd88335ebb143f33)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_bd88335ebb143f33)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_bd88335ebb143f33)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_bd88335ebb143f33)]
    fn reference_bd88335ebb143f33(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_bd88335ebb143f33"
        );
        std::hint::black_box(result)
    }
    fn setup_native_2c4d98ea0186e19c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_2C4D98EA0186E19C,
        GROUP_NAME,
        "count_pcre_in_out_mac_ttl_2c4d98ea0186e19c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_2c4d98ea0186e19c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_2c4d98ea0186e19c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_2c4d98ea0186e19c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_2c4d98ea0186e19c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_2c4d98ea0186e19c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_2c4d98ea0186e19c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_2c4d98ea0186e19c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_2c4d98ea0186e19c)]
    #[bench::space_run(args = (8usize), setup = setup_native_2c4d98ea0186e19c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_2c4d98ea0186e19c)]
    #[bench::alternating(args = (10usize), setup = setup_native_2c4d98ea0186e19c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_2c4d98ea0186e19c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_2c4d98ea0186e19c)]
    fn native_2c4d98ea0186e19c(input: support::Input) -> usize {
        let result = native_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_2c4d98ea0186e19c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2c4d98ea0186e19c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2C4D98EA0186E19C,
        GROUP_NAME,
        "count_rust_in_out_mac_ttl_2c4d98ea0186e19c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2c4d98ea0186e19c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2c4d98ea0186e19c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2c4d98ea0186e19c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2c4d98ea0186e19c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2c4d98ea0186e19c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2c4d98ea0186e19c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2c4d98ea0186e19c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2c4d98ea0186e19c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2c4d98ea0186e19c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2c4d98ea0186e19c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2c4d98ea0186e19c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2c4d98ea0186e19c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2c4d98ea0186e19c)]
    fn rust_2c4d98ea0186e19c(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2c4d98ea0186e19c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2c4d98ea0186e19c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2C4D98EA0186E19C,
        GROUP_NAME,
        "count_rust_in_out_mac_ttl_2c4d98ea0186e19c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2c4d98ea0186e19c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2c4d98ea0186e19c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2c4d98ea0186e19c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2c4d98ea0186e19c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2c4d98ea0186e19c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2c4d98ea0186e19c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2c4d98ea0186e19c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2c4d98ea0186e19c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2c4d98ea0186e19c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2c4d98ea0186e19c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2c4d98ea0186e19c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2c4d98ea0186e19c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2c4d98ea0186e19c)]
    fn reference_2c4d98ea0186e19c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2c4d98ea0186e19c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e824bcfde6d7f4f5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E824BCFDE6D7F4F5,
        GROUP_NAME,
        "count_pcre_ldap_ldaps_rmi_dns_e824bcfde6d7f4f5"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e824bcfde6d7f4f5)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e824bcfde6d7f4f5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e824bcfde6d7f4f5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e824bcfde6d7f4f5)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e824bcfde6d7f4f5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e824bcfde6d7f4f5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e824bcfde6d7f4f5)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e824bcfde6d7f4f5)]
    #[bench::space_run(args = (8usize), setup = setup_native_e824bcfde6d7f4f5)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e824bcfde6d7f4f5)]
    #[bench::alternating(args = (10usize), setup = setup_native_e824bcfde6d7f4f5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e824bcfde6d7f4f5)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e824bcfde6d7f4f5)]
    fn native_e824bcfde6d7f4f5(input: support::Input) -> usize {
        let result = native_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e824bcfde6d7f4f5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e824bcfde6d7f4f5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E824BCFDE6D7F4F5,
        GROUP_NAME,
        "count_rust_ldap_ldaps_rmi_dns_e824bcfde6d7f4f5"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e824bcfde6d7f4f5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e824bcfde6d7f4f5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e824bcfde6d7f4f5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e824bcfde6d7f4f5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e824bcfde6d7f4f5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e824bcfde6d7f4f5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e824bcfde6d7f4f5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e824bcfde6d7f4f5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e824bcfde6d7f4f5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e824bcfde6d7f4f5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e824bcfde6d7f4f5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e824bcfde6d7f4f5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e824bcfde6d7f4f5)]
    fn rust_e824bcfde6d7f4f5(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e824bcfde6d7f4f5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e824bcfde6d7f4f5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E824BCFDE6D7F4F5,
        GROUP_NAME,
        "count_rust_ldap_ldaps_rmi_dns_e824bcfde6d7f4f5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e824bcfde6d7f4f5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e824bcfde6d7f4f5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e824bcfde6d7f4f5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e824bcfde6d7f4f5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e824bcfde6d7f4f5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e824bcfde6d7f4f5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e824bcfde6d7f4f5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e824bcfde6d7f4f5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e824bcfde6d7f4f5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e824bcfde6d7f4f5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e824bcfde6d7f4f5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e824bcfde6d7f4f5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e824bcfde6d7f4f5)]
    fn reference_e824bcfde6d7f4f5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e824bcfde6d7f4f5"
        );
        std::hint::black_box(result)
    }
    fn setup_native_80f67a1f9ebe26ab(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_80F67A1F9EBE26AB,
        GROUP_NAME,
        "count_pcre_t_start_0_9hms_80f67a1f9ebe26ab"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_80f67a1f9ebe26ab)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_80f67a1f9ebe26ab)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_80f67a1f9ebe26ab)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_80f67a1f9ebe26ab)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_80f67a1f9ebe26ab)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_80f67a1f9ebe26ab)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_80f67a1f9ebe26ab)]
    #[bench::zero_run(args = (7usize), setup = setup_native_80f67a1f9ebe26ab)]
    #[bench::space_run(args = (8usize), setup = setup_native_80f67a1f9ebe26ab)]
    #[bench::newline_run(args = (9usize), setup = setup_native_80f67a1f9ebe26ab)]
    #[bench::alternating(args = (10usize), setup = setup_native_80f67a1f9ebe26ab)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_80f67a1f9ebe26ab)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_80f67a1f9ebe26ab)]
    fn native_80f67a1f9ebe26ab(input: support::Input) -> usize {
        let result = native_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_80f67a1f9ebe26ab"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_80f67a1f9ebe26ab(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_80F67A1F9EBE26AB,
        GROUP_NAME,
        "count_rust_t_start_0_9hms_80f67a1f9ebe26ab"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_80f67a1f9ebe26ab)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_80f67a1f9ebe26ab)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_80f67a1f9ebe26ab)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_80f67a1f9ebe26ab)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_80f67a1f9ebe26ab)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_80f67a1f9ebe26ab)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_80f67a1f9ebe26ab)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_80f67a1f9ebe26ab)]
    #[bench::space_run(args = (8usize), setup = setup_rust_80f67a1f9ebe26ab)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_80f67a1f9ebe26ab)]
    #[bench::alternating(args = (10usize), setup = setup_rust_80f67a1f9ebe26ab)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_80f67a1f9ebe26ab)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_80f67a1f9ebe26ab)]
    fn rust_80f67a1f9ebe26ab(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_80f67a1f9ebe26ab"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_80f67a1f9ebe26ab(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_80F67A1F9EBE26AB,
        GROUP_NAME,
        "count_rust_t_start_0_9hms_80f67a1f9ebe26ab"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_80f67a1f9ebe26ab)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_80f67a1f9ebe26ab)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_80f67a1f9ebe26ab)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_80f67a1f9ebe26ab)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_80f67a1f9ebe26ab)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_80f67a1f9ebe26ab)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_80f67a1f9ebe26ab)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_80f67a1f9ebe26ab)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_80f67a1f9ebe26ab)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_80f67a1f9ebe26ab)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_80f67a1f9ebe26ab)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_80f67a1f9ebe26ab)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_80f67a1f9ebe26ab)]
    fn reference_80f67a1f9ebe26ab(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_80f67a1f9ebe26ab"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_951390026455de1e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_951390026455DE1E,
        GROUP_NAME,
        "count_rust_atp_0_9_4_951390026455de1e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_951390026455de1e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_951390026455de1e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_951390026455de1e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_951390026455de1e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_951390026455de1e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_951390026455de1e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_951390026455de1e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_951390026455de1e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_951390026455de1e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_951390026455de1e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_951390026455de1e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_951390026455de1e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_951390026455de1e)]
    fn rust_951390026455de1e(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_951390026455de1e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_951390026455de1e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_951390026455DE1E,
        GROUP_NAME,
        "count_rust_atp_0_9_4_951390026455de1e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_951390026455de1e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_951390026455de1e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_951390026455de1e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_951390026455de1e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_951390026455de1e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_951390026455de1e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_951390026455de1e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_951390026455de1e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_951390026455de1e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_951390026455de1e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_951390026455de1e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_951390026455de1e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_951390026455de1e)]
    fn reference_951390026455de1e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_951390026455de1e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_af91240e89c9404e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_AF91240E89C9404E,
        GROUP_NAME,
        "count_pcre_oneplus_a_za_z0_af91240e89c9404e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_af91240e89c9404e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_af91240e89c9404e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_af91240e89c9404e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_af91240e89c9404e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_af91240e89c9404e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_af91240e89c9404e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_af91240e89c9404e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_af91240e89c9404e)]
    #[bench::space_run(args = (8usize), setup = setup_native_af91240e89c9404e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_af91240e89c9404e)]
    #[bench::alternating(args = (10usize), setup = setup_native_af91240e89c9404e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_af91240e89c9404e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_af91240e89c9404e)]
    fn native_af91240e89c9404e(input: support::Input) -> usize {
        let result = native_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_af91240e89c9404e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_af91240e89c9404e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_AF91240E89C9404E,
        GROUP_NAME,
        "count_rust_oneplus_a_za_z0_af91240e89c9404e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_af91240e89c9404e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_af91240e89c9404e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_af91240e89c9404e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_af91240e89c9404e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_af91240e89c9404e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_af91240e89c9404e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_af91240e89c9404e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_af91240e89c9404e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_af91240e89c9404e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_af91240e89c9404e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_af91240e89c9404e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_af91240e89c9404e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_af91240e89c9404e)]
    fn rust_af91240e89c9404e(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_af91240e89c9404e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_af91240e89c9404e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_AF91240E89C9404E,
        GROUP_NAME,
        "count_rust_oneplus_a_za_z0_af91240e89c9404e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_af91240e89c9404e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_af91240e89c9404e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_af91240e89c9404e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_af91240e89c9404e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_af91240e89c9404e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_af91240e89c9404e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_af91240e89c9404e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_af91240e89c9404e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_af91240e89c9404e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_af91240e89c9404e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_af91240e89c9404e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_af91240e89c9404e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_af91240e89c9404e)]
    fn reference_af91240e89c9404e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_af91240e89c9404e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_80acf5b0ea5d876c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_80ACF5B0EA5D876C,
        GROUP_NAME,
        "count_rust_phicomm_i800_build_applewebk_80acf5b0ea5d876c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_80acf5b0ea5d876c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_80acf5b0ea5d876c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_80acf5b0ea5d876c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_80acf5b0ea5d876c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_80acf5b0ea5d876c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_80acf5b0ea5d876c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_80acf5b0ea5d876c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_80acf5b0ea5d876c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_80acf5b0ea5d876c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_80acf5b0ea5d876c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_80acf5b0ea5d876c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_80acf5b0ea5d876c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_80acf5b0ea5d876c)]
    fn rust_80acf5b0ea5d876c(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_80acf5b0ea5d876c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_80acf5b0ea5d876c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_80ACF5B0EA5D876C,
        GROUP_NAME,
        "count_rust_phicomm_i800_build_applewebk_80acf5b0ea5d876c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_80acf5b0ea5d876c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_80acf5b0ea5d876c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_80acf5b0ea5d876c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_80acf5b0ea5d876c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_80acf5b0ea5d876c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_80acf5b0ea5d876c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_80acf5b0ea5d876c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_80acf5b0ea5d876c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_80acf5b0ea5d876c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_80acf5b0ea5d876c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_80acf5b0ea5d876c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_80acf5b0ea5d876c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_80acf5b0ea5d876c)]
    fn reference_80acf5b0ea5d876c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_80acf5b0ea5d876c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_751f6b3dd86e9f50(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_751F6B3DD86E9F50,
        GROUP_NAME,
        "count_pcre_i_debug_dbug_dbg_751f6b3dd86e9f50"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_751f6b3dd86e9f50)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_751f6b3dd86e9f50)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_751f6b3dd86e9f50)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_751f6b3dd86e9f50)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_751f6b3dd86e9f50)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_751f6b3dd86e9f50)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_751f6b3dd86e9f50)]
    #[bench::zero_run(args = (7usize), setup = setup_native_751f6b3dd86e9f50)]
    #[bench::space_run(args = (8usize), setup = setup_native_751f6b3dd86e9f50)]
    #[bench::newline_run(args = (9usize), setup = setup_native_751f6b3dd86e9f50)]
    #[bench::alternating(args = (10usize), setup = setup_native_751f6b3dd86e9f50)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_751f6b3dd86e9f50)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_751f6b3dd86e9f50)]
    fn native_751f6b3dd86e9f50(input: support::Input) -> usize {
        let result = native_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_751f6b3dd86e9f50"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_751f6b3dd86e9f50(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_751F6B3DD86E9F50,
        GROUP_NAME,
        "count_rust_i_debug_dbug_dbg_751f6b3dd86e9f50"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_751f6b3dd86e9f50)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_751f6b3dd86e9f50)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_751f6b3dd86e9f50)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_751f6b3dd86e9f50)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_751f6b3dd86e9f50)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_751f6b3dd86e9f50)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_751f6b3dd86e9f50)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_751f6b3dd86e9f50)]
    #[bench::space_run(args = (8usize), setup = setup_rust_751f6b3dd86e9f50)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_751f6b3dd86e9f50)]
    #[bench::alternating(args = (10usize), setup = setup_rust_751f6b3dd86e9f50)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_751f6b3dd86e9f50)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_751f6b3dd86e9f50)]
    fn rust_751f6b3dd86e9f50(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_751f6b3dd86e9f50"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_751f6b3dd86e9f50(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_751F6B3DD86E9F50,
        GROUP_NAME,
        "count_rust_i_debug_dbug_dbg_751f6b3dd86e9f50"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_751f6b3dd86e9f50)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_751f6b3dd86e9f50)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_751f6b3dd86e9f50)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_751f6b3dd86e9f50)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_751f6b3dd86e9f50)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_751f6b3dd86e9f50)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_751f6b3dd86e9f50)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_751f6b3dd86e9f50)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_751f6b3dd86e9f50)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_751f6b3dd86e9f50)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_751f6b3dd86e9f50)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_751f6b3dd86e9f50)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_751f6b3dd86e9f50)]
    fn reference_751f6b3dd86e9f50(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_751f6b3dd86e9f50"
        );
        std::hint::black_box(result)
    }
    fn setup_native_1f26eb89bfac5cc8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_1F26EB89BFAC5CC8,
        GROUP_NAME,
        "count_pcre_i_information_info_inf_1f26eb89bfac5cc8"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_1f26eb89bfac5cc8)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_1f26eb89bfac5cc8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_1f26eb89bfac5cc8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_1f26eb89bfac5cc8)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_1f26eb89bfac5cc8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_1f26eb89bfac5cc8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_1f26eb89bfac5cc8)]
    #[bench::zero_run(args = (7usize), setup = setup_native_1f26eb89bfac5cc8)]
    #[bench::space_run(args = (8usize), setup = setup_native_1f26eb89bfac5cc8)]
    #[bench::newline_run(args = (9usize), setup = setup_native_1f26eb89bfac5cc8)]
    #[bench::alternating(args = (10usize), setup = setup_native_1f26eb89bfac5cc8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_1f26eb89bfac5cc8)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_1f26eb89bfac5cc8)]
    fn native_1f26eb89bfac5cc8(input: support::Input) -> usize {
        let result = native_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_1f26eb89bfac5cc8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1f26eb89bfac5cc8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1F26EB89BFAC5CC8,
        GROUP_NAME,
        "count_rust_i_information_info_inf_1f26eb89bfac5cc8"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1f26eb89bfac5cc8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1f26eb89bfac5cc8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1f26eb89bfac5cc8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1f26eb89bfac5cc8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1f26eb89bfac5cc8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1f26eb89bfac5cc8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1f26eb89bfac5cc8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1f26eb89bfac5cc8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1f26eb89bfac5cc8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1f26eb89bfac5cc8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1f26eb89bfac5cc8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1f26eb89bfac5cc8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1f26eb89bfac5cc8)]
    fn rust_1f26eb89bfac5cc8(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1f26eb89bfac5cc8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1f26eb89bfac5cc8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1F26EB89BFAC5CC8,
        GROUP_NAME,
        "count_rust_i_information_info_inf_1f26eb89bfac5cc8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1f26eb89bfac5cc8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1f26eb89bfac5cc8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1f26eb89bfac5cc8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1f26eb89bfac5cc8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1f26eb89bfac5cc8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1f26eb89bfac5cc8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1f26eb89bfac5cc8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1f26eb89bfac5cc8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1f26eb89bfac5cc8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1f26eb89bfac5cc8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1f26eb89bfac5cc8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1f26eb89bfac5cc8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1f26eb89bfac5cc8)]
    fn reference_1f26eb89bfac5cc8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1f26eb89bfac5cc8"
        );
        std::hint::black_box(result)
    }
    fn setup_native_82b8ddfe853fc820(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_82B8DDFE853FC820,
        GROUP_NAME,
        "count_pcre_gwtest_forms_sso_parse_82b8ddfe853fc820"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_82b8ddfe853fc820)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_82b8ddfe853fc820)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_82b8ddfe853fc820)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_82b8ddfe853fc820)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_82b8ddfe853fc820)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_82b8ddfe853fc820)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_82b8ddfe853fc820)]
    #[bench::zero_run(args = (7usize), setup = setup_native_82b8ddfe853fc820)]
    #[bench::space_run(args = (8usize), setup = setup_native_82b8ddfe853fc820)]
    #[bench::newline_run(args = (9usize), setup = setup_native_82b8ddfe853fc820)]
    #[bench::alternating(args = (10usize), setup = setup_native_82b8ddfe853fc820)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_82b8ddfe853fc820)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_82b8ddfe853fc820)]
    fn native_82b8ddfe853fc820(input: support::Input) -> usize {
        let result = native_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_82b8ddfe853fc820"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_82b8ddfe853fc820(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_82B8DDFE853FC820,
        GROUP_NAME,
        "count_rust_gwtest_forms_sso_parse_82b8ddfe853fc820"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_82b8ddfe853fc820)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_82b8ddfe853fc820)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_82b8ddfe853fc820)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_82b8ddfe853fc820)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_82b8ddfe853fc820)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_82b8ddfe853fc820)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_82b8ddfe853fc820)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_82b8ddfe853fc820)]
    #[bench::space_run(args = (8usize), setup = setup_rust_82b8ddfe853fc820)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_82b8ddfe853fc820)]
    #[bench::alternating(args = (10usize), setup = setup_rust_82b8ddfe853fc820)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_82b8ddfe853fc820)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_82b8ddfe853fc820)]
    fn rust_82b8ddfe853fc820(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_82b8ddfe853fc820"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_82b8ddfe853fc820(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_82B8DDFE853FC820,
        GROUP_NAME,
        "count_rust_gwtest_forms_sso_parse_82b8ddfe853fc820"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_82b8ddfe853fc820)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_82b8ddfe853fc820)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_82b8ddfe853fc820)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_82b8ddfe853fc820)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_82b8ddfe853fc820)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_82b8ddfe853fc820)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_82b8ddfe853fc820)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_82b8ddfe853fc820)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_82b8ddfe853fc820)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_82b8ddfe853fc820)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_82b8ddfe853fc820)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_82b8ddfe853fc820)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_82b8ddfe853fc820)]
    fn reference_82b8ddfe853fc820(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_82b8ddfe853fc820"
        );
        std::hint::black_box(result)
    }
    fn setup_native_72c3e42a3485d6f4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_72C3E42A3485D6F4,
        GROUP_NAME,
        "count_pcre_2_1_9a_fa_72c3e42a3485d6f4"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_72c3e42a3485d6f4)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_72c3e42a3485d6f4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_72c3e42a3485d6f4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_72c3e42a3485d6f4)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_72c3e42a3485d6f4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_72c3e42a3485d6f4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_72c3e42a3485d6f4)]
    #[bench::zero_run(args = (7usize), setup = setup_native_72c3e42a3485d6f4)]
    #[bench::space_run(args = (8usize), setup = setup_native_72c3e42a3485d6f4)]
    #[bench::newline_run(args = (9usize), setup = setup_native_72c3e42a3485d6f4)]
    #[bench::alternating(args = (10usize), setup = setup_native_72c3e42a3485d6f4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_72c3e42a3485d6f4)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_72c3e42a3485d6f4)]
    fn native_72c3e42a3485d6f4(input: support::Input) -> usize {
        let result = native_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_72c3e42a3485d6f4"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_72c3e42a3485d6f4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_72C3E42A3485D6F4,
        GROUP_NAME,
        "count_rust_2_1_9a_fa_72c3e42a3485d6f4"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_72c3e42a3485d6f4)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_72c3e42a3485d6f4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_72c3e42a3485d6f4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_72c3e42a3485d6f4)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_72c3e42a3485d6f4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_72c3e42a3485d6f4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_72c3e42a3485d6f4)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_72c3e42a3485d6f4)]
    #[bench::space_run(args = (8usize), setup = setup_rust_72c3e42a3485d6f4)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_72c3e42a3485d6f4)]
    #[bench::alternating(args = (10usize), setup = setup_rust_72c3e42a3485d6f4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_72c3e42a3485d6f4)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_72c3e42a3485d6f4)]
    fn rust_72c3e42a3485d6f4(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_72c3e42a3485d6f4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_72c3e42a3485d6f4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_72C3E42A3485D6F4,
        GROUP_NAME,
        "count_rust_2_1_9a_fa_72c3e42a3485d6f4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_72c3e42a3485d6f4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_72c3e42a3485d6f4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_72c3e42a3485d6f4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_72c3e42a3485d6f4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_72c3e42a3485d6f4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_72c3e42a3485d6f4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_72c3e42a3485d6f4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_72c3e42a3485d6f4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_72c3e42a3485d6f4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_72c3e42a3485d6f4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_72c3e42a3485d6f4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_72c3e42a3485d6f4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_72c3e42a3485d6f4)]
    fn reference_72c3e42a3485d6f4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_72c3e42a3485d6f4"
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
                criterion::BenchmarkId::new(RUST_611071B0ACC68A17.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_611071b0acc68a17(regime);
                    bencher.iter(|| rust_611071b0acc68a17(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_611071B0ACC68A17.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_611071b0acc68a17(regime);
                    bencher.iter(|| reference_611071b0acc68a17(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_80635BE0EF8F0CDE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_80635be0ef8f0cde(regime);
                    bencher.iter(|| native_80635be0ef8f0cde(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_80635BE0EF8F0CDE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_80635be0ef8f0cde(regime);
                    bencher.iter(|| rust_80635be0ef8f0cde(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_80635BE0EF8F0CDE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_80635be0ef8f0cde(regime);
                    bencher.iter(|| reference_80635be0ef8f0cde(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E9B46394D35E3CFD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e9b46394d35e3cfd(regime);
                    bencher.iter(|| rust_e9b46394d35e3cfd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E9B46394D35E3CFD.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e9b46394d35e3cfd(regime);
                    bencher.iter(|| reference_e9b46394d35e3cfd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_8A8137F297D1E8A2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_8a8137f297d1e8a2(regime);
                    bencher.iter(|| native_8a8137f297d1e8a2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8A8137F297D1E8A2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8a8137f297d1e8a2(regime);
                    bencher.iter(|| rust_8a8137f297d1e8a2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8A8137F297D1E8A2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8a8137f297d1e8a2(regime);
                    bencher.iter(|| reference_8a8137f297d1e8a2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C8983CF58EC9BCB5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c8983cf58ec9bcb5(regime);
                    bencher.iter(|| native_c8983cf58ec9bcb5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C8983CF58EC9BCB5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c8983cf58ec9bcb5(regime);
                    bencher.iter(|| rust_c8983cf58ec9bcb5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C8983CF58EC9BCB5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c8983cf58ec9bcb5(regime);
                    bencher.iter(|| reference_c8983cf58ec9bcb5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F33452E43E3D0B5B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f33452e43e3d0b5b(regime);
                    bencher.iter(|| native_f33452e43e3d0b5b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F33452E43E3D0B5B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f33452e43e3d0b5b(regime);
                    bencher.iter(|| rust_f33452e43e3d0b5b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F33452E43E3D0B5B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f33452e43e3d0b5b(regime);
                    bencher.iter(|| reference_f33452e43e3d0b5b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_068F77334A29B850.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_068f77334a29b850(regime);
                    bencher.iter(|| native_068f77334a29b850(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_068F77334A29B850.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_068f77334a29b850(regime);
                    bencher.iter(|| rust_068f77334a29b850(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_068F77334A29B850.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_068f77334a29b850(regime);
                    bencher.iter(|| reference_068f77334a29b850(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_7792246FEF95B99D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_7792246fef95b99d(regime);
                    bencher.iter(|| native_7792246fef95b99d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7792246FEF95B99D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7792246fef95b99d(regime);
                    bencher.iter(|| rust_7792246fef95b99d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7792246FEF95B99D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7792246fef95b99d(regime);
                    bencher.iter(|| reference_7792246fef95b99d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E017F6EEB3175F8D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e017f6eeb3175f8d(regime);
                    bencher.iter(|| native_e017f6eeb3175f8d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E017F6EEB3175F8D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e017f6eeb3175f8d(regime);
                    bencher.iter(|| rust_e017f6eeb3175f8d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E017F6EEB3175F8D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e017f6eeb3175f8d(regime);
                    bencher.iter(|| reference_e017f6eeb3175f8d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_1E8ACAEBCA1C5D71.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_1e8acaebca1c5d71(regime);
                    bencher.iter(|| native_1e8acaebca1c5d71(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1E8ACAEBCA1C5D71.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1e8acaebca1c5d71(regime);
                    bencher.iter(|| rust_1e8acaebca1c5d71(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1E8ACAEBCA1C5D71.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1e8acaebca1c5d71(regime);
                    bencher.iter(|| reference_1e8acaebca1c5d71(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4905DA29A2BB8522.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4905da29a2bb8522(regime);
                    bencher.iter(|| rust_4905da29a2bb8522(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4905DA29A2BB8522.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4905da29a2bb8522(regime);
                    bencher.iter(|| reference_4905da29a2bb8522(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3E36BB1254191546.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3e36bb1254191546(regime);
                    bencher.iter(|| rust_3e36bb1254191546(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3E36BB1254191546.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3e36bb1254191546(regime);
                    bencher.iter(|| reference_3e36bb1254191546(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F3D675EA7395231D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f3d675ea7395231d(regime);
                    bencher.iter(|| native_f3d675ea7395231d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F3D675EA7395231D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f3d675ea7395231d(regime);
                    bencher.iter(|| rust_f3d675ea7395231d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F3D675EA7395231D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f3d675ea7395231d(regime);
                    bencher.iter(|| reference_f3d675ea7395231d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_577AA7C7AC5CF085.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_577aa7c7ac5cf085(regime);
                    bencher.iter(|| native_577aa7c7ac5cf085(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_577AA7C7AC5CF085.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_577aa7c7ac5cf085(regime);
                    bencher.iter(|| rust_577aa7c7ac5cf085(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_577AA7C7AC5CF085.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_577aa7c7ac5cf085(regime);
                    bencher.iter(|| reference_577aa7c7ac5cf085(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B357329674F83522.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b357329674f83522(regime);
                    bencher.iter(|| native_b357329674f83522(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B357329674F83522.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b357329674f83522(regime);
                    bencher.iter(|| rust_b357329674f83522(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B357329674F83522.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b357329674f83522(regime);
                    bencher.iter(|| reference_b357329674f83522(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_413C28682A3471E4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_413c28682a3471e4(regime);
                    bencher.iter(|| native_413c28682a3471e4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_413C28682A3471E4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_413c28682a3471e4(regime);
                    bencher.iter(|| rust_413c28682a3471e4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_413C28682A3471E4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_413c28682a3471e4(regime);
                    bencher.iter(|| reference_413c28682a3471e4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A4BE9C150AF92143.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a4be9c150af92143(regime);
                    bencher.iter(|| native_a4be9c150af92143(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A4BE9C150AF92143.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a4be9c150af92143(regime);
                    bencher.iter(|| rust_a4be9c150af92143(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A4BE9C150AF92143.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a4be9c150af92143(regime);
                    bencher.iter(|| reference_a4be9c150af92143(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_FD1A434E4A705640.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_fd1a434e4a705640(regime);
                    bencher.iter(|| native_fd1a434e4a705640(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FD1A434E4A705640.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_fd1a434e4a705640(regime);
                    bencher.iter(|| rust_fd1a434e4a705640(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FD1A434E4A705640.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_fd1a434e4a705640(regime);
                    bencher.iter(|| reference_fd1a434e4a705640(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F0F839595B36E414.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f0f839595b36e414(regime);
                    bencher.iter(|| native_f0f839595b36e414(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F0F839595B36E414.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f0f839595b36e414(regime);
                    bencher.iter(|| rust_f0f839595b36e414(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F0F839595B36E414.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f0f839595b36e414(regime);
                    bencher.iter(|| reference_f0f839595b36e414(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F7BE2D0A88D2AC70.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f7be2d0a88d2ac70(regime);
                    bencher.iter(|| rust_f7be2d0a88d2ac70(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F7BE2D0A88D2AC70.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f7be2d0a88d2ac70(regime);
                    bencher.iter(|| reference_f7be2d0a88d2ac70(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_BE7586C7392E111C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_be7586c7392e111c(regime);
                    bencher.iter(|| native_be7586c7392e111c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BE7586C7392E111C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_be7586c7392e111c(regime);
                    bencher.iter(|| rust_be7586c7392e111c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BE7586C7392E111C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_be7586c7392e111c(regime);
                    bencher.iter(|| reference_be7586c7392e111c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BD88335EBB143F33.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_bd88335ebb143f33(regime);
                    bencher.iter(|| rust_bd88335ebb143f33(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BD88335EBB143F33.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_bd88335ebb143f33(regime);
                    bencher.iter(|| reference_bd88335ebb143f33(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_2C4D98EA0186E19C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_2c4d98ea0186e19c(regime);
                    bencher.iter(|| native_2c4d98ea0186e19c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2C4D98EA0186E19C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2c4d98ea0186e19c(regime);
                    bencher.iter(|| rust_2c4d98ea0186e19c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2C4D98EA0186E19C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2c4d98ea0186e19c(regime);
                    bencher.iter(|| reference_2c4d98ea0186e19c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E824BCFDE6D7F4F5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e824bcfde6d7f4f5(regime);
                    bencher.iter(|| native_e824bcfde6d7f4f5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E824BCFDE6D7F4F5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e824bcfde6d7f4f5(regime);
                    bencher.iter(|| rust_e824bcfde6d7f4f5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E824BCFDE6D7F4F5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e824bcfde6d7f4f5(regime);
                    bencher.iter(|| reference_e824bcfde6d7f4f5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_80F67A1F9EBE26AB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_80f67a1f9ebe26ab(regime);
                    bencher.iter(|| native_80f67a1f9ebe26ab(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_80F67A1F9EBE26AB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_80f67a1f9ebe26ab(regime);
                    bencher.iter(|| rust_80f67a1f9ebe26ab(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_80F67A1F9EBE26AB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_80f67a1f9ebe26ab(regime);
                    bencher.iter(|| reference_80f67a1f9ebe26ab(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_951390026455DE1E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_951390026455de1e(regime);
                    bencher.iter(|| rust_951390026455de1e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_951390026455DE1E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_951390026455de1e(regime);
                    bencher.iter(|| reference_951390026455de1e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_AF91240E89C9404E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_af91240e89c9404e(regime);
                    bencher.iter(|| native_af91240e89c9404e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_AF91240E89C9404E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_af91240e89c9404e(regime);
                    bencher.iter(|| rust_af91240e89c9404e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_AF91240E89C9404E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_af91240e89c9404e(regime);
                    bencher.iter(|| reference_af91240e89c9404e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_80ACF5B0EA5D876C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_80acf5b0ea5d876c(regime);
                    bencher.iter(|| rust_80acf5b0ea5d876c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_80ACF5B0EA5D876C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_80acf5b0ea5d876c(regime);
                    bencher.iter(|| reference_80acf5b0ea5d876c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_751F6B3DD86E9F50.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_751f6b3dd86e9f50(regime);
                    bencher.iter(|| native_751f6b3dd86e9f50(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_751F6B3DD86E9F50.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_751f6b3dd86e9f50(regime);
                    bencher.iter(|| rust_751f6b3dd86e9f50(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_751F6B3DD86E9F50.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_751f6b3dd86e9f50(regime);
                    bencher.iter(|| reference_751f6b3dd86e9f50(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_1F26EB89BFAC5CC8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_1f26eb89bfac5cc8(regime);
                    bencher.iter(|| native_1f26eb89bfac5cc8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1F26EB89BFAC5CC8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1f26eb89bfac5cc8(regime);
                    bencher.iter(|| rust_1f26eb89bfac5cc8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1F26EB89BFAC5CC8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1f26eb89bfac5cc8(regime);
                    bencher.iter(|| reference_1f26eb89bfac5cc8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_82B8DDFE853FC820.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_82b8ddfe853fc820(regime);
                    bencher.iter(|| native_82b8ddfe853fc820(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_82B8DDFE853FC820.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_82b8ddfe853fc820(regime);
                    bencher.iter(|| rust_82b8ddfe853fc820(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_82B8DDFE853FC820.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_82b8ddfe853fc820(regime);
                    bencher.iter(|| reference_82b8ddfe853fc820(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_72C3E42A3485D6F4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_72c3e42a3485d6f4(regime);
                    bencher.iter(|| native_72c3e42a3485d6f4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_72C3E42A3485D6F4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_72c3e42a3485d6f4(regime);
                    bencher.iter(|| rust_72c3e42a3485d6f4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_72C3E42A3485D6F4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_72c3e42a3485d6f4(regime);
                    bencher.iter(|| reference_72c3e42a3485d6f4(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [RUST_611071B0ACC68A17 , REFERENCE_611071B0ACC68A17 , NATIVE_80635BE0EF8F0CDE , RUST_80635BE0EF8F0CDE , REFERENCE_80635BE0EF8F0CDE , RUST_E9B46394D35E3CFD , REFERENCE_E9B46394D35E3CFD , NATIVE_8A8137F297D1E8A2 , RUST_8A8137F297D1E8A2 , REFERENCE_8A8137F297D1E8A2 , NATIVE_C8983CF58EC9BCB5 , RUST_C8983CF58EC9BCB5 , REFERENCE_C8983CF58EC9BCB5 , NATIVE_F33452E43E3D0B5B , RUST_F33452E43E3D0B5B , REFERENCE_F33452E43E3D0B5B , NATIVE_068F77334A29B850 , RUST_068F77334A29B850 , REFERENCE_068F77334A29B850 , NATIVE_7792246FEF95B99D , RUST_7792246FEF95B99D , REFERENCE_7792246FEF95B99D , NATIVE_E017F6EEB3175F8D , RUST_E017F6EEB3175F8D , REFERENCE_E017F6EEB3175F8D , NATIVE_1E8ACAEBCA1C5D71 , RUST_1E8ACAEBCA1C5D71 , REFERENCE_1E8ACAEBCA1C5D71 , RUST_4905DA29A2BB8522 , REFERENCE_4905DA29A2BB8522 , RUST_3E36BB1254191546 , REFERENCE_3E36BB1254191546 , NATIVE_F3D675EA7395231D , RUST_F3D675EA7395231D , REFERENCE_F3D675EA7395231D , NATIVE_577AA7C7AC5CF085 , RUST_577AA7C7AC5CF085 , REFERENCE_577AA7C7AC5CF085 , NATIVE_B357329674F83522 , RUST_B357329674F83522 , REFERENCE_B357329674F83522 , NATIVE_413C28682A3471E4 , RUST_413C28682A3471E4 , REFERENCE_413C28682A3471E4 , NATIVE_A4BE9C150AF92143 , RUST_A4BE9C150AF92143 , REFERENCE_A4BE9C150AF92143 , NATIVE_FD1A434E4A705640 , RUST_FD1A434E4A705640 , REFERENCE_FD1A434E4A705640 , NATIVE_F0F839595B36E414 , RUST_F0F839595B36E414 , REFERENCE_F0F839595B36E414 , RUST_F7BE2D0A88D2AC70 , REFERENCE_F7BE2D0A88D2AC70 , NATIVE_BE7586C7392E111C , RUST_BE7586C7392E111C , REFERENCE_BE7586C7392E111C , RUST_BD88335EBB143F33 , REFERENCE_BD88335EBB143F33 , NATIVE_2C4D98EA0186E19C , RUST_2C4D98EA0186E19C , REFERENCE_2C4D98EA0186E19C , NATIVE_E824BCFDE6D7F4F5 , RUST_E824BCFDE6D7F4F5 , REFERENCE_E824BCFDE6D7F4F5 , NATIVE_80F67A1F9EBE26AB , RUST_80F67A1F9EBE26AB , REFERENCE_80F67A1F9EBE26AB , RUST_951390026455DE1E , REFERENCE_951390026455DE1E , NATIVE_AF91240E89C9404E , RUST_AF91240E89C9404E , REFERENCE_AF91240E89C9404E , RUST_80ACF5B0EA5D876C , REFERENCE_80ACF5B0EA5D876C , NATIVE_751F6B3DD86E9F50 , RUST_751F6B3DD86E9F50 , REFERENCE_751F6B3DD86E9F50 , NATIVE_1F26EB89BFAC5CC8 , RUST_1F26EB89BFAC5CC8 , REFERENCE_1F26EB89BFAC5CC8 , NATIVE_82B8DDFE853FC820 , RUST_82B8DDFE853FC820 , REFERENCE_82B8DDFE853FC820 , NATIVE_72C3E42A3485D6F4 , RUST_72C3E42A3485D6F4 , REFERENCE_72C3E42A3485D6F4] , } , } ,);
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
