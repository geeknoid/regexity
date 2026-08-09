//! Count workloads for related pcre expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_pcre_repeat_unicode_031";
regexity::regex!(
    Native0,
    "syswrite\\(\\*fd,[\\x09\\x20]{0,32}[\\x22\\x27][\\w]{1,128}=\\$\\w{1,128} ?[\\x22\\x27],[\\x09\\x20]{0,32}5000\\)",
    dialect = Pcre
);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(
    Native1,
    "syswrite\\(\\*fd,[\\x09\\x20]{0,32}[\\x22\\x27][\\w]{1,128}=\\$username ?[\\x22\\x27],[\\x09\\x20]{0,32}\\d{4}\\)",
    dialect = Pcre
);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(
    Rust1,
    "syswrite\\(\\*fd,[\\x09\\x20]{0,32}[\\x22\\x27][\\w]{1,128}=\\$username ?[\\x22\\x27],[\\x09\\x20]{0,32}\\d{4}\\)",
    dialect = Rust
);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(
    Native2,
    "open\\(\\*fd,[\\x09\\x20]{0,32}[\\x22\\x27]>>\\/tmp\\/[\\w.]{1,128}[\\x22\\x27]\\);[\\x09\\x20]{0,32}syswrite\\(\\*fd,[\\x09\\x20]{0,32}",
    dialect = Pcre
);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(
    Rust2,
    "open\\(\\*fd,[\\x09\\x20]{0,32}[\\x22\\x27]>>\\/tmp\\/[\\w.]{1,128}[\\x22\\x27]\\);[\\x09\\x20]{0,32}syswrite\\(\\*fd,[\\x09\\x20]{0,32}",
    dialect = Rust
);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(
    Native3,
    "if[\\x09\\x20]{0,32}\\(CGI::param\\([\\x22\\x27]\\w{1,64}[\\x22\\x27]\\)\\)\\s{0,128}\\{[\\x09\\x20]{0,32}print [\\x22\\x27]Cache-Control: no-cache\\\\n[\\x22\\x27][\\x09\\x20]{0,32};\\s{0,128}print [\\x22\\x27]Content-type: text\\/html\\\\n\\\\n[\\x22\\x27][\\x09\\x20]{0,32};\\s{0,128}my \\$\\w{1,64}[\\x09\\x20]{0,32}=[\\x09\\x20]{0,32}CGI::param\\([\\x22\\x27]\\w{1,64}[\\x22\\x27]\\)[\\x09\\x20]{0,32};\\s{0,128}system\\([\\x22\\x27]\\$",
    dialect = Pcre
);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(
    Rust3,
    "if[\\x09\\x20]{0,32}\\(CGI::param\\([\\x22\\x27]\\w{1,64}[\\x22\\x27]\\)\\)\\s{0,128}\\{[\\x09\\x20]{0,32}print [\\x22\\x27]Cache-Control: no-cache\\\\n[\\x22\\x27][\\x09\\x20]{0,32};\\s{0,128}print [\\x22\\x27]Content-type: text\\/html\\\\n\\\\n[\\x22\\x27][\\x09\\x20]{0,32};\\s{0,128}my \\$\\w{1,64}[\\x09\\x20]{0,32}=[\\x09\\x20]{0,32}CGI::param\\([\\x22\\x27]\\w{1,64}[\\x22\\x27]\\)[\\x09\\x20]{0,32};\\s{0,128}system\\([\\x22\\x27]\\$",
    dialect = Rust
);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(
    Native4,
    "if[\\x09\\x20]{0,32}\\(\\$\\w{1,64}[\\x09\\x20]{1,32}eq[\\x09\\x20]{1,32}[\\x22\\x27]\\w{1,64}[\\x22\\x27]\\)\\s{0,128}\\{\\s{1,128}my[\\x09\\x20]{1,32}\\$\\w{1,64}[\\x09\\x20]{0,32}\\x3b\\s{1,128}unless[\\x09\\x20]{0,32}\\(open\\(\\$\\w{1,64},[\\x09\\x20]{0,32}\\$\\w{1,64}\\)\\)\\s{0,128}\\{\\s{1,128}goto[\\x09\\x20]{1,32}\\w{1,64}[\\x09\\x20]{0,32}\\x3b\\s{1,128}return[\\x09\\x20]{1,32}0[\\x09\\x20]{0,32}\\x3b\\s{0,128}\\}",
    dialect = Pcre
);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(
    Native5,
    "if[\\x09\\x20]{0,32}\\(\\$\\w{1,64}[\\x09\\x20]{1,32}eq[\\x09\\x20]{1,32}[\\x22\\x27]\\w{1,64}[\\x22\\x27]\\)\\s{0,128}\\{\\s{1,128}print[\\x09\\x20]{0,32}[\\x22\\x27]Content-type",
    dialect = Pcre
);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(
    Rust5,
    "if[\\x09\\x20]{0,32}\\(\\$\\w{1,64}[\\x09\\x20]{1,32}eq[\\x09\\x20]{1,32}[\\x22\\x27]\\w{1,64}[\\x22\\x27]\\)\\s{0,128}\\{\\s{1,128}print[\\x09\\x20]{0,32}[\\x22\\x27]Content-type",
    dialect = Rust
);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(
    Native6,
    "open[\\x09\\x20]{0,32}\\(\\*\\w{1,64}[\\x09\\x20]{0,32},[\\x09\\x20]{0,32}[\\x22\\x27]>",
    dialect = Pcre
);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(
    Rust6,
    "open[\\x09\\x20]{0,32}\\(\\*\\w{1,64}[\\x09\\x20]{0,32},[\\x09\\x20]{0,32}[\\x22\\x27]>",
    dialect = Rust
);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(
    Native7,
    "while[\\x09\\x20]{0,32}\\(<\\w{1,64}>\\)[\\x09\\x20]{0,32}\\{\\s{1,256}\\$\\w{1,64}[\\x09\\x20]{0,32}\\.=[\\x09\\x20]{0,32}\\$_;\\s{0,256}\\}",
    dialect = Pcre
);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(
    Rust7,
    "while[\\x09\\x20]{0,32}\\(<\\w{1,64}>\\)[\\x09\\x20]{0,32}\\{\\s{1,256}\\$\\w{1,64}[\\x09\\x20]{0,32}\\.=[\\x09\\x20]{0,32}\\$_;\\s{0,256}\\}",
    dialect = Rust
);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(
    Native8,
    "self\\.__shell[\\x09\\x20]{0,32}=[\\x09\\x20]{0,32}[\\x22\\x27]cmd.exe[\\x09\\x20]{1,32}\\/q[\\x09\\x20]{1,32}\\/K [\\x22\\x27]",
    dialect = Pcre
);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(
    Rust8,
    "self\\.__shell[\\x09\\x20]{0,32}=[\\x09\\x20]{0,32}[\\x22\\x27]cmd.exe[\\x09\\x20]{1,32}\\/q[\\x09\\x20]{1,32}\\/K [\\x22\\x27]",
    dialect = Rust
);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(
    Native9,
    "=[\\x09\\x20]{0,32}str\\(int\\(time\\.time\\(\\)\\)[\\x09\\x20]{0,32}-[\\x09\\x20]{0,32}random\\.randint\\(\\d{1,10}[\\x09\\x20]{0,32},[\\x09\\x20]{0,32}\\d{1,10}\\)\\)[\\x09\\x20]{0,32}\\+[\\x09\\x20]{0,32}str\\(uuid\\.uuid4\\(\\)\\)\\.split\\([\\x22\\x27]\\-[\\x22\\x27]\\)\\[0\\]",
    dialect = Pcre
);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(
    Rust9,
    "=[\\x09\\x20]{0,32}str\\(int\\(time\\.time\\(\\)\\)[\\x09\\x20]{0,32}-[\\x09\\x20]{0,32}random\\.randint\\(\\d{1,10}[\\x09\\x20]{0,32},[\\x09\\x20]{0,32}\\d{1,10}\\)\\)[\\x09\\x20]{0,32}\\+[\\x09\\x20]{0,32}str\\(uuid\\.uuid4\\(\\)\\)\\.split\\([\\x22\\x27]\\-[\\x22\\x27]\\)\\[0\\]",
    dialect = Rust
);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(
    Native10,
    "socket[\\x09\\x20]{0,32}\\(SERVER[\\x09\\x20]{0,32},[\\x09\\x20]{0,32}PF_UNIX[\\x09\\x20]{0,32},[\\x09\\x20]{0,32}SOCK_STREAM[\\x09\\x20]{0,32},[\\x09\\x20]{0,32}0[\\x09\\x20]{0,32}\\)[\\x09\\x20]{0,32};\\s{0,128}unlink",
    dialect = Pcre
);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(
    Rust10,
    "socket[\\x09\\x20]{0,32}\\(SERVER[\\x09\\x20]{0,32},[\\x09\\x20]{0,32}PF_UNIX[\\x09\\x20]{0,32},[\\x09\\x20]{0,32}SOCK_STREAM[\\x09\\x20]{0,32},[\\x09\\x20]{0,32}0[\\x09\\x20]{0,32}\\)[\\x09\\x20]{0,32};\\s{0,128}unlink",
    dialect = Rust
);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(
    Native11,
    "\\\\Release\\\\[a-z]{0,8}katz.pdb",
    dialect = Pcre
);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Rust11, "\\\\Release\\\\[a-z]{0,8}katz.pdb", dialect = Rust);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(Native12, "\\\\Debug\\\\[a-z]{0,8}katz.pdb", dialect = Pcre);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Rust12, "\\\\Debug\\\\[a-z]{0,8}katz.pdb", dialect = Rust);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(
    Native13,
    "Windows Phone .{0,200}(Edge)/(\\d+)\\.(\\d+)",
    dialect = Pcre
);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(
    Rust13,
    "Windows Phone .{0,200}(Edge)/(\\d+)\\.(\\d+)",
    dialect = Rust
);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(Native14, "spinstall[\\w]?[\\._]aspx", dialect = Pcre);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(Rust14, "spinstall[\\w]?[\\._]aspx", dialect = Rust);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(Native15, "App_Web_spinstall\\d{0,1}.aspx", dialect = Pcre);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Rust15, "App_Web_spinstall\\d{0,1}.aspx", dialect = Rust);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(
    Native16,
    "CFNetwork/.{0,100} Darwin/24\\.([0-5])\\.\\d+",
    dialect = Pcre
);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(
    Rust16,
    "CFNetwork/.{0,100} Darwin/24\\.([0-5])\\.\\d+",
    dialect = Rust
);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(
    Native17,
    "CFNetwork/.{0,100} Darwin/23\\.([0-5])\\.\\d+",
    dialect = Pcre
);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(
    Rust17,
    "CFNetwork/.{0,100} Darwin/23\\.([0-5])\\.\\d+",
    dialect = Rust
);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(
    Native18,
    "CFNetwork/.{0,100} Darwin/22\\.([0-5])\\.\\d+",
    dialect = Pcre
);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(
    Rust18,
    "CFNetwork/.{0,100} Darwin/22\\.([0-5])\\.\\d+",
    dialect = Rust
);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(
    Native19,
    "\\/Author.?\\(([a-zA-Z0-9]{200,})",
    dialect = Pcre
);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(Rust19, "\\/Author.?\\(([a-zA-Z0-9]{200,})", dialect = Rust);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(
    Native20,
    "\\/Creator.?\\(([a-zA-Z0-9]{300,})",
    dialect = Pcre
);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(Rust20, "\\/Creator.?\\(([a-zA-Z0-9]{300,})", dialect = Rust);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(
    Native21,
    "\\/Producer.?\\(([a-zA-Z0-9]{200,})",
    dialect = Pcre
);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(
    Rust21,
    "\\/Producer.?\\(([a-zA-Z0-9]{200,})",
    dialect = Rust
);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(
    Native22,
    "\\/Keywords.?\\(([a-zA-Z0-9]{200,})",
    dialect = Pcre
);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(
    Rust22,
    "\\/Keywords.?\\(([a-zA-Z0-9]{200,})",
    dialect = Rust
);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(Native23, "\\/Title.?\\(([a-zA-Z0-9]{200,})", dialect = Pcre);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(Rust23, "\\/Title.?\\(([a-zA-Z0-9]{200,})", dialect = Rust);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(
    Native24,
    "\\/CreationDate.?\\(([a-zA-Z0-9]{200,})",
    dialect = Pcre
);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(
    Rust24,
    "\\/CreationDate.?\\(([a-zA-Z0-9]{200,})",
    dialect = Rust
);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(
    Native25,
    "CFNetwork/.{0,100} Darwin/(22)\\.\\d+",
    dialect = Pcre
);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(
    Rust25,
    "CFNetwork/.{0,100} Darwin/(22)\\.\\d+",
    dialect = Rust
);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(
    Native26,
    "CFNetwork/7.{0,100} Darwin/(15)\\.\\d+",
    dialect = Pcre
);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(
    Rust26,
    "CFNetwork/7.{0,100} Darwin/(15)\\.\\d+",
    dialect = Rust
);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(
    Native27,
    "CFNetwork/7.{0,100} Darwin/(14)\\.\\d+",
    dialect = Pcre
);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(
    Rust27,
    "CFNetwork/7.{0,100} Darwin/(14)\\.\\d+",
    dialect = Rust
);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(
    Native28,
    "CFNetwork/9.{0,100} Darwin/(18)\\.\\d+",
    dialect = Pcre
);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(
    Rust28,
    "CFNetwork/9.{0,100} Darwin/(18)\\.\\d+",
    dialect = Rust
);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(
    Native29,
    "CFNetwork/.{0,100} Darwin/(21)\\.\\d+",
    dialect = Pcre
);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(
    Rust29,
    "CFNetwork/.{0,100} Darwin/(21)\\.\\d+",
    dialect = Rust
);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(
    Native30,
    "CFNetwork/.{0,100} Darwin/(20)\\.\\d+",
    dialect = Pcre
);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(
    Rust30,
    "CFNetwork/.{0,100} Darwin/(20)\\.\\d+",
    dialect = Rust
);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(
    Native31,
    "CFNetwork/.{0,100} Darwin/(9)\\.\\d+",
    dialect = Pcre
);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(
    Rust31,
    "CFNetwork/.{0,100} Darwin/(9)\\.\\d+",
    dialect = Rust
);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 13792usize,
        id: "47df8b6037d30615",
        pattern: "syswrite\\(\\*fd,[\\x09\\x20]{0,32}[\\x22\\x27][\\w]{1,128}=\\$\\w{1,128} ?[\\x22\\x27],[\\x09\\x20]{0,32}5000\\)",
        engine: "YARA regex",
        url: "https://github.com/Neo23x0/signature-base/blob/e737ebd96c27a52ee99485d4d3e02e9c256d1d3a/yara/apt_pulsesecure.yar",
        dialect: "pcre",
        native: Some(native_count_0),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some("Compiled regex exceeds size limit of 10485760 bytes."),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 1usize,
        index: 13793usize,
        id: "6e4891a6c02345ab",
        pattern: "syswrite\\(\\*fd,[\\x09\\x20]{0,32}[\\x22\\x27][\\w]{1,128}=\\$username ?[\\x22\\x27],[\\x09\\x20]{0,32}\\d{4}\\)",
        engine: "YARA regex",
        url: "https://github.com/Neo23x0/signature-base/blob/e737ebd96c27a52ee99485d4d3e02e9c256d1d3a/yara/apt_pulsesecure.yar",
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
        index: 13609usize,
        id: "34b0218744743b8b",
        pattern: "open\\(\\*fd,[\\x09\\x20]{0,32}[\\x22\\x27]>>\\/tmp\\/[\\w.]{1,128}[\\x22\\x27]\\);[\\x09\\x20]{0,32}syswrite\\(\\*fd,[\\x09\\x20]{0,32}",
        engine: "YARA regex",
        url: "https://github.com/Neo23x0/signature-base/blob/e737ebd96c27a52ee99485d4d3e02e9c256d1d3a/yara/apt_pulsesecure.yar",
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
        index: 13458usize,
        id: "32cc7dae461d6f61",
        pattern: "if[\\x09\\x20]{0,32}\\(CGI::param\\([\\x22\\x27]\\w{1,64}[\\x22\\x27]\\)\\)\\s{0,128}\\{[\\x09\\x20]{0,32}print [\\x22\\x27]Cache-Control: no-cache\\\\n[\\x22\\x27][\\x09\\x20]{0,32};\\s{0,128}print [\\x22\\x27]Content-type: text\\/html\\\\n\\\\n[\\x22\\x27][\\x09\\x20]{0,32};\\s{0,128}my \\$\\w{1,64}[\\x09\\x20]{0,32}=[\\x09\\x20]{0,32}CGI::param\\([\\x22\\x27]\\w{1,64}[\\x22\\x27]\\)[\\x09\\x20]{0,32};\\s{0,128}system\\([\\x22\\x27]\\$",
        engine: "YARA regex",
        url: "https://github.com/Neo23x0/signature-base/blob/e737ebd96c27a52ee99485d4d3e02e9c256d1d3a/yara/apt_pulsesecure.yar",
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
        index: 13459usize,
        id: "580ace94ccf7ae67",
        pattern: "if[\\x09\\x20]{0,32}\\(\\$\\w{1,64}[\\x09\\x20]{1,32}eq[\\x09\\x20]{1,32}[\\x22\\x27]\\w{1,64}[\\x22\\x27]\\)\\s{0,128}\\{\\s{1,128}my[\\x09\\x20]{1,32}\\$\\w{1,64}[\\x09\\x20]{0,32}\\x3b\\s{1,128}unless[\\x09\\x20]{0,32}\\(open\\(\\$\\w{1,64},[\\x09\\x20]{0,32}\\$\\w{1,64}\\)\\)\\s{0,128}\\{\\s{1,128}goto[\\x09\\x20]{1,32}\\w{1,64}[\\x09\\x20]{0,32}\\x3b\\s{1,128}return[\\x09\\x20]{1,32}0[\\x09\\x20]{0,32}\\x3b\\s{0,128}\\}",
        engine: "YARA regex",
        url: "https://github.com/Neo23x0/signature-base/blob/e737ebd96c27a52ee99485d4d3e02e9c256d1d3a/yara/apt_pulsesecure.yar",
        dialect: "pcre",
        native: Some(native_count_4),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some("Compiled regex exceeds size limit of 10485760 bytes."),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 5usize,
        index: 13460usize,
        id: "2a48e2bf1bcaa3f5",
        pattern: "if[\\x09\\x20]{0,32}\\(\\$\\w{1,64}[\\x09\\x20]{1,32}eq[\\x09\\x20]{1,32}[\\x22\\x27]\\w{1,64}[\\x22\\x27]\\)\\s{0,128}\\{\\s{1,128}print[\\x09\\x20]{0,32}[\\x22\\x27]Content-type",
        engine: "YARA regex",
        url: "https://github.com/Neo23x0/signature-base/blob/e737ebd96c27a52ee99485d4d3e02e9c256d1d3a/yara/apt_pulsesecure.yar",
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
        index: 13607usize,
        id: "7b50b1be766583c2",
        pattern: "open[\\x09\\x20]{0,32}\\(\\*\\w{1,64}[\\x09\\x20]{0,32},[\\x09\\x20]{0,32}[\\x22\\x27]>",
        engine: "YARA regex",
        url: "https://github.com/Neo23x0/signature-base/blob/e737ebd96c27a52ee99485d4d3e02e9c256d1d3a/yara/apt_pulsesecure.yar",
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
        index: 13906usize,
        id: "7425624c1c60c4dd",
        pattern: "while[\\x09\\x20]{0,32}\\(<\\w{1,64}>\\)[\\x09\\x20]{0,32}\\{\\s{1,256}\\$\\w{1,64}[\\x09\\x20]{0,32}\\.=[\\x09\\x20]{0,32}\\$_;\\s{0,256}\\}",
        engine: "YARA regex",
        url: "https://github.com/Neo23x0/signature-base/blob/e737ebd96c27a52ee99485d4d3e02e9c256d1d3a/yara/apt_pulsesecure.yar",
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
        index: 13730usize,
        id: "88b561fca9929b80",
        pattern: "self\\.__shell[\\x09\\x20]{0,32}=[\\x09\\x20]{0,32}[\\x22\\x27]cmd.exe[\\x09\\x20]{1,32}\\/q[\\x09\\x20]{1,32}\\/K [\\x22\\x27]",
        engine: "YARA regex",
        url: "https://github.com/Neo23x0/signature-base/blob/e737ebd96c27a52ee99485d4d3e02e9c256d1d3a/yara/gen_fireeye_redteam_tools.yar",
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
        index: 4497usize,
        id: "b3168dc55bd07a20",
        pattern: "=[\\x09\\x20]{0,32}str\\(int\\(time\\.time\\(\\)\\)[\\x09\\x20]{0,32}-[\\x09\\x20]{0,32}random\\.randint\\(\\d{1,10}[\\x09\\x20]{0,32},[\\x09\\x20]{0,32}\\d{1,10}\\)\\)[\\x09\\x20]{0,32}\\+[\\x09\\x20]{0,32}str\\(uuid\\.uuid4\\(\\)\\)\\.split\\([\\x22\\x27]\\-[\\x22\\x27]\\)\\[0\\]",
        engine: "YARA regex",
        url: "https://github.com/Neo23x0/signature-base/blob/e737ebd96c27a52ee99485d4d3e02e9c256d1d3a/yara/gen_fireeye_redteam_tools.yar",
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
        index: 13746usize,
        id: "ebfe5dccad49fe1a",
        pattern: "socket[\\x09\\x20]{0,32}\\(SERVER[\\x09\\x20]{0,32},[\\x09\\x20]{0,32}PF_UNIX[\\x09\\x20]{0,32},[\\x09\\x20]{0,32}SOCK_STREAM[\\x09\\x20]{0,32},[\\x09\\x20]{0,32}0[\\x09\\x20]{0,32}\\)[\\x09\\x20]{0,32};\\s{0,128}unlink",
        engine: "YARA regex",
        url: "https://github.com/Neo23x0/signature-base/blob/e737ebd96c27a52ee99485d4d3e02e9c256d1d3a/yara/apt_pulsesecure.yar",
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
        index: 7510usize,
        id: "19e8ba402bb7409c",
        pattern: "\\\\Release\\\\[a-z]{0,8}katz.pdb",
        engine: "YARA regex",
        url: "https://github.com/Neo23x0/signature-base/blob/e737ebd96c27a52ee99485d4d3e02e9c256d1d3a/yara/thor-hacktools.yar",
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
        index: 7509usize,
        id: "4207d8cdeb17fe5a",
        pattern: "\\\\Debug\\\\[a-z]{0,8}katz.pdb",
        engine: "YARA regex",
        url: "https://github.com/Neo23x0/signature-base/blob/e737ebd96c27a52ee99485d4d3e02e9c256d1d3a/yara/thor-hacktools.yar",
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
        index: 5246usize,
        id: "2a43c56ace773cbf",
        pattern: "Windows Phone .{0,200}(Edge)/(\\d+)\\.(\\d+)",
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
        index: 13756usize,
        id: "cebabcec6ff7ff86",
        pattern: "spinstall[\\w]?[\\._]aspx",
        engine: "YARA regex",
        url: "https://github.com/Neo23x0/signature-base/blob/e737ebd96c27a52ee99485d4d3e02e9c256d1d3a/yara/expl_sharepoint_jul25.yar",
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
        index: 4628usize,
        id: "386db2c18d0da773",
        pattern: "App_Web_spinstall\\d{0,1}.aspx",
        engine: "YARA regex",
        url: "https://github.com/Neo23x0/signature-base/blob/e737ebd96c27a52ee99485d4d3e02e9c256d1d3a/yara/expl_sharepoint_jul25.yar",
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
        index: 4688usize,
        id: "19bb4cf6b832db10",
        pattern: "CFNetwork/.{0,100} Darwin/24\\.([0-5])\\.\\d+",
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
        index: 4687usize,
        id: "c44d3fd71c806ce1",
        pattern: "CFNetwork/.{0,100} Darwin/23\\.([0-5])\\.\\d+",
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
        index: 4686usize,
        id: "f3d415a12b4c3242",
        pattern: "CFNetwork/.{0,100} Darwin/22\\.([0-5])\\.\\d+",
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
        index: 6819usize,
        id: "204753b930913895",
        pattern: "\\/Author.?\\(([a-zA-Z0-9]{200,})",
        engine: "YARA regex",
        url: "https://github.com/Yara-Rules/rules/blob/0f93570194a80d2f2032869055808b0ddcdfb360/maldocs/Maldoc_PDF.yar",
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
        index: 6821usize,
        id: "20ccd0e6f684d7f1",
        pattern: "\\/Creator.?\\(([a-zA-Z0-9]{300,})",
        engine: "YARA regex",
        url: "https://github.com/Yara-Rules/rules/blob/0f93570194a80d2f2032869055808b0ddcdfb360/maldocs/Maldoc_PDF.yar",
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
        index: 6835usize,
        id: "827fd02a829456c6",
        pattern: "\\/Producer.?\\(([a-zA-Z0-9]{200,})",
        engine: "YARA regex",
        url: "https://github.com/Yara-Rules/rules/blob/0f93570194a80d2f2032869055808b0ddcdfb360/maldocs/Maldoc_PDF.yar",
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
        index: 6831usize,
        id: "c1853df7e02cfecc",
        pattern: "\\/Keywords.?\\(([a-zA-Z0-9]{200,})",
        engine: "YARA regex",
        url: "https://github.com/Yara-Rules/rules/blob/0f93570194a80d2f2032869055808b0ddcdfb360/maldocs/Maldoc_PDF.yar",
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
        index: 6839usize,
        id: "cecc47a26c84ddfa",
        pattern: "\\/Title.?\\(([a-zA-Z0-9]{200,})",
        engine: "YARA regex",
        url: "https://github.com/Yara-Rules/rules/blob/0f93570194a80d2f2032869055808b0ddcdfb360/maldocs/Maldoc_PDF.yar",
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
        index: 6820usize,
        id: "ee65d5e0670cd41f",
        pattern: "\\/CreationDate.?\\(([a-zA-Z0-9]{200,})",
        engine: "YARA regex",
        url: "https://github.com/Yara-Rules/rules/blob/0f93570194a80d2f2032869055808b0ddcdfb360/maldocs/Maldoc_PDF.yar",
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
        index: 4680usize,
        id: "4b41aa7ddf4c3a4c",
        pattern: "CFNetwork/.{0,100} Darwin/(22)\\.\\d+",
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
        index: 4713usize,
        id: "625a84303f164b6b",
        pattern: "CFNetwork/7.{0,100} Darwin/(15)\\.\\d+",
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
        index: 4712usize,
        id: "70fef237ede5ce10",
        pattern: "CFNetwork/7.{0,100} Darwin/(14)\\.\\d+",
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
        index: 4729usize,
        id: "76765e8c1a3c6c52",
        pattern: "CFNetwork/9.{0,100} Darwin/(18)\\.\\d+",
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
        index: 4679usize,
        id: "77b15452cd12e769",
        pattern: "CFNetwork/.{0,100} Darwin/(21)\\.\\d+",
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
        index: 4678usize,
        id: "84ecc36541f7f9a6",
        pattern: "CFNetwork/.{0,100} Darwin/(20)\\.\\d+",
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
        index: 4683usize,
        id: "93a9faeecfc0af1f",
        pattern: "CFNetwork/.{0,100} Darwin/(9)\\.\\d+",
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
    fn setup_native_47df8b6037d30615(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_47DF8B6037D30615,
        GROUP_NAME,
        "count_pcre_syswrite_fd_x09_x20_47df8b6037d30615"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_47df8b6037d30615)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_47df8b6037d30615)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_47df8b6037d30615)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_47df8b6037d30615)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_47df8b6037d30615)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_47df8b6037d30615)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_47df8b6037d30615)]
    #[bench::zero_run(args = (7usize), setup = setup_native_47df8b6037d30615)]
    #[bench::space_run(args = (8usize), setup = setup_native_47df8b6037d30615)]
    #[bench::newline_run(args = (9usize), setup = setup_native_47df8b6037d30615)]
    #[bench::alternating(args = (10usize), setup = setup_native_47df8b6037d30615)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_47df8b6037d30615)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_47df8b6037d30615)]
    fn native_47df8b6037d30615(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_47df8b6037d30615"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6e4891a6c02345ab(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6E4891A6C02345AB,
        GROUP_NAME,
        "count_rust_syswrite_fd_x09_x20_6e4891a6c02345ab"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6e4891a6c02345ab)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6e4891a6c02345ab)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6e4891a6c02345ab)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6e4891a6c02345ab)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6e4891a6c02345ab)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6e4891a6c02345ab)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6e4891a6c02345ab)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6e4891a6c02345ab)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6e4891a6c02345ab)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6e4891a6c02345ab)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6e4891a6c02345ab)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6e4891a6c02345ab)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6e4891a6c02345ab)]
    fn rust_6e4891a6c02345ab(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6e4891a6c02345ab"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6e4891a6c02345ab(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6E4891A6C02345AB,
        GROUP_NAME,
        "count_rust_syswrite_fd_x09_x20_6e4891a6c02345ab"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6e4891a6c02345ab)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6e4891a6c02345ab)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6e4891a6c02345ab)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6e4891a6c02345ab)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6e4891a6c02345ab)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6e4891a6c02345ab)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6e4891a6c02345ab)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6e4891a6c02345ab)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6e4891a6c02345ab)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6e4891a6c02345ab)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6e4891a6c02345ab)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6e4891a6c02345ab)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6e4891a6c02345ab)]
    fn reference_6e4891a6c02345ab(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6e4891a6c02345ab"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_34b0218744743b8b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_34B0218744743B8B,
        GROUP_NAME,
        "count_rust_open_fd_x09_x20_34b0218744743b8b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_34b0218744743b8b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_34b0218744743b8b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_34b0218744743b8b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_34b0218744743b8b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_34b0218744743b8b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_34b0218744743b8b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_34b0218744743b8b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_34b0218744743b8b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_34b0218744743b8b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_34b0218744743b8b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_34b0218744743b8b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_34b0218744743b8b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_34b0218744743b8b)]
    fn rust_34b0218744743b8b(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_34b0218744743b8b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_34b0218744743b8b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_34B0218744743B8B,
        GROUP_NAME,
        "count_rust_open_fd_x09_x20_34b0218744743b8b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_34b0218744743b8b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_34b0218744743b8b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_34b0218744743b8b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_34b0218744743b8b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_34b0218744743b8b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_34b0218744743b8b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_34b0218744743b8b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_34b0218744743b8b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_34b0218744743b8b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_34b0218744743b8b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_34b0218744743b8b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_34b0218744743b8b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_34b0218744743b8b)]
    fn reference_34b0218744743b8b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_34b0218744743b8b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_32cc7dae461d6f61(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_32CC7DAE461D6F61,
        GROUP_NAME,
        "count_rust_if_x09_x20_0_32cc7dae461d6f61"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_32cc7dae461d6f61)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_32cc7dae461d6f61)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_32cc7dae461d6f61)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_32cc7dae461d6f61)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_32cc7dae461d6f61)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_32cc7dae461d6f61)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_32cc7dae461d6f61)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_32cc7dae461d6f61)]
    #[bench::space_run(args = (8usize), setup = setup_rust_32cc7dae461d6f61)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_32cc7dae461d6f61)]
    #[bench::alternating(args = (10usize), setup = setup_rust_32cc7dae461d6f61)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_32cc7dae461d6f61)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_32cc7dae461d6f61)]
    fn rust_32cc7dae461d6f61(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_32cc7dae461d6f61"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_32cc7dae461d6f61(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_32CC7DAE461D6F61,
        GROUP_NAME,
        "count_rust_if_x09_x20_0_32cc7dae461d6f61"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_32cc7dae461d6f61)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_32cc7dae461d6f61)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_32cc7dae461d6f61)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_32cc7dae461d6f61)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_32cc7dae461d6f61)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_32cc7dae461d6f61)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_32cc7dae461d6f61)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_32cc7dae461d6f61)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_32cc7dae461d6f61)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_32cc7dae461d6f61)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_32cc7dae461d6f61)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_32cc7dae461d6f61)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_32cc7dae461d6f61)]
    fn reference_32cc7dae461d6f61(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_32cc7dae461d6f61"
        );
        std::hint::black_box(result)
    }
    fn setup_native_580ace94ccf7ae67(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_580ACE94CCF7AE67,
        GROUP_NAME,
        "count_pcre_if_x09_x20_0_580ace94ccf7ae67"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_580ace94ccf7ae67)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_580ace94ccf7ae67)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_580ace94ccf7ae67)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_580ace94ccf7ae67)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_580ace94ccf7ae67)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_580ace94ccf7ae67)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_580ace94ccf7ae67)]
    #[bench::zero_run(args = (7usize), setup = setup_native_580ace94ccf7ae67)]
    #[bench::space_run(args = (8usize), setup = setup_native_580ace94ccf7ae67)]
    #[bench::newline_run(args = (9usize), setup = setup_native_580ace94ccf7ae67)]
    #[bench::alternating(args = (10usize), setup = setup_native_580ace94ccf7ae67)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_580ace94ccf7ae67)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_580ace94ccf7ae67)]
    fn native_580ace94ccf7ae67(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_580ace94ccf7ae67"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2a48e2bf1bcaa3f5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2A48E2BF1BCAA3F5,
        GROUP_NAME,
        "count_rust_if_x09_x20_0_2a48e2bf1bcaa3f5"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2a48e2bf1bcaa3f5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2a48e2bf1bcaa3f5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2a48e2bf1bcaa3f5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2a48e2bf1bcaa3f5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2a48e2bf1bcaa3f5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2a48e2bf1bcaa3f5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2a48e2bf1bcaa3f5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2a48e2bf1bcaa3f5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2a48e2bf1bcaa3f5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2a48e2bf1bcaa3f5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2a48e2bf1bcaa3f5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2a48e2bf1bcaa3f5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2a48e2bf1bcaa3f5)]
    fn rust_2a48e2bf1bcaa3f5(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2a48e2bf1bcaa3f5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2a48e2bf1bcaa3f5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2A48E2BF1BCAA3F5,
        GROUP_NAME,
        "count_rust_if_x09_x20_0_2a48e2bf1bcaa3f5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2a48e2bf1bcaa3f5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2a48e2bf1bcaa3f5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2a48e2bf1bcaa3f5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2a48e2bf1bcaa3f5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2a48e2bf1bcaa3f5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2a48e2bf1bcaa3f5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2a48e2bf1bcaa3f5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2a48e2bf1bcaa3f5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2a48e2bf1bcaa3f5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2a48e2bf1bcaa3f5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2a48e2bf1bcaa3f5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2a48e2bf1bcaa3f5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2a48e2bf1bcaa3f5)]
    fn reference_2a48e2bf1bcaa3f5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2a48e2bf1bcaa3f5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7b50b1be766583c2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7B50B1BE766583C2,
        GROUP_NAME,
        "count_rust_open_x09_x20_0_7b50b1be766583c2"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7b50b1be766583c2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7b50b1be766583c2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7b50b1be766583c2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7b50b1be766583c2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7b50b1be766583c2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7b50b1be766583c2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7b50b1be766583c2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7b50b1be766583c2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7b50b1be766583c2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7b50b1be766583c2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7b50b1be766583c2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7b50b1be766583c2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7b50b1be766583c2)]
    fn rust_7b50b1be766583c2(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7b50b1be766583c2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7b50b1be766583c2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7B50B1BE766583C2,
        GROUP_NAME,
        "count_rust_open_x09_x20_0_7b50b1be766583c2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7b50b1be766583c2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7b50b1be766583c2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7b50b1be766583c2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7b50b1be766583c2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7b50b1be766583c2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7b50b1be766583c2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7b50b1be766583c2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7b50b1be766583c2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7b50b1be766583c2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7b50b1be766583c2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7b50b1be766583c2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7b50b1be766583c2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7b50b1be766583c2)]
    fn reference_7b50b1be766583c2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7b50b1be766583c2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7425624c1c60c4dd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7425624C1C60C4DD,
        GROUP_NAME,
        "count_rust_while_x09_x20_0_7425624c1c60c4dd"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7425624c1c60c4dd)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7425624c1c60c4dd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7425624c1c60c4dd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7425624c1c60c4dd)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7425624c1c60c4dd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7425624c1c60c4dd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7425624c1c60c4dd)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7425624c1c60c4dd)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7425624c1c60c4dd)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7425624c1c60c4dd)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7425624c1c60c4dd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7425624c1c60c4dd)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7425624c1c60c4dd)]
    fn rust_7425624c1c60c4dd(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7425624c1c60c4dd"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7425624c1c60c4dd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7425624C1C60C4DD,
        GROUP_NAME,
        "count_rust_while_x09_x20_0_7425624c1c60c4dd"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7425624c1c60c4dd)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7425624c1c60c4dd)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7425624c1c60c4dd)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7425624c1c60c4dd)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7425624c1c60c4dd)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7425624c1c60c4dd)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7425624c1c60c4dd)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7425624c1c60c4dd)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7425624c1c60c4dd)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7425624c1c60c4dd)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7425624c1c60c4dd)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7425624c1c60c4dd)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7425624c1c60c4dd)]
    fn reference_7425624c1c60c4dd(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7425624c1c60c4dd"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_88b561fca9929b80(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_88B561FCA9929B80,
        GROUP_NAME,
        "count_rust_self_shell_x09_x20_88b561fca9929b80"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_88b561fca9929b80)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_88b561fca9929b80)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_88b561fca9929b80)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_88b561fca9929b80)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_88b561fca9929b80)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_88b561fca9929b80)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_88b561fca9929b80)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_88b561fca9929b80)]
    #[bench::space_run(args = (8usize), setup = setup_rust_88b561fca9929b80)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_88b561fca9929b80)]
    #[bench::alternating(args = (10usize), setup = setup_rust_88b561fca9929b80)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_88b561fca9929b80)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_88b561fca9929b80)]
    fn rust_88b561fca9929b80(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_88b561fca9929b80"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_88b561fca9929b80(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_88B561FCA9929B80,
        GROUP_NAME,
        "count_rust_self_shell_x09_x20_88b561fca9929b80"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_88b561fca9929b80)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_88b561fca9929b80)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_88b561fca9929b80)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_88b561fca9929b80)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_88b561fca9929b80)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_88b561fca9929b80)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_88b561fca9929b80)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_88b561fca9929b80)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_88b561fca9929b80)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_88b561fca9929b80)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_88b561fca9929b80)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_88b561fca9929b80)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_88b561fca9929b80)]
    fn reference_88b561fca9929b80(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_88b561fca9929b80"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b3168dc55bd07a20(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B3168DC55BD07A20,
        GROUP_NAME,
        "count_rust_x09_x20_0_32_b3168dc55bd07a20"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b3168dc55bd07a20)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b3168dc55bd07a20)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b3168dc55bd07a20)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b3168dc55bd07a20)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b3168dc55bd07a20)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b3168dc55bd07a20)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b3168dc55bd07a20)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b3168dc55bd07a20)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b3168dc55bd07a20)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b3168dc55bd07a20)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b3168dc55bd07a20)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b3168dc55bd07a20)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b3168dc55bd07a20)]
    fn rust_b3168dc55bd07a20(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b3168dc55bd07a20"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b3168dc55bd07a20(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B3168DC55BD07A20,
        GROUP_NAME,
        "count_rust_x09_x20_0_32_b3168dc55bd07a20"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b3168dc55bd07a20)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b3168dc55bd07a20)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b3168dc55bd07a20)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b3168dc55bd07a20)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b3168dc55bd07a20)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b3168dc55bd07a20)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b3168dc55bd07a20)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b3168dc55bd07a20)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b3168dc55bd07a20)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b3168dc55bd07a20)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b3168dc55bd07a20)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b3168dc55bd07a20)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b3168dc55bd07a20)]
    fn reference_b3168dc55bd07a20(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b3168dc55bd07a20"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ebfe5dccad49fe1a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_EBFE5DCCAD49FE1A,
        GROUP_NAME,
        "count_rust_socket_x09_x20_0_ebfe5dccad49fe1a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ebfe5dccad49fe1a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ebfe5dccad49fe1a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ebfe5dccad49fe1a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ebfe5dccad49fe1a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ebfe5dccad49fe1a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ebfe5dccad49fe1a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ebfe5dccad49fe1a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ebfe5dccad49fe1a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ebfe5dccad49fe1a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ebfe5dccad49fe1a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ebfe5dccad49fe1a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ebfe5dccad49fe1a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ebfe5dccad49fe1a)]
    fn rust_ebfe5dccad49fe1a(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ebfe5dccad49fe1a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ebfe5dccad49fe1a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_EBFE5DCCAD49FE1A,
        GROUP_NAME,
        "count_rust_socket_x09_x20_0_ebfe5dccad49fe1a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ebfe5dccad49fe1a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ebfe5dccad49fe1a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ebfe5dccad49fe1a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ebfe5dccad49fe1a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ebfe5dccad49fe1a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ebfe5dccad49fe1a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ebfe5dccad49fe1a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ebfe5dccad49fe1a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ebfe5dccad49fe1a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ebfe5dccad49fe1a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ebfe5dccad49fe1a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ebfe5dccad49fe1a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ebfe5dccad49fe1a)]
    fn reference_ebfe5dccad49fe1a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ebfe5dccad49fe1a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_19e8ba402bb7409c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_19E8BA402BB7409C,
        GROUP_NAME,
        "count_rust_release_a_z_0_19e8ba402bb7409c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_19e8ba402bb7409c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_19e8ba402bb7409c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_19e8ba402bb7409c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_19e8ba402bb7409c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_19e8ba402bb7409c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_19e8ba402bb7409c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_19e8ba402bb7409c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_19e8ba402bb7409c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_19e8ba402bb7409c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_19e8ba402bb7409c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_19e8ba402bb7409c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_19e8ba402bb7409c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_19e8ba402bb7409c)]
    fn rust_19e8ba402bb7409c(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_19e8ba402bb7409c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_19e8ba402bb7409c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_19E8BA402BB7409C,
        GROUP_NAME,
        "count_rust_release_a_z_0_19e8ba402bb7409c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_19e8ba402bb7409c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_19e8ba402bb7409c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_19e8ba402bb7409c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_19e8ba402bb7409c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_19e8ba402bb7409c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_19e8ba402bb7409c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_19e8ba402bb7409c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_19e8ba402bb7409c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_19e8ba402bb7409c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_19e8ba402bb7409c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_19e8ba402bb7409c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_19e8ba402bb7409c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_19e8ba402bb7409c)]
    fn reference_19e8ba402bb7409c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_19e8ba402bb7409c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4207d8cdeb17fe5a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4207D8CDEB17FE5A,
        GROUP_NAME,
        "count_rust_debug_a_z_0_4207d8cdeb17fe5a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4207d8cdeb17fe5a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4207d8cdeb17fe5a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4207d8cdeb17fe5a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4207d8cdeb17fe5a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4207d8cdeb17fe5a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4207d8cdeb17fe5a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4207d8cdeb17fe5a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4207d8cdeb17fe5a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4207d8cdeb17fe5a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4207d8cdeb17fe5a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4207d8cdeb17fe5a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4207d8cdeb17fe5a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4207d8cdeb17fe5a)]
    fn rust_4207d8cdeb17fe5a(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4207d8cdeb17fe5a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4207d8cdeb17fe5a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4207D8CDEB17FE5A,
        GROUP_NAME,
        "count_rust_debug_a_z_0_4207d8cdeb17fe5a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4207d8cdeb17fe5a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4207d8cdeb17fe5a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4207d8cdeb17fe5a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4207d8cdeb17fe5a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4207d8cdeb17fe5a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4207d8cdeb17fe5a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4207d8cdeb17fe5a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4207d8cdeb17fe5a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4207d8cdeb17fe5a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4207d8cdeb17fe5a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4207d8cdeb17fe5a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4207d8cdeb17fe5a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4207d8cdeb17fe5a)]
    fn reference_4207d8cdeb17fe5a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4207d8cdeb17fe5a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_2a43c56ace773cbf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_2A43C56ACE773CBF,
        GROUP_NAME,
        "count_pcre_windows_phone_0_200_2a43c56ace773cbf"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_2a43c56ace773cbf)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_2a43c56ace773cbf)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_2a43c56ace773cbf)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_2a43c56ace773cbf)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_2a43c56ace773cbf)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_2a43c56ace773cbf)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_2a43c56ace773cbf)]
    #[bench::zero_run(args = (7usize), setup = setup_native_2a43c56ace773cbf)]
    #[bench::space_run(args = (8usize), setup = setup_native_2a43c56ace773cbf)]
    #[bench::newline_run(args = (9usize), setup = setup_native_2a43c56ace773cbf)]
    #[bench::alternating(args = (10usize), setup = setup_native_2a43c56ace773cbf)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_2a43c56ace773cbf)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_2a43c56ace773cbf)]
    fn native_2a43c56ace773cbf(input: support::Input) -> usize {
        let result = native_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_2a43c56ace773cbf"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2a43c56ace773cbf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2A43C56ACE773CBF,
        GROUP_NAME,
        "count_rust_windows_phone_0_200_2a43c56ace773cbf"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2a43c56ace773cbf)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2a43c56ace773cbf)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2a43c56ace773cbf)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2a43c56ace773cbf)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2a43c56ace773cbf)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2a43c56ace773cbf)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2a43c56ace773cbf)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2a43c56ace773cbf)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2a43c56ace773cbf)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2a43c56ace773cbf)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2a43c56ace773cbf)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2a43c56ace773cbf)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2a43c56ace773cbf)]
    fn rust_2a43c56ace773cbf(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2a43c56ace773cbf"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2a43c56ace773cbf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2A43C56ACE773CBF,
        GROUP_NAME,
        "count_rust_windows_phone_0_200_2a43c56ace773cbf"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2a43c56ace773cbf)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2a43c56ace773cbf)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2a43c56ace773cbf)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2a43c56ace773cbf)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2a43c56ace773cbf)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2a43c56ace773cbf)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2a43c56ace773cbf)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2a43c56ace773cbf)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2a43c56ace773cbf)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2a43c56ace773cbf)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2a43c56ace773cbf)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2a43c56ace773cbf)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2a43c56ace773cbf)]
    fn reference_2a43c56ace773cbf(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2a43c56ace773cbf"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_cebabcec6ff7ff86(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_CEBABCEC6FF7FF86,
        GROUP_NAME,
        "count_rust_spinstall_w_aspx_cebabcec6ff7ff86"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_cebabcec6ff7ff86)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_cebabcec6ff7ff86)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_cebabcec6ff7ff86)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_cebabcec6ff7ff86)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_cebabcec6ff7ff86)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_cebabcec6ff7ff86)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_cebabcec6ff7ff86)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_cebabcec6ff7ff86)]
    #[bench::space_run(args = (8usize), setup = setup_rust_cebabcec6ff7ff86)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_cebabcec6ff7ff86)]
    #[bench::alternating(args = (10usize), setup = setup_rust_cebabcec6ff7ff86)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_cebabcec6ff7ff86)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_cebabcec6ff7ff86)]
    fn rust_cebabcec6ff7ff86(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_cebabcec6ff7ff86"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_cebabcec6ff7ff86(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CEBABCEC6FF7FF86,
        GROUP_NAME,
        "count_rust_spinstall_w_aspx_cebabcec6ff7ff86"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_cebabcec6ff7ff86)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_cebabcec6ff7ff86)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_cebabcec6ff7ff86)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_cebabcec6ff7ff86)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_cebabcec6ff7ff86)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_cebabcec6ff7ff86)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_cebabcec6ff7ff86)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_cebabcec6ff7ff86)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_cebabcec6ff7ff86)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_cebabcec6ff7ff86)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_cebabcec6ff7ff86)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_cebabcec6ff7ff86)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_cebabcec6ff7ff86)]
    fn reference_cebabcec6ff7ff86(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_cebabcec6ff7ff86"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_386db2c18d0da773(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_386DB2C18D0DA773,
        GROUP_NAME,
        "count_rust_app_web_spinstall_d_386db2c18d0da773"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_386db2c18d0da773)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_386db2c18d0da773)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_386db2c18d0da773)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_386db2c18d0da773)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_386db2c18d0da773)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_386db2c18d0da773)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_386db2c18d0da773)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_386db2c18d0da773)]
    #[bench::space_run(args = (8usize), setup = setup_rust_386db2c18d0da773)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_386db2c18d0da773)]
    #[bench::alternating(args = (10usize), setup = setup_rust_386db2c18d0da773)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_386db2c18d0da773)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_386db2c18d0da773)]
    fn rust_386db2c18d0da773(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_386db2c18d0da773"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_386db2c18d0da773(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_386DB2C18D0DA773,
        GROUP_NAME,
        "count_rust_app_web_spinstall_d_386db2c18d0da773"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_386db2c18d0da773)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_386db2c18d0da773)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_386db2c18d0da773)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_386db2c18d0da773)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_386db2c18d0da773)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_386db2c18d0da773)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_386db2c18d0da773)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_386db2c18d0da773)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_386db2c18d0da773)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_386db2c18d0da773)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_386db2c18d0da773)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_386db2c18d0da773)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_386db2c18d0da773)]
    fn reference_386db2c18d0da773(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_386db2c18d0da773"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_19bb4cf6b832db10(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_19BB4CF6B832DB10,
        GROUP_NAME,
        "count_rust_cfnetwork_0_100_darwin_19bb4cf6b832db10"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_19bb4cf6b832db10)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_19bb4cf6b832db10)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_19bb4cf6b832db10)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_19bb4cf6b832db10)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_19bb4cf6b832db10)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_19bb4cf6b832db10)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_19bb4cf6b832db10)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_19bb4cf6b832db10)]
    #[bench::space_run(args = (8usize), setup = setup_rust_19bb4cf6b832db10)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_19bb4cf6b832db10)]
    #[bench::alternating(args = (10usize), setup = setup_rust_19bb4cf6b832db10)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_19bb4cf6b832db10)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_19bb4cf6b832db10)]
    fn rust_19bb4cf6b832db10(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_19bb4cf6b832db10"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_19bb4cf6b832db10(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_19BB4CF6B832DB10,
        GROUP_NAME,
        "count_rust_cfnetwork_0_100_darwin_19bb4cf6b832db10"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_19bb4cf6b832db10)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_19bb4cf6b832db10)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_19bb4cf6b832db10)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_19bb4cf6b832db10)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_19bb4cf6b832db10)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_19bb4cf6b832db10)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_19bb4cf6b832db10)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_19bb4cf6b832db10)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_19bb4cf6b832db10)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_19bb4cf6b832db10)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_19bb4cf6b832db10)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_19bb4cf6b832db10)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_19bb4cf6b832db10)]
    fn reference_19bb4cf6b832db10(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_19bb4cf6b832db10"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c44d3fd71c806ce1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C44D3FD71C806CE1,
        GROUP_NAME,
        "count_rust_cfnetwork_0_100_darwin_c44d3fd71c806ce1"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c44d3fd71c806ce1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c44d3fd71c806ce1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c44d3fd71c806ce1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c44d3fd71c806ce1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c44d3fd71c806ce1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c44d3fd71c806ce1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c44d3fd71c806ce1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c44d3fd71c806ce1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c44d3fd71c806ce1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c44d3fd71c806ce1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c44d3fd71c806ce1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c44d3fd71c806ce1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c44d3fd71c806ce1)]
    fn rust_c44d3fd71c806ce1(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c44d3fd71c806ce1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c44d3fd71c806ce1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C44D3FD71C806CE1,
        GROUP_NAME,
        "count_rust_cfnetwork_0_100_darwin_c44d3fd71c806ce1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c44d3fd71c806ce1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c44d3fd71c806ce1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c44d3fd71c806ce1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c44d3fd71c806ce1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c44d3fd71c806ce1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c44d3fd71c806ce1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c44d3fd71c806ce1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c44d3fd71c806ce1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c44d3fd71c806ce1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c44d3fd71c806ce1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c44d3fd71c806ce1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c44d3fd71c806ce1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c44d3fd71c806ce1)]
    fn reference_c44d3fd71c806ce1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c44d3fd71c806ce1"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f3d415a12b4c3242(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F3D415A12B4C3242,
        GROUP_NAME,
        "count_rust_cfnetwork_0_100_darwin_f3d415a12b4c3242"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f3d415a12b4c3242)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f3d415a12b4c3242)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f3d415a12b4c3242)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f3d415a12b4c3242)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f3d415a12b4c3242)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f3d415a12b4c3242)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f3d415a12b4c3242)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f3d415a12b4c3242)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f3d415a12b4c3242)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f3d415a12b4c3242)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f3d415a12b4c3242)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f3d415a12b4c3242)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f3d415a12b4c3242)]
    fn rust_f3d415a12b4c3242(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f3d415a12b4c3242"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f3d415a12b4c3242(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F3D415A12B4C3242,
        GROUP_NAME,
        "count_rust_cfnetwork_0_100_darwin_f3d415a12b4c3242"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f3d415a12b4c3242)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f3d415a12b4c3242)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f3d415a12b4c3242)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f3d415a12b4c3242)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f3d415a12b4c3242)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f3d415a12b4c3242)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f3d415a12b4c3242)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f3d415a12b4c3242)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f3d415a12b4c3242)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f3d415a12b4c3242)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f3d415a12b4c3242)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f3d415a12b4c3242)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f3d415a12b4c3242)]
    fn reference_f3d415a12b4c3242(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f3d415a12b4c3242"
        );
        std::hint::black_box(result)
    }
    fn setup_native_204753b930913895(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_204753B930913895,
        GROUP_NAME,
        "count_pcre_author_a_za_z0_204753b930913895"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_204753b930913895)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_204753b930913895)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_204753b930913895)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_204753b930913895)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_204753b930913895)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_204753b930913895)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_204753b930913895)]
    #[bench::zero_run(args = (7usize), setup = setup_native_204753b930913895)]
    #[bench::space_run(args = (8usize), setup = setup_native_204753b930913895)]
    #[bench::newline_run(args = (9usize), setup = setup_native_204753b930913895)]
    #[bench::alternating(args = (10usize), setup = setup_native_204753b930913895)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_204753b930913895)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_204753b930913895)]
    fn native_204753b930913895(input: support::Input) -> usize {
        let result = native_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_204753b930913895"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_204753b930913895(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_204753B930913895,
        GROUP_NAME,
        "count_rust_author_a_za_z0_204753b930913895"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_204753b930913895)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_204753b930913895)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_204753b930913895)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_204753b930913895)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_204753b930913895)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_204753b930913895)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_204753b930913895)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_204753b930913895)]
    #[bench::space_run(args = (8usize), setup = setup_rust_204753b930913895)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_204753b930913895)]
    #[bench::alternating(args = (10usize), setup = setup_rust_204753b930913895)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_204753b930913895)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_204753b930913895)]
    fn rust_204753b930913895(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_204753b930913895"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_204753b930913895(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_204753B930913895,
        GROUP_NAME,
        "count_rust_author_a_za_z0_204753b930913895"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_204753b930913895)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_204753b930913895)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_204753b930913895)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_204753b930913895)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_204753b930913895)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_204753b930913895)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_204753b930913895)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_204753b930913895)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_204753b930913895)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_204753b930913895)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_204753b930913895)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_204753b930913895)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_204753b930913895)]
    fn reference_204753b930913895(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_204753b930913895"
        );
        std::hint::black_box(result)
    }
    fn setup_native_20ccd0e6f684d7f1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_20CCD0E6F684D7F1,
        GROUP_NAME,
        "count_pcre_creator_a_za_z0_20ccd0e6f684d7f1"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_20ccd0e6f684d7f1)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_20ccd0e6f684d7f1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_20ccd0e6f684d7f1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_20ccd0e6f684d7f1)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_20ccd0e6f684d7f1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_20ccd0e6f684d7f1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_20ccd0e6f684d7f1)]
    #[bench::zero_run(args = (7usize), setup = setup_native_20ccd0e6f684d7f1)]
    #[bench::space_run(args = (8usize), setup = setup_native_20ccd0e6f684d7f1)]
    #[bench::newline_run(args = (9usize), setup = setup_native_20ccd0e6f684d7f1)]
    #[bench::alternating(args = (10usize), setup = setup_native_20ccd0e6f684d7f1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_20ccd0e6f684d7f1)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_20ccd0e6f684d7f1)]
    fn native_20ccd0e6f684d7f1(input: support::Input) -> usize {
        let result = native_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_20ccd0e6f684d7f1"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_20ccd0e6f684d7f1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_20CCD0E6F684D7F1,
        GROUP_NAME,
        "count_rust_creator_a_za_z0_20ccd0e6f684d7f1"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_20ccd0e6f684d7f1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_20ccd0e6f684d7f1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_20ccd0e6f684d7f1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_20ccd0e6f684d7f1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_20ccd0e6f684d7f1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_20ccd0e6f684d7f1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_20ccd0e6f684d7f1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_20ccd0e6f684d7f1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_20ccd0e6f684d7f1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_20ccd0e6f684d7f1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_20ccd0e6f684d7f1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_20ccd0e6f684d7f1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_20ccd0e6f684d7f1)]
    fn rust_20ccd0e6f684d7f1(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_20ccd0e6f684d7f1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_20ccd0e6f684d7f1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_20CCD0E6F684D7F1,
        GROUP_NAME,
        "count_rust_creator_a_za_z0_20ccd0e6f684d7f1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_20ccd0e6f684d7f1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_20ccd0e6f684d7f1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_20ccd0e6f684d7f1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_20ccd0e6f684d7f1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_20ccd0e6f684d7f1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_20ccd0e6f684d7f1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_20ccd0e6f684d7f1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_20ccd0e6f684d7f1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_20ccd0e6f684d7f1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_20ccd0e6f684d7f1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_20ccd0e6f684d7f1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_20ccd0e6f684d7f1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_20ccd0e6f684d7f1)]
    fn reference_20ccd0e6f684d7f1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_20ccd0e6f684d7f1"
        );
        std::hint::black_box(result)
    }
    fn setup_native_827fd02a829456c6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_827FD02A829456C6,
        GROUP_NAME,
        "count_pcre_producer_a_za_z0_827fd02a829456c6"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_827fd02a829456c6)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_827fd02a829456c6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_827fd02a829456c6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_827fd02a829456c6)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_827fd02a829456c6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_827fd02a829456c6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_827fd02a829456c6)]
    #[bench::zero_run(args = (7usize), setup = setup_native_827fd02a829456c6)]
    #[bench::space_run(args = (8usize), setup = setup_native_827fd02a829456c6)]
    #[bench::newline_run(args = (9usize), setup = setup_native_827fd02a829456c6)]
    #[bench::alternating(args = (10usize), setup = setup_native_827fd02a829456c6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_827fd02a829456c6)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_827fd02a829456c6)]
    fn native_827fd02a829456c6(input: support::Input) -> usize {
        let result = native_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_827fd02a829456c6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_827fd02a829456c6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_827FD02A829456C6,
        GROUP_NAME,
        "count_rust_producer_a_za_z0_827fd02a829456c6"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_827fd02a829456c6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_827fd02a829456c6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_827fd02a829456c6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_827fd02a829456c6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_827fd02a829456c6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_827fd02a829456c6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_827fd02a829456c6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_827fd02a829456c6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_827fd02a829456c6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_827fd02a829456c6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_827fd02a829456c6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_827fd02a829456c6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_827fd02a829456c6)]
    fn rust_827fd02a829456c6(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_827fd02a829456c6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_827fd02a829456c6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_827FD02A829456C6,
        GROUP_NAME,
        "count_rust_producer_a_za_z0_827fd02a829456c6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_827fd02a829456c6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_827fd02a829456c6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_827fd02a829456c6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_827fd02a829456c6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_827fd02a829456c6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_827fd02a829456c6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_827fd02a829456c6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_827fd02a829456c6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_827fd02a829456c6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_827fd02a829456c6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_827fd02a829456c6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_827fd02a829456c6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_827fd02a829456c6)]
    fn reference_827fd02a829456c6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_827fd02a829456c6"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c1853df7e02cfecc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_C1853DF7E02CFECC,
        GROUP_NAME,
        "count_pcre_keywords_a_za_z0_c1853df7e02cfecc"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_c1853df7e02cfecc)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c1853df7e02cfecc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c1853df7e02cfecc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c1853df7e02cfecc)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c1853df7e02cfecc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c1853df7e02cfecc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c1853df7e02cfecc)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c1853df7e02cfecc)]
    #[bench::space_run(args = (8usize), setup = setup_native_c1853df7e02cfecc)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c1853df7e02cfecc)]
    #[bench::alternating(args = (10usize), setup = setup_native_c1853df7e02cfecc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c1853df7e02cfecc)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c1853df7e02cfecc)]
    fn native_c1853df7e02cfecc(input: support::Input) -> usize {
        let result = native_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c1853df7e02cfecc"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c1853df7e02cfecc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C1853DF7E02CFECC,
        GROUP_NAME,
        "count_rust_keywords_a_za_z0_c1853df7e02cfecc"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c1853df7e02cfecc)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c1853df7e02cfecc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c1853df7e02cfecc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c1853df7e02cfecc)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c1853df7e02cfecc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c1853df7e02cfecc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c1853df7e02cfecc)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c1853df7e02cfecc)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c1853df7e02cfecc)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c1853df7e02cfecc)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c1853df7e02cfecc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c1853df7e02cfecc)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c1853df7e02cfecc)]
    fn rust_c1853df7e02cfecc(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c1853df7e02cfecc"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c1853df7e02cfecc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C1853DF7E02CFECC,
        GROUP_NAME,
        "count_rust_keywords_a_za_z0_c1853df7e02cfecc"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c1853df7e02cfecc)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c1853df7e02cfecc)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c1853df7e02cfecc)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c1853df7e02cfecc)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c1853df7e02cfecc)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c1853df7e02cfecc)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c1853df7e02cfecc)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c1853df7e02cfecc)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c1853df7e02cfecc)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c1853df7e02cfecc)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c1853df7e02cfecc)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c1853df7e02cfecc)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c1853df7e02cfecc)]
    fn reference_c1853df7e02cfecc(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c1853df7e02cfecc"
        );
        std::hint::black_box(result)
    }
    fn setup_native_cecc47a26c84ddfa(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_CECC47A26C84DDFA,
        GROUP_NAME,
        "count_pcre_title_a_za_z0_cecc47a26c84ddfa"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_cecc47a26c84ddfa)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_cecc47a26c84ddfa)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_cecc47a26c84ddfa)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_cecc47a26c84ddfa)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_cecc47a26c84ddfa)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_cecc47a26c84ddfa)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_cecc47a26c84ddfa)]
    #[bench::zero_run(args = (7usize), setup = setup_native_cecc47a26c84ddfa)]
    #[bench::space_run(args = (8usize), setup = setup_native_cecc47a26c84ddfa)]
    #[bench::newline_run(args = (9usize), setup = setup_native_cecc47a26c84ddfa)]
    #[bench::alternating(args = (10usize), setup = setup_native_cecc47a26c84ddfa)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_cecc47a26c84ddfa)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_cecc47a26c84ddfa)]
    fn native_cecc47a26c84ddfa(input: support::Input) -> usize {
        let result = native_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_cecc47a26c84ddfa"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_cecc47a26c84ddfa(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_CECC47A26C84DDFA,
        GROUP_NAME,
        "count_rust_title_a_za_z0_cecc47a26c84ddfa"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_cecc47a26c84ddfa)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_cecc47a26c84ddfa)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_cecc47a26c84ddfa)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_cecc47a26c84ddfa)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_cecc47a26c84ddfa)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_cecc47a26c84ddfa)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_cecc47a26c84ddfa)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_cecc47a26c84ddfa)]
    #[bench::space_run(args = (8usize), setup = setup_rust_cecc47a26c84ddfa)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_cecc47a26c84ddfa)]
    #[bench::alternating(args = (10usize), setup = setup_rust_cecc47a26c84ddfa)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_cecc47a26c84ddfa)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_cecc47a26c84ddfa)]
    fn rust_cecc47a26c84ddfa(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_cecc47a26c84ddfa"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_cecc47a26c84ddfa(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CECC47A26C84DDFA,
        GROUP_NAME,
        "count_rust_title_a_za_z0_cecc47a26c84ddfa"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_cecc47a26c84ddfa)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_cecc47a26c84ddfa)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_cecc47a26c84ddfa)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_cecc47a26c84ddfa)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_cecc47a26c84ddfa)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_cecc47a26c84ddfa)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_cecc47a26c84ddfa)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_cecc47a26c84ddfa)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_cecc47a26c84ddfa)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_cecc47a26c84ddfa)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_cecc47a26c84ddfa)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_cecc47a26c84ddfa)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_cecc47a26c84ddfa)]
    fn reference_cecc47a26c84ddfa(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_cecc47a26c84ddfa"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ee65d5e0670cd41f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_EE65D5E0670CD41F,
        GROUP_NAME,
        "count_pcre_creationdate_a_za_z0_ee65d5e0670cd41f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ee65d5e0670cd41f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ee65d5e0670cd41f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ee65d5e0670cd41f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ee65d5e0670cd41f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ee65d5e0670cd41f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ee65d5e0670cd41f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ee65d5e0670cd41f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ee65d5e0670cd41f)]
    #[bench::space_run(args = (8usize), setup = setup_native_ee65d5e0670cd41f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ee65d5e0670cd41f)]
    #[bench::alternating(args = (10usize), setup = setup_native_ee65d5e0670cd41f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ee65d5e0670cd41f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ee65d5e0670cd41f)]
    fn native_ee65d5e0670cd41f(input: support::Input) -> usize {
        let result = native_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ee65d5e0670cd41f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ee65d5e0670cd41f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_EE65D5E0670CD41F,
        GROUP_NAME,
        "count_rust_creationdate_a_za_z0_ee65d5e0670cd41f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ee65d5e0670cd41f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ee65d5e0670cd41f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ee65d5e0670cd41f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ee65d5e0670cd41f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ee65d5e0670cd41f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ee65d5e0670cd41f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ee65d5e0670cd41f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ee65d5e0670cd41f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ee65d5e0670cd41f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ee65d5e0670cd41f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ee65d5e0670cd41f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ee65d5e0670cd41f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ee65d5e0670cd41f)]
    fn rust_ee65d5e0670cd41f(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ee65d5e0670cd41f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ee65d5e0670cd41f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_EE65D5E0670CD41F,
        GROUP_NAME,
        "count_rust_creationdate_a_za_z0_ee65d5e0670cd41f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ee65d5e0670cd41f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ee65d5e0670cd41f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ee65d5e0670cd41f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ee65d5e0670cd41f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ee65d5e0670cd41f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ee65d5e0670cd41f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ee65d5e0670cd41f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ee65d5e0670cd41f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ee65d5e0670cd41f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ee65d5e0670cd41f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ee65d5e0670cd41f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ee65d5e0670cd41f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ee65d5e0670cd41f)]
    fn reference_ee65d5e0670cd41f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ee65d5e0670cd41f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4b41aa7ddf4c3a4c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4B41AA7DDF4C3A4C,
        GROUP_NAME,
        "count_rust_cfnetwork_0_100_darwin_4b41aa7ddf4c3a4c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4b41aa7ddf4c3a4c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4b41aa7ddf4c3a4c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4b41aa7ddf4c3a4c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4b41aa7ddf4c3a4c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4b41aa7ddf4c3a4c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4b41aa7ddf4c3a4c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4b41aa7ddf4c3a4c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4b41aa7ddf4c3a4c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4b41aa7ddf4c3a4c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4b41aa7ddf4c3a4c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4b41aa7ddf4c3a4c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4b41aa7ddf4c3a4c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4b41aa7ddf4c3a4c)]
    fn rust_4b41aa7ddf4c3a4c(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4b41aa7ddf4c3a4c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4b41aa7ddf4c3a4c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4B41AA7DDF4C3A4C,
        GROUP_NAME,
        "count_rust_cfnetwork_0_100_darwin_4b41aa7ddf4c3a4c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4b41aa7ddf4c3a4c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4b41aa7ddf4c3a4c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4b41aa7ddf4c3a4c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4b41aa7ddf4c3a4c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4b41aa7ddf4c3a4c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4b41aa7ddf4c3a4c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4b41aa7ddf4c3a4c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4b41aa7ddf4c3a4c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4b41aa7ddf4c3a4c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4b41aa7ddf4c3a4c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4b41aa7ddf4c3a4c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4b41aa7ddf4c3a4c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4b41aa7ddf4c3a4c)]
    fn reference_4b41aa7ddf4c3a4c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4b41aa7ddf4c3a4c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_625a84303f164b6b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_625A84303F164B6B,
        GROUP_NAME,
        "count_rust_cfnetwork_7_0_100_625a84303f164b6b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_625a84303f164b6b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_625a84303f164b6b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_625a84303f164b6b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_625a84303f164b6b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_625a84303f164b6b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_625a84303f164b6b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_625a84303f164b6b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_625a84303f164b6b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_625a84303f164b6b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_625a84303f164b6b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_625a84303f164b6b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_625a84303f164b6b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_625a84303f164b6b)]
    fn rust_625a84303f164b6b(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_625a84303f164b6b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_625a84303f164b6b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_625A84303F164B6B,
        GROUP_NAME,
        "count_rust_cfnetwork_7_0_100_625a84303f164b6b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_625a84303f164b6b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_625a84303f164b6b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_625a84303f164b6b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_625a84303f164b6b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_625a84303f164b6b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_625a84303f164b6b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_625a84303f164b6b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_625a84303f164b6b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_625a84303f164b6b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_625a84303f164b6b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_625a84303f164b6b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_625a84303f164b6b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_625a84303f164b6b)]
    fn reference_625a84303f164b6b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_625a84303f164b6b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_70fef237ede5ce10(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_70FEF237EDE5CE10,
        GROUP_NAME,
        "count_rust_cfnetwork_7_0_100_70fef237ede5ce10"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_70fef237ede5ce10)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_70fef237ede5ce10)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_70fef237ede5ce10)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_70fef237ede5ce10)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_70fef237ede5ce10)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_70fef237ede5ce10)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_70fef237ede5ce10)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_70fef237ede5ce10)]
    #[bench::space_run(args = (8usize), setup = setup_rust_70fef237ede5ce10)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_70fef237ede5ce10)]
    #[bench::alternating(args = (10usize), setup = setup_rust_70fef237ede5ce10)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_70fef237ede5ce10)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_70fef237ede5ce10)]
    fn rust_70fef237ede5ce10(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_70fef237ede5ce10"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_70fef237ede5ce10(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_70FEF237EDE5CE10,
        GROUP_NAME,
        "count_rust_cfnetwork_7_0_100_70fef237ede5ce10"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_70fef237ede5ce10)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_70fef237ede5ce10)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_70fef237ede5ce10)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_70fef237ede5ce10)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_70fef237ede5ce10)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_70fef237ede5ce10)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_70fef237ede5ce10)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_70fef237ede5ce10)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_70fef237ede5ce10)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_70fef237ede5ce10)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_70fef237ede5ce10)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_70fef237ede5ce10)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_70fef237ede5ce10)]
    fn reference_70fef237ede5ce10(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_70fef237ede5ce10"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_76765e8c1a3c6c52(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_76765E8C1A3C6C52,
        GROUP_NAME,
        "count_rust_cfnetwork_9_0_100_76765e8c1a3c6c52"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_76765e8c1a3c6c52)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_76765e8c1a3c6c52)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_76765e8c1a3c6c52)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_76765e8c1a3c6c52)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_76765e8c1a3c6c52)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_76765e8c1a3c6c52)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_76765e8c1a3c6c52)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_76765e8c1a3c6c52)]
    #[bench::space_run(args = (8usize), setup = setup_rust_76765e8c1a3c6c52)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_76765e8c1a3c6c52)]
    #[bench::alternating(args = (10usize), setup = setup_rust_76765e8c1a3c6c52)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_76765e8c1a3c6c52)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_76765e8c1a3c6c52)]
    fn rust_76765e8c1a3c6c52(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_76765e8c1a3c6c52"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_76765e8c1a3c6c52(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_76765E8C1A3C6C52,
        GROUP_NAME,
        "count_rust_cfnetwork_9_0_100_76765e8c1a3c6c52"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_76765e8c1a3c6c52)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_76765e8c1a3c6c52)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_76765e8c1a3c6c52)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_76765e8c1a3c6c52)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_76765e8c1a3c6c52)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_76765e8c1a3c6c52)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_76765e8c1a3c6c52)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_76765e8c1a3c6c52)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_76765e8c1a3c6c52)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_76765e8c1a3c6c52)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_76765e8c1a3c6c52)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_76765e8c1a3c6c52)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_76765e8c1a3c6c52)]
    fn reference_76765e8c1a3c6c52(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_76765e8c1a3c6c52"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_77b15452cd12e769(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_77B15452CD12E769,
        GROUP_NAME,
        "count_rust_cfnetwork_0_100_darwin_77b15452cd12e769"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_77b15452cd12e769)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_77b15452cd12e769)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_77b15452cd12e769)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_77b15452cd12e769)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_77b15452cd12e769)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_77b15452cd12e769)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_77b15452cd12e769)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_77b15452cd12e769)]
    #[bench::space_run(args = (8usize), setup = setup_rust_77b15452cd12e769)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_77b15452cd12e769)]
    #[bench::alternating(args = (10usize), setup = setup_rust_77b15452cd12e769)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_77b15452cd12e769)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_77b15452cd12e769)]
    fn rust_77b15452cd12e769(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_77b15452cd12e769"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_77b15452cd12e769(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_77B15452CD12E769,
        GROUP_NAME,
        "count_rust_cfnetwork_0_100_darwin_77b15452cd12e769"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_77b15452cd12e769)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_77b15452cd12e769)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_77b15452cd12e769)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_77b15452cd12e769)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_77b15452cd12e769)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_77b15452cd12e769)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_77b15452cd12e769)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_77b15452cd12e769)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_77b15452cd12e769)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_77b15452cd12e769)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_77b15452cd12e769)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_77b15452cd12e769)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_77b15452cd12e769)]
    fn reference_77b15452cd12e769(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_77b15452cd12e769"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_84ecc36541f7f9a6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_84ECC36541F7F9A6,
        GROUP_NAME,
        "count_rust_cfnetwork_0_100_darwin_84ecc36541f7f9a6"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_84ecc36541f7f9a6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_84ecc36541f7f9a6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_84ecc36541f7f9a6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_84ecc36541f7f9a6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_84ecc36541f7f9a6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_84ecc36541f7f9a6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_84ecc36541f7f9a6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_84ecc36541f7f9a6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_84ecc36541f7f9a6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_84ecc36541f7f9a6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_84ecc36541f7f9a6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_84ecc36541f7f9a6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_84ecc36541f7f9a6)]
    fn rust_84ecc36541f7f9a6(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_84ecc36541f7f9a6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_84ecc36541f7f9a6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_84ECC36541F7F9A6,
        GROUP_NAME,
        "count_rust_cfnetwork_0_100_darwin_84ecc36541f7f9a6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_84ecc36541f7f9a6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_84ecc36541f7f9a6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_84ecc36541f7f9a6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_84ecc36541f7f9a6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_84ecc36541f7f9a6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_84ecc36541f7f9a6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_84ecc36541f7f9a6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_84ecc36541f7f9a6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_84ecc36541f7f9a6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_84ecc36541f7f9a6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_84ecc36541f7f9a6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_84ecc36541f7f9a6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_84ecc36541f7f9a6)]
    fn reference_84ecc36541f7f9a6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_84ecc36541f7f9a6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_93a9faeecfc0af1f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_93A9FAEECFC0AF1F,
        GROUP_NAME,
        "count_rust_cfnetwork_0_100_darwin_93a9faeecfc0af1f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_93a9faeecfc0af1f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_93a9faeecfc0af1f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_93a9faeecfc0af1f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_93a9faeecfc0af1f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_93a9faeecfc0af1f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_93a9faeecfc0af1f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_93a9faeecfc0af1f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_93a9faeecfc0af1f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_93a9faeecfc0af1f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_93a9faeecfc0af1f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_93a9faeecfc0af1f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_93a9faeecfc0af1f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_93a9faeecfc0af1f)]
    fn rust_93a9faeecfc0af1f(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_93a9faeecfc0af1f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_93a9faeecfc0af1f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_93A9FAEECFC0AF1F,
        GROUP_NAME,
        "count_rust_cfnetwork_0_100_darwin_93a9faeecfc0af1f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_93a9faeecfc0af1f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_93a9faeecfc0af1f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_93a9faeecfc0af1f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_93a9faeecfc0af1f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_93a9faeecfc0af1f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_93a9faeecfc0af1f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_93a9faeecfc0af1f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_93a9faeecfc0af1f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_93a9faeecfc0af1f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_93a9faeecfc0af1f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_93a9faeecfc0af1f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_93a9faeecfc0af1f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_93a9faeecfc0af1f)]
    fn reference_93a9faeecfc0af1f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_93a9faeecfc0af1f"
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
                criterion::BenchmarkId::new(NATIVE_47DF8B6037D30615.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_47df8b6037d30615(regime);
                    bencher.iter(|| native_47df8b6037d30615(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6E4891A6C02345AB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6e4891a6c02345ab(regime);
                    bencher.iter(|| rust_6e4891a6c02345ab(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6E4891A6C02345AB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6e4891a6c02345ab(regime);
                    bencher.iter(|| reference_6e4891a6c02345ab(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_34B0218744743B8B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_34b0218744743b8b(regime);
                    bencher.iter(|| rust_34b0218744743b8b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_34B0218744743B8B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_34b0218744743b8b(regime);
                    bencher.iter(|| reference_34b0218744743b8b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_32CC7DAE461D6F61.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_32cc7dae461d6f61(regime);
                    bencher.iter(|| rust_32cc7dae461d6f61(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_32CC7DAE461D6F61.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_32cc7dae461d6f61(regime);
                    bencher.iter(|| reference_32cc7dae461d6f61(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_580ACE94CCF7AE67.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_580ace94ccf7ae67(regime);
                    bencher.iter(|| native_580ace94ccf7ae67(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2A48E2BF1BCAA3F5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2a48e2bf1bcaa3f5(regime);
                    bencher.iter(|| rust_2a48e2bf1bcaa3f5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2A48E2BF1BCAA3F5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2a48e2bf1bcaa3f5(regime);
                    bencher.iter(|| reference_2a48e2bf1bcaa3f5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7B50B1BE766583C2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7b50b1be766583c2(regime);
                    bencher.iter(|| rust_7b50b1be766583c2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7B50B1BE766583C2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7b50b1be766583c2(regime);
                    bencher.iter(|| reference_7b50b1be766583c2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7425624C1C60C4DD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7425624c1c60c4dd(regime);
                    bencher.iter(|| rust_7425624c1c60c4dd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7425624C1C60C4DD.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7425624c1c60c4dd(regime);
                    bencher.iter(|| reference_7425624c1c60c4dd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_88B561FCA9929B80.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_88b561fca9929b80(regime);
                    bencher.iter(|| rust_88b561fca9929b80(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_88B561FCA9929B80.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_88b561fca9929b80(regime);
                    bencher.iter(|| reference_88b561fca9929b80(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B3168DC55BD07A20.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b3168dc55bd07a20(regime);
                    bencher.iter(|| rust_b3168dc55bd07a20(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B3168DC55BD07A20.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b3168dc55bd07a20(regime);
                    bencher.iter(|| reference_b3168dc55bd07a20(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_EBFE5DCCAD49FE1A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ebfe5dccad49fe1a(regime);
                    bencher.iter(|| rust_ebfe5dccad49fe1a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_EBFE5DCCAD49FE1A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ebfe5dccad49fe1a(regime);
                    bencher.iter(|| reference_ebfe5dccad49fe1a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_19E8BA402BB7409C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_19e8ba402bb7409c(regime);
                    bencher.iter(|| rust_19e8ba402bb7409c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_19E8BA402BB7409C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_19e8ba402bb7409c(regime);
                    bencher.iter(|| reference_19e8ba402bb7409c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4207D8CDEB17FE5A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4207d8cdeb17fe5a(regime);
                    bencher.iter(|| rust_4207d8cdeb17fe5a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4207D8CDEB17FE5A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4207d8cdeb17fe5a(regime);
                    bencher.iter(|| reference_4207d8cdeb17fe5a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_2A43C56ACE773CBF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_2a43c56ace773cbf(regime);
                    bencher.iter(|| native_2a43c56ace773cbf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2A43C56ACE773CBF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2a43c56ace773cbf(regime);
                    bencher.iter(|| rust_2a43c56ace773cbf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2A43C56ACE773CBF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2a43c56ace773cbf(regime);
                    bencher.iter(|| reference_2a43c56ace773cbf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CEBABCEC6FF7FF86.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_cebabcec6ff7ff86(regime);
                    bencher.iter(|| rust_cebabcec6ff7ff86(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CEBABCEC6FF7FF86.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_cebabcec6ff7ff86(regime);
                    bencher.iter(|| reference_cebabcec6ff7ff86(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_386DB2C18D0DA773.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_386db2c18d0da773(regime);
                    bencher.iter(|| rust_386db2c18d0da773(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_386DB2C18D0DA773.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_386db2c18d0da773(regime);
                    bencher.iter(|| reference_386db2c18d0da773(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_19BB4CF6B832DB10.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_19bb4cf6b832db10(regime);
                    bencher.iter(|| rust_19bb4cf6b832db10(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_19BB4CF6B832DB10.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_19bb4cf6b832db10(regime);
                    bencher.iter(|| reference_19bb4cf6b832db10(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C44D3FD71C806CE1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c44d3fd71c806ce1(regime);
                    bencher.iter(|| rust_c44d3fd71c806ce1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C44D3FD71C806CE1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c44d3fd71c806ce1(regime);
                    bencher.iter(|| reference_c44d3fd71c806ce1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F3D415A12B4C3242.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f3d415a12b4c3242(regime);
                    bencher.iter(|| rust_f3d415a12b4c3242(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F3D415A12B4C3242.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f3d415a12b4c3242(regime);
                    bencher.iter(|| reference_f3d415a12b4c3242(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_204753B930913895.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_204753b930913895(regime);
                    bencher.iter(|| native_204753b930913895(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_204753B930913895.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_204753b930913895(regime);
                    bencher.iter(|| rust_204753b930913895(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_204753B930913895.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_204753b930913895(regime);
                    bencher.iter(|| reference_204753b930913895(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_20CCD0E6F684D7F1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_20ccd0e6f684d7f1(regime);
                    bencher.iter(|| native_20ccd0e6f684d7f1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_20CCD0E6F684D7F1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_20ccd0e6f684d7f1(regime);
                    bencher.iter(|| rust_20ccd0e6f684d7f1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_20CCD0E6F684D7F1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_20ccd0e6f684d7f1(regime);
                    bencher.iter(|| reference_20ccd0e6f684d7f1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_827FD02A829456C6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_827fd02a829456c6(regime);
                    bencher.iter(|| native_827fd02a829456c6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_827FD02A829456C6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_827fd02a829456c6(regime);
                    bencher.iter(|| rust_827fd02a829456c6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_827FD02A829456C6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_827fd02a829456c6(regime);
                    bencher.iter(|| reference_827fd02a829456c6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C1853DF7E02CFECC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c1853df7e02cfecc(regime);
                    bencher.iter(|| native_c1853df7e02cfecc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C1853DF7E02CFECC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c1853df7e02cfecc(regime);
                    bencher.iter(|| rust_c1853df7e02cfecc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C1853DF7E02CFECC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c1853df7e02cfecc(regime);
                    bencher.iter(|| reference_c1853df7e02cfecc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_CECC47A26C84DDFA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_cecc47a26c84ddfa(regime);
                    bencher.iter(|| native_cecc47a26c84ddfa(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CECC47A26C84DDFA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_cecc47a26c84ddfa(regime);
                    bencher.iter(|| rust_cecc47a26c84ddfa(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CECC47A26C84DDFA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_cecc47a26c84ddfa(regime);
                    bencher.iter(|| reference_cecc47a26c84ddfa(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_EE65D5E0670CD41F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ee65d5e0670cd41f(regime);
                    bencher.iter(|| native_ee65d5e0670cd41f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_EE65D5E0670CD41F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ee65d5e0670cd41f(regime);
                    bencher.iter(|| rust_ee65d5e0670cd41f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_EE65D5E0670CD41F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ee65d5e0670cd41f(regime);
                    bencher.iter(|| reference_ee65d5e0670cd41f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4B41AA7DDF4C3A4C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4b41aa7ddf4c3a4c(regime);
                    bencher.iter(|| rust_4b41aa7ddf4c3a4c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4B41AA7DDF4C3A4C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4b41aa7ddf4c3a4c(regime);
                    bencher.iter(|| reference_4b41aa7ddf4c3a4c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_625A84303F164B6B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_625a84303f164b6b(regime);
                    bencher.iter(|| rust_625a84303f164b6b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_625A84303F164B6B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_625a84303f164b6b(regime);
                    bencher.iter(|| reference_625a84303f164b6b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_70FEF237EDE5CE10.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_70fef237ede5ce10(regime);
                    bencher.iter(|| rust_70fef237ede5ce10(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_70FEF237EDE5CE10.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_70fef237ede5ce10(regime);
                    bencher.iter(|| reference_70fef237ede5ce10(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_76765E8C1A3C6C52.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_76765e8c1a3c6c52(regime);
                    bencher.iter(|| rust_76765e8c1a3c6c52(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_76765E8C1A3C6C52.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_76765e8c1a3c6c52(regime);
                    bencher.iter(|| reference_76765e8c1a3c6c52(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_77B15452CD12E769.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_77b15452cd12e769(regime);
                    bencher.iter(|| rust_77b15452cd12e769(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_77B15452CD12E769.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_77b15452cd12e769(regime);
                    bencher.iter(|| reference_77b15452cd12e769(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_84ECC36541F7F9A6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_84ecc36541f7f9a6(regime);
                    bencher.iter(|| rust_84ecc36541f7f9a6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_84ECC36541F7F9A6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_84ecc36541f7f9a6(regime);
                    bencher.iter(|| reference_84ecc36541f7f9a6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_93A9FAEECFC0AF1F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_93a9faeecfc0af1f(regime);
                    bencher.iter(|| rust_93a9faeecfc0af1f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_93A9FAEECFC0AF1F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_93a9faeecfc0af1f(regime);
                    bencher.iter(|| reference_93a9faeecfc0af1f(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_47DF8B6037D30615 , RUST_6E4891A6C02345AB , REFERENCE_6E4891A6C02345AB , RUST_34B0218744743B8B , REFERENCE_34B0218744743B8B , RUST_32CC7DAE461D6F61 , REFERENCE_32CC7DAE461D6F61 , NATIVE_580ACE94CCF7AE67 , RUST_2A48E2BF1BCAA3F5 , REFERENCE_2A48E2BF1BCAA3F5 , RUST_7B50B1BE766583C2 , REFERENCE_7B50B1BE766583C2 , RUST_7425624C1C60C4DD , REFERENCE_7425624C1C60C4DD , RUST_88B561FCA9929B80 , REFERENCE_88B561FCA9929B80 , RUST_B3168DC55BD07A20 , REFERENCE_B3168DC55BD07A20 , RUST_EBFE5DCCAD49FE1A , REFERENCE_EBFE5DCCAD49FE1A , RUST_19E8BA402BB7409C , REFERENCE_19E8BA402BB7409C , RUST_4207D8CDEB17FE5A , REFERENCE_4207D8CDEB17FE5A , NATIVE_2A43C56ACE773CBF , RUST_2A43C56ACE773CBF , REFERENCE_2A43C56ACE773CBF , RUST_CEBABCEC6FF7FF86 , REFERENCE_CEBABCEC6FF7FF86 , RUST_386DB2C18D0DA773 , REFERENCE_386DB2C18D0DA773 , RUST_19BB4CF6B832DB10 , REFERENCE_19BB4CF6B832DB10 , RUST_C44D3FD71C806CE1 , REFERENCE_C44D3FD71C806CE1 , RUST_F3D415A12B4C3242 , REFERENCE_F3D415A12B4C3242 , NATIVE_204753B930913895 , RUST_204753B930913895 , REFERENCE_204753B930913895 , NATIVE_20CCD0E6F684D7F1 , RUST_20CCD0E6F684D7F1 , REFERENCE_20CCD0E6F684D7F1 , NATIVE_827FD02A829456C6 , RUST_827FD02A829456C6 , REFERENCE_827FD02A829456C6 , NATIVE_C1853DF7E02CFECC , RUST_C1853DF7E02CFECC , REFERENCE_C1853DF7E02CFECC , NATIVE_CECC47A26C84DDFA , RUST_CECC47A26C84DDFA , REFERENCE_CECC47A26C84DDFA , NATIVE_EE65D5E0670CD41F , RUST_EE65D5E0670CD41F , REFERENCE_EE65D5E0670CD41F , RUST_4B41AA7DDF4C3A4C , REFERENCE_4B41AA7DDF4C3A4C , RUST_625A84303F164B6B , REFERENCE_625A84303F164B6B , RUST_70FEF237EDE5CE10 , REFERENCE_70FEF237EDE5CE10 , RUST_76765E8C1A3C6C52 , REFERENCE_76765E8C1A3C6C52 , RUST_77B15452CD12E769 , REFERENCE_77B15452CD12E769 , RUST_84ECC36541F7F9A6 , REFERENCE_84ECC36541F7F9A6 , RUST_93A9FAEECFC0AF1F , REFERENCE_93A9FAEECFC0AF1F] , } , } ,);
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
