//! Count workloads for related pcre expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_pcre_repeat_ascii_007";
regexity::regex!(
    Native0,
    "open\\(\\*fd,[\\x09\\x20]{0,32}[\\x22\\x27]>>\\/tmp\\/dsstartssh\\.statementcounters[\\x22\\x27]\\);[\\x09\\x20]{0,32}syswrite\\(\\*fd,[\\x09\\x20]{0,32}",
    dialect = Pcre
);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(
    Rust0,
    "open\\(\\*fd,[\\x09\\x20]{0,32}[\\x22\\x27]>>\\/tmp\\/dsstartssh\\.statementcounters[\\x22\\x27]\\);[\\x09\\x20]{0,32}syswrite\\(\\*fd,[\\x09\\x20]{0,32}",
    dialect = Rust
);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(Native1, "echo[\\t ]{0,500}\\(?`\\$", dialect = Pcre);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "echo[\\t ]{0,500}\\(?`\\$", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(
    Native2,
    "getenv[\\t ]{0,20}\\([\\t ]{0,20}['\"]HTTP_",
    dialect = Pcre
);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(
    Rust2,
    "getenv[\\t ]{0,20}\\([\\t ]{0,20}['\"]HTTP_",
    dialect = Rust
);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(
    Native3,
    "self\\.__shell[\\x09\\x20]{0,32}=[\\x09\\x20]{0,32}[\\x22\\x27]%CoMSpEC%[\\x09\\x20]{1,32}\\/q[\\x09\\x20]{1,32}\\/K [\\x22\\x27]",
    dialect = Pcre
);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(
    Rust3,
    "self\\.__shell[\\x09\\x20]{0,32}=[\\x09\\x20]{0,32}[\\x22\\x27]%CoMSpEC%[\\x09\\x20]{1,32}\\/q[\\x09\\x20]{1,32}\\/K [\\x22\\x27]",
    dialect = Rust
);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(
    Native4,
    "open[\\x09\\x20]{0,32}\\(\\*STDOUT[\\x09\\x20]{0,32},[\\x09\\x20]{0,32}[\\x22\\x27]>&CLIENT[\\x22\\x27]\\)",
    dialect = Pcre
);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(
    Rust4,
    "open[\\x09\\x20]{0,32}\\(\\*STDOUT[\\x09\\x20]{0,32},[\\x09\\x20]{0,32}[\\x22\\x27]>&CLIENT[\\x22\\x27]\\)",
    dialect = Rust
);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(
    Native5,
    "open[\\x09\\x20]{0,32}\\(\\*STDERR[\\x09\\x20]{0,32},[\\x09\\x20]{0,32}[\\x22\\x27]>&CLIENT[\\x22\\x27]\\)",
    dialect = Pcre
);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(
    Rust5,
    "open[\\x09\\x20]{0,32}\\(\\*STDERR[\\x09\\x20]{0,32},[\\x09\\x20]{0,32}[\\x22\\x27]>&CLIENT[\\x22\\x27]\\)",
    dialect = Rust
);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(
    Native6,
    "bind[\\x09\\x20]{0,32}\\([\\x09\\x20]{0,32}SERVER[\\x09\\x20]{0,32},[\\x09\\x20]{0,32}sockaddr_un\\(",
    dialect = Pcre
);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(
    Rust6,
    "bind[\\x09\\x20]{0,32}\\([\\x09\\x20]{0,32}SERVER[\\x09\\x20]{0,32},[\\x09\\x20]{0,32}sockaddr_un\\(",
    dialect = Rust
);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(
    Native7,
    "listen[\\x09\\x20]{0,32}\\([\\x09\\x20]{0,32}SERVER[\\x09\\x20]{0,32},[\\x09\\x20]{0,32}SOMAXCONN[\\x09\\x20]{0,32}\\)[\\x09\\x20]{0,32};",
    dialect = Pcre
);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(
    Rust7,
    "listen[\\x09\\x20]{0,32}\\([\\x09\\x20]{0,32}SERVER[\\x09\\x20]{0,32},[\\x09\\x20]{0,32}SOMAXCONN[\\x09\\x20]{0,32}\\)[\\x09\\x20]{0,32};",
    dialect = Rust
);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(
    Native8,
    "self\\.__serviceName[\\x09\\x20]{0,32}=[\\x09\\x20]{0,32}self\\.services_names\\[random\\.randint\\([\\x09\\x20]{0,32}0[\\x09\\x20]{0,32},[\\x09\\x20]{0,32}len\\(self\\.services_names\\)[\\x09\\x20]{0,32}-[\\x09\\x20]{0,32}1\\)\\]",
    dialect = Pcre
);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(
    Rust8,
    "self\\.__serviceName[\\x09\\x20]{0,32}=[\\x09\\x20]{0,32}self\\.services_names\\[random\\.randint\\([\\x09\\x20]{0,32}0[\\x09\\x20]{0,32},[\\x09\\x20]{0,32}len\\(self\\.services_names\\)[\\x09\\x20]{0,32}-[\\x09\\x20]{0,32}1\\)\\]",
    dialect = Rust
);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(
    Native9,
    "\\[byte\\[\\]\\]@\\([\\x09\\x20]{0,32}0xaa[\\x09\\x20]{0,32},[\\x09\\x20]{0,32}0xd3[\\x09\\x20]{0,32},[\\x09\\x20]{0,32}0xb4[\\x09\\x20]{0,32},[\\x09\\x20]{0,32}0x35[\\x09\\x20]{0,32},",
    dialect = Pcre
);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(
    Rust9,
    "\\[byte\\[\\]\\]@\\([\\x09\\x20]{0,32}0xaa[\\x09\\x20]{0,32},[\\x09\\x20]{0,32}0xd3[\\x09\\x20]{0,32},[\\x09\\x20]{0,32}0xb4[\\x09\\x20]{0,32},[\\x09\\x20]{0,32}0x35[\\x09\\x20]{0,32},",
    dialect = Rust
);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(
    Native10,
    "; {0,2}((?:[A-Z]{3})\\-L[A-Za0-9]{2})[\\)]",
    dialect = Pcre
);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(
    Rust10,
    "; {0,2}((?:[A-Z]{3})\\-L[A-Za0-9]{2})[\\)]",
    dialect = Rust
);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(Native11, "; {0,2}(T-Mobile[ _]G2) Build", dialect = Pcre);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Rust11, "; {0,2}(T-Mobile[ _]G2) Build", dialect = Rust);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(
    Native12,
    "; {0,2}(T-Mobile[ _]G2[ _]Touch) Build",
    dialect = Pcre
);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(
    Rust12,
    "; {0,2}(T-Mobile[ _]G2[ _]Touch) Build",
    dialect = Rust
);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(Native13, "SonyEricsson ?([A-Za-z0-9\\-]+)", dialect = Pcre);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(Rust13, "SonyEricsson ?([A-Za-z0-9\\-]+)", dialect = Rust);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(
    Native14,
    "boundary=\"?([a-zA-Z0-9'()+_,-.\\/:=?]+)\"?",
    dialect = Pcre
);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(
    Rust14,
    "boundary=\"?([a-zA-Z0-9'()+_,-.\\/:=?]+)\"?",
    dialect = Rust
);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(Native15, "\\\\x\\{?([0-9a-fA-F]+)\\}?", dialect = Pcre);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Rust15, "\\\\x\\{?([0-9a-fA-F]+)\\}?", dialect = Rust);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(
    Native16,
    "; {0,2}(ThinkPad) ?(Tablet) Build/",
    dialect = Pcre
);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(Rust16, "; {0,2}(ThinkPad) ?(Tablet) Build/", dialect = Rust);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(Native17, "; {0,2}(T-Mobile myTouch) Build", dialect = Pcre);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(Rust17, "; {0,2}(T-Mobile myTouch) Build", dialect = Rust);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(Native18, "; {0,2}(vp9plus)\\)", dialect = Pcre);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(Rust18, "; {0,2}(vp9plus)\\)", dialect = Rust);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(Native19, "; {0,2}(201M) Build", dialect = Pcre);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(Rust19, "; {0,2}(201M) Build", dialect = Rust);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(Native20, "; {0,2}(E3) Build/JOP40D", dialect = Pcre);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(Rust20, "; {0,2}(E3) Build/JOP40D", dialect = Rust);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(Native21, "; {0,2}(T-Mobile G1) Build", dialect = Pcre);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(Rust21, "; {0,2}(T-Mobile G1) Build", dialect = Rust);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(
    Native22,
    "; {0,2}(T-Mobile myTouch Q) Build",
    dialect = Pcre
);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(Rust22, "; {0,2}(T-Mobile myTouch Q) Build", dialect = Rust);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(Native23, "; {0,2}(T-Mobile_Espresso) Build", dialect = Pcre);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(Rust23, "; {0,2}(T-Mobile_Espresso) Build", dialect = Rust);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(Native24, "\\.pm(?:\\.PL)?", dialect = Pcre);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(Rust24, "\\.pm(?:\\.PL)?", dialect = Rust);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(Native25, "\\\\uuu{0,50}00", dialect = Pcre);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(Rust25, "\\\\uuu{0,50}00", dialect = Rust);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(Native26, "\\{ ?101, 120, 101, 99 }", dialect = Pcre);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(Rust26, "\\{ ?101, 120, 101, 99 }", dialect = Rust);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(
    Native27,
    "Cannot insert duplicate key(?: row)? in object",
    dialect = Pcre
);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(
    Rust27,
    "Cannot insert duplicate key(?: row)? in object",
    dialect = Rust
);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(
    Native28,
    "\\{ ?99, 109, 100, 46, 101, 120, 101",
    dialect = Pcre
);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(
    Rust28,
    "\\{ ?99, 109, 100, 46, 101, 120, 101",
    dialect = Rust
);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(
    Native29,
    "\\{ ?106, 97, 118, 97, 46, 108, 97, 110",
    dialect = Pcre
);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(
    Rust29,
    "\\{ ?106, 97, 118, 97, 46, 108, 97, 110",
    dialect = Rust
);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(Native30, "\\/Subtype ?\\/Flash", dialect = Pcre);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(Rust30, "\\/Subtype ?\\/Flash", dialect = Rust);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(
    Native31,
    "file_get_contents\\(\"https?:\\/\\/",
    dialect = Pcre
);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(
    Rust31,
    "file_get_contents\\(\"https?:\\/\\/",
    dialect = Rust
);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 13610usize,
        id: "781a0b5b7c789325",
        pattern: "open\\(\\*fd,[\\x09\\x20]{0,32}[\\x22\\x27]>>\\/tmp\\/dsstartssh\\.statementcounters[\\x22\\x27]\\);[\\x09\\x20]{0,32}syswrite\\(\\*fd,[\\x09\\x20]{0,32}",
        engine: "YARA regex",
        url: "https://github.com/Neo23x0/signature-base/blob/e737ebd96c27a52ee99485d4d3e02e9c256d1d3a/yara/apt_pulsesecure.yar",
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
        index: 13225usize,
        id: "9c155765961a3c6e",
        pattern: "echo[\\t ]{0,500}\\(?`\\$",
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
        index: 13321usize,
        id: "36529c8b07c213e2",
        pattern: "getenv[\\t ]{0,20}\\([\\t ]{0,20}['\"]HTTP_",
        engine: "YARA regex",
        url: "https://github.com/Neo23x0/signature-base/blob/e737ebd96c27a52ee99485d4d3e02e9c256d1d3a/yara/gen_webshells.yar",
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
        index: 13729usize,
        id: "0ce9c395ed53d4ac",
        pattern: "self\\.__shell[\\x09\\x20]{0,32}=[\\x09\\x20]{0,32}[\\x22\\x27]%CoMSpEC%[\\x09\\x20]{1,32}\\/q[\\x09\\x20]{1,32}\\/K [\\x22\\x27]",
        engine: "YARA regex",
        url: "https://github.com/Neo23x0/signature-base/blob/e737ebd96c27a52ee99485d4d3e02e9c256d1d3a/yara/gen_fireeye_redteam_tools.yar",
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
        index: 13606usize,
        id: "ae6a52ad2a5275bc",
        pattern: "open[\\x09\\x20]{0,32}\\(\\*STDOUT[\\x09\\x20]{0,32},[\\x09\\x20]{0,32}[\\x22\\x27]>&CLIENT[\\x22\\x27]\\)",
        engine: "YARA regex",
        url: "https://github.com/Neo23x0/signature-base/blob/e737ebd96c27a52ee99485d4d3e02e9c256d1d3a/yara/apt_pulsesecure.yar",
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
        index: 13605usize,
        id: "d418782559b2fc65",
        pattern: "open[\\x09\\x20]{0,32}\\(\\*STDERR[\\x09\\x20]{0,32},[\\x09\\x20]{0,32}[\\x22\\x27]>&CLIENT[\\x22\\x27]\\)",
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
        index: 13104usize,
        id: "f4b8d536ffca8436",
        pattern: "bind[\\x09\\x20]{0,32}\\([\\x09\\x20]{0,32}SERVER[\\x09\\x20]{0,32},[\\x09\\x20]{0,32}sockaddr_un\\(",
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
        index: 13522usize,
        id: "1650b16e8379bbe1",
        pattern: "listen[\\x09\\x20]{0,32}\\([\\x09\\x20]{0,32}SERVER[\\x09\\x20]{0,32},[\\x09\\x20]{0,32}SOMAXCONN[\\x09\\x20]{0,32}\\)[\\x09\\x20]{0,32};",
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
        index: 13728usize,
        id: "35edf7a4ccc29efa",
        pattern: "self\\.__serviceName[\\x09\\x20]{0,32}=[\\x09\\x20]{0,32}self\\.services_names\\[random\\.randint\\([\\x09\\x20]{0,32}0[\\x09\\x20]{0,32},[\\x09\\x20]{0,32}len\\(self\\.services_names\\)[\\x09\\x20]{0,32}-[\\x09\\x20]{0,32}1\\)\\]",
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
        index: 7434usize,
        id: "87c471da6d310d72",
        pattern: "\\[byte\\[\\]\\]@\\([\\x09\\x20]{0,32}0xaa[\\x09\\x20]{0,32},[\\x09\\x20]{0,32}0xd3[\\x09\\x20]{0,32},[\\x09\\x20]{0,32}0xb4[\\x09\\x20]{0,32},[\\x09\\x20]{0,32}0x35[\\x09\\x20]{0,32},",
        engine: "YARA regex",
        url: "https://github.com/Neo23x0/signature-base/blob/e737ebd96c27a52ee99485d4d3e02e9c256d1d3a/yara/apt_solarwinds_sunburst.yar",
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
        index: 3800usize,
        id: "6cabf2049a426ae1",
        pattern: "; {0,2}((?:[A-Z]{3})\\-L[A-Za0-9]{2})[\\)]",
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
        index: 4076usize,
        id: "c689d1f66a398374",
        pattern: "; {0,2}(T-Mobile[ _]G2) Build",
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
        index: 4077usize,
        id: "1857f023556d966c",
        pattern: "; {0,2}(T-Mobile[ _]G2[ _]Touch) Build",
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
        index: 5167usize,
        id: "d857990f4cf95b7a",
        pattern: "SonyEricsson ?([A-Za-z0-9\\-]+)",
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
        index: 13118usize,
        id: "4a6429ae3bee7d36",
        pattern: "boundary=\"?([a-zA-Z0-9'()+_,-.\\/:=?]+)\"?",
        engine: "PHP PCRE2",
        url: "https://github.com/roundcube/roundcubemail/blob/3283b0e9e86f38e73d8f3736857d48ab9c175867/plugins/enigma/lib/enigma_engine.php",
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
        index: 7553usize,
        id: "b6e3cc8ac5a9a625",
        pattern: "\\\\x\\{?([0-9a-fA-F]+)\\}?",
        engine: "PHP PCRE2",
        url: "https://github.com/yiisoft/yii2/blob/66f00d18a29b520f85e8e8f1e32d1e7e7b556cac/framework/helpers/BaseHtml.php",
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
        index: 4099usize,
        id: "069657f27aee80ed",
        pattern: "; {0,2}(ThinkPad) ?(Tablet) Build/",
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
        index: 4075usize,
        id: "27d374a16cea2ead",
        pattern: "; {0,2}(T-Mobile myTouch) Build",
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
        index: 4148usize,
        id: "64540b1a03e408e9",
        pattern: "; {0,2}(vp9plus)\\)",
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
        index: 3809usize,
        id: "72fdd32a759f2ecd",
        pattern: "; {0,2}(201M) Build",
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
        index: 3916usize,
        id: "78796b10d3582a09",
        pattern: "; {0,2}(E3) Build/JOP40D",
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
        index: 4073usize,
        id: "939e554fe58ec118",
        pattern: "; {0,2}(T-Mobile G1) Build",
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
        index: 4074usize,
        id: "b87c56434537abd0",
        pattern: "; {0,2}(T-Mobile myTouch Q) Build",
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
        index: 4078usize,
        id: "ca2d3973ef180097",
        pattern: "; {0,2}(T-Mobile_Espresso) Build",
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
        index: 6763usize,
        id: "1c857d844235707b",
        pattern: "\\.pm(?:\\.PL)?",
        engine: "Perl Regexp",
        url: "https://github.com/miyagawa/cpanminus/blob/c146b5b5f3426f9c957db929e39703ec5e1ec9a9/App-cpanminus/fatlib/Parse/PMFile.pm",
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
        index: 7550usize,
        id: "0fff931e4e6acc39",
        pattern: "\\\\uuu{0,50}00",
        engine: "YARA regex",
        url: "https://github.com/Neo23x0/signature-base/blob/e737ebd96c27a52ee99485d4d3e02e9c256d1d3a/yara/gen_webshells.yar",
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
        index: 8426usize,
        id: "286111430dfe8a31",
        pattern: "\\{ ?101, 120, 101, 99 }",
        engine: "YARA regex",
        url: "https://github.com/Neo23x0/signature-base/blob/e737ebd96c27a52ee99485d4d3e02e9c256d1d3a/yara/gen_webshells.yar",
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
        index: 4760usize,
        id: "3e99eff6a61481c0",
        pattern: "Cannot insert duplicate key(?: row)? in object",
        engine: "PHP PCRE2",
        url: "https://github.com/laravel/framework/blob/bdc52237f0b7999916e5f09dd179e3f415762dd0/src/Illuminate/Database/SqlServerConnection.php",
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
        index: 8431usize,
        id: "57f1a359765bd8ed",
        pattern: "\\{ ?99, 109, 100, 46, 101, 120, 101",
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
        index: 8428usize,
        id: "5bfd1dfdfcfcd465",
        pattern: "\\{ ?106, 97, 118, 97, 46, 108, 97, 110",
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
        index: 6837usize,
        id: "71239d870a2d4508",
        pattern: "\\/Subtype ?\\/Flash",
        engine: "YARA regex",
        url: "https://github.com/Yara-Rules/rules/blob/0f93570194a80d2f2032869055808b0ddcdfb360/cve_rules/CVE-2010-1297.yar",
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
        index: 13277usize,
        id: "8e4ac545b4c61209",
        pattern: "file_get_contents\\(\"https?:\\/\\/",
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
    fn setup_rust_781a0b5b7c789325(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_781A0B5B7C789325,
        GROUP_NAME,
        "count_rust_open_fd_x09_x20_781a0b5b7c789325"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_781a0b5b7c789325)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_781a0b5b7c789325)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_781a0b5b7c789325)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_781a0b5b7c789325)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_781a0b5b7c789325)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_781a0b5b7c789325)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_781a0b5b7c789325)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_781a0b5b7c789325)]
    #[bench::space_run(args = (8usize), setup = setup_rust_781a0b5b7c789325)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_781a0b5b7c789325)]
    #[bench::alternating(args = (10usize), setup = setup_rust_781a0b5b7c789325)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_781a0b5b7c789325)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_781a0b5b7c789325)]
    fn rust_781a0b5b7c789325(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_781a0b5b7c789325"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_781a0b5b7c789325(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_781A0B5B7C789325,
        GROUP_NAME,
        "count_rust_open_fd_x09_x20_781a0b5b7c789325"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_781a0b5b7c789325)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_781a0b5b7c789325)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_781a0b5b7c789325)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_781a0b5b7c789325)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_781a0b5b7c789325)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_781a0b5b7c789325)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_781a0b5b7c789325)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_781a0b5b7c789325)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_781a0b5b7c789325)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_781a0b5b7c789325)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_781a0b5b7c789325)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_781a0b5b7c789325)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_781a0b5b7c789325)]
    fn reference_781a0b5b7c789325(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_781a0b5b7c789325"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9c155765961a3c6e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9C155765961A3C6E,
        GROUP_NAME,
        "count_rust_echo_t_0_500_9c155765961a3c6e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9c155765961a3c6e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9c155765961a3c6e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9c155765961a3c6e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9c155765961a3c6e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9c155765961a3c6e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9c155765961a3c6e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9c155765961a3c6e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9c155765961a3c6e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9c155765961a3c6e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9c155765961a3c6e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9c155765961a3c6e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9c155765961a3c6e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9c155765961a3c6e)]
    fn rust_9c155765961a3c6e(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9c155765961a3c6e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9c155765961a3c6e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9C155765961A3C6E,
        GROUP_NAME,
        "count_rust_echo_t_0_500_9c155765961a3c6e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9c155765961a3c6e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9c155765961a3c6e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9c155765961a3c6e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9c155765961a3c6e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9c155765961a3c6e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9c155765961a3c6e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9c155765961a3c6e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9c155765961a3c6e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9c155765961a3c6e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9c155765961a3c6e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9c155765961a3c6e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9c155765961a3c6e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9c155765961a3c6e)]
    fn reference_9c155765961a3c6e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9c155765961a3c6e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_36529c8b07c213e2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_36529C8B07C213E2,
        GROUP_NAME,
        "count_rust_getenv_t_0_20_36529c8b07c213e2"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_36529c8b07c213e2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_36529c8b07c213e2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_36529c8b07c213e2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_36529c8b07c213e2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_36529c8b07c213e2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_36529c8b07c213e2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_36529c8b07c213e2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_36529c8b07c213e2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_36529c8b07c213e2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_36529c8b07c213e2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_36529c8b07c213e2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_36529c8b07c213e2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_36529c8b07c213e2)]
    fn rust_36529c8b07c213e2(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_36529c8b07c213e2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_36529c8b07c213e2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_36529C8B07C213E2,
        GROUP_NAME,
        "count_rust_getenv_t_0_20_36529c8b07c213e2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_36529c8b07c213e2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_36529c8b07c213e2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_36529c8b07c213e2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_36529c8b07c213e2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_36529c8b07c213e2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_36529c8b07c213e2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_36529c8b07c213e2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_36529c8b07c213e2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_36529c8b07c213e2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_36529c8b07c213e2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_36529c8b07c213e2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_36529c8b07c213e2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_36529c8b07c213e2)]
    fn reference_36529c8b07c213e2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_36529c8b07c213e2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0ce9c395ed53d4ac(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0CE9C395ED53D4AC,
        GROUP_NAME,
        "count_rust_self_shell_x09_x20_0ce9c395ed53d4ac"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0ce9c395ed53d4ac)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0ce9c395ed53d4ac)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0ce9c395ed53d4ac)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0ce9c395ed53d4ac)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0ce9c395ed53d4ac)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0ce9c395ed53d4ac)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0ce9c395ed53d4ac)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0ce9c395ed53d4ac)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0ce9c395ed53d4ac)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0ce9c395ed53d4ac)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0ce9c395ed53d4ac)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0ce9c395ed53d4ac)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0ce9c395ed53d4ac)]
    fn rust_0ce9c395ed53d4ac(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0ce9c395ed53d4ac"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0ce9c395ed53d4ac(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0CE9C395ED53D4AC,
        GROUP_NAME,
        "count_rust_self_shell_x09_x20_0ce9c395ed53d4ac"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0ce9c395ed53d4ac)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0ce9c395ed53d4ac)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0ce9c395ed53d4ac)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0ce9c395ed53d4ac)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0ce9c395ed53d4ac)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0ce9c395ed53d4ac)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0ce9c395ed53d4ac)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0ce9c395ed53d4ac)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0ce9c395ed53d4ac)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0ce9c395ed53d4ac)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0ce9c395ed53d4ac)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0ce9c395ed53d4ac)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0ce9c395ed53d4ac)]
    fn reference_0ce9c395ed53d4ac(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0ce9c395ed53d4ac"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ae6a52ad2a5275bc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_AE6A52AD2A5275BC,
        GROUP_NAME,
        "count_rust_open_x09_x20_0_ae6a52ad2a5275bc"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ae6a52ad2a5275bc)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ae6a52ad2a5275bc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ae6a52ad2a5275bc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ae6a52ad2a5275bc)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ae6a52ad2a5275bc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ae6a52ad2a5275bc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ae6a52ad2a5275bc)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ae6a52ad2a5275bc)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ae6a52ad2a5275bc)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ae6a52ad2a5275bc)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ae6a52ad2a5275bc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ae6a52ad2a5275bc)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ae6a52ad2a5275bc)]
    fn rust_ae6a52ad2a5275bc(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ae6a52ad2a5275bc"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ae6a52ad2a5275bc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_AE6A52AD2A5275BC,
        GROUP_NAME,
        "count_rust_open_x09_x20_0_ae6a52ad2a5275bc"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ae6a52ad2a5275bc)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ae6a52ad2a5275bc)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ae6a52ad2a5275bc)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ae6a52ad2a5275bc)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ae6a52ad2a5275bc)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ae6a52ad2a5275bc)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ae6a52ad2a5275bc)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ae6a52ad2a5275bc)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ae6a52ad2a5275bc)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ae6a52ad2a5275bc)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ae6a52ad2a5275bc)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ae6a52ad2a5275bc)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ae6a52ad2a5275bc)]
    fn reference_ae6a52ad2a5275bc(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ae6a52ad2a5275bc"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d418782559b2fc65(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D418782559B2FC65,
        GROUP_NAME,
        "count_rust_open_x09_x20_0_d418782559b2fc65"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d418782559b2fc65)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d418782559b2fc65)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d418782559b2fc65)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d418782559b2fc65)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d418782559b2fc65)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d418782559b2fc65)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d418782559b2fc65)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d418782559b2fc65)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d418782559b2fc65)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d418782559b2fc65)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d418782559b2fc65)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d418782559b2fc65)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d418782559b2fc65)]
    fn rust_d418782559b2fc65(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d418782559b2fc65"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d418782559b2fc65(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D418782559B2FC65,
        GROUP_NAME,
        "count_rust_open_x09_x20_0_d418782559b2fc65"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d418782559b2fc65)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d418782559b2fc65)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d418782559b2fc65)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d418782559b2fc65)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d418782559b2fc65)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d418782559b2fc65)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d418782559b2fc65)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d418782559b2fc65)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d418782559b2fc65)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d418782559b2fc65)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d418782559b2fc65)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d418782559b2fc65)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d418782559b2fc65)]
    fn reference_d418782559b2fc65(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d418782559b2fc65"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f4b8d536ffca8436(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F4B8D536FFCA8436,
        GROUP_NAME,
        "count_rust_bind_x09_x20_0_f4b8d536ffca8436"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f4b8d536ffca8436)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f4b8d536ffca8436)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f4b8d536ffca8436)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f4b8d536ffca8436)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f4b8d536ffca8436)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f4b8d536ffca8436)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f4b8d536ffca8436)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f4b8d536ffca8436)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f4b8d536ffca8436)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f4b8d536ffca8436)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f4b8d536ffca8436)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f4b8d536ffca8436)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f4b8d536ffca8436)]
    fn rust_f4b8d536ffca8436(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f4b8d536ffca8436"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f4b8d536ffca8436(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F4B8D536FFCA8436,
        GROUP_NAME,
        "count_rust_bind_x09_x20_0_f4b8d536ffca8436"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f4b8d536ffca8436)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f4b8d536ffca8436)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f4b8d536ffca8436)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f4b8d536ffca8436)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f4b8d536ffca8436)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f4b8d536ffca8436)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f4b8d536ffca8436)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f4b8d536ffca8436)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f4b8d536ffca8436)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f4b8d536ffca8436)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f4b8d536ffca8436)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f4b8d536ffca8436)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f4b8d536ffca8436)]
    fn reference_f4b8d536ffca8436(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f4b8d536ffca8436"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1650b16e8379bbe1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1650B16E8379BBE1,
        GROUP_NAME,
        "count_rust_listen_x09_x20_0_1650b16e8379bbe1"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1650b16e8379bbe1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1650b16e8379bbe1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1650b16e8379bbe1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1650b16e8379bbe1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1650b16e8379bbe1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1650b16e8379bbe1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1650b16e8379bbe1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1650b16e8379bbe1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1650b16e8379bbe1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1650b16e8379bbe1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1650b16e8379bbe1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1650b16e8379bbe1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1650b16e8379bbe1)]
    fn rust_1650b16e8379bbe1(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1650b16e8379bbe1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1650b16e8379bbe1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1650B16E8379BBE1,
        GROUP_NAME,
        "count_rust_listen_x09_x20_0_1650b16e8379bbe1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1650b16e8379bbe1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1650b16e8379bbe1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1650b16e8379bbe1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1650b16e8379bbe1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1650b16e8379bbe1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1650b16e8379bbe1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1650b16e8379bbe1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1650b16e8379bbe1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1650b16e8379bbe1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1650b16e8379bbe1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1650b16e8379bbe1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1650b16e8379bbe1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1650b16e8379bbe1)]
    fn reference_1650b16e8379bbe1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1650b16e8379bbe1"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_35edf7a4ccc29efa(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_35EDF7A4CCC29EFA,
        GROUP_NAME,
        "count_rust_self_servicename_x09_x20_35edf7a4ccc29efa"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_35edf7a4ccc29efa)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_35edf7a4ccc29efa)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_35edf7a4ccc29efa)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_35edf7a4ccc29efa)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_35edf7a4ccc29efa)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_35edf7a4ccc29efa)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_35edf7a4ccc29efa)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_35edf7a4ccc29efa)]
    #[bench::space_run(args = (8usize), setup = setup_rust_35edf7a4ccc29efa)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_35edf7a4ccc29efa)]
    #[bench::alternating(args = (10usize), setup = setup_rust_35edf7a4ccc29efa)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_35edf7a4ccc29efa)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_35edf7a4ccc29efa)]
    fn rust_35edf7a4ccc29efa(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_35edf7a4ccc29efa"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_35edf7a4ccc29efa(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_35EDF7A4CCC29EFA,
        GROUP_NAME,
        "count_rust_self_servicename_x09_x20_35edf7a4ccc29efa"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_35edf7a4ccc29efa)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_35edf7a4ccc29efa)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_35edf7a4ccc29efa)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_35edf7a4ccc29efa)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_35edf7a4ccc29efa)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_35edf7a4ccc29efa)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_35edf7a4ccc29efa)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_35edf7a4ccc29efa)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_35edf7a4ccc29efa)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_35edf7a4ccc29efa)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_35edf7a4ccc29efa)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_35edf7a4ccc29efa)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_35edf7a4ccc29efa)]
    fn reference_35edf7a4ccc29efa(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_35edf7a4ccc29efa"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_87c471da6d310d72(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_87C471DA6D310D72,
        GROUP_NAME,
        "count_rust_byte_x09_x20_0_87c471da6d310d72"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_87c471da6d310d72)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_87c471da6d310d72)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_87c471da6d310d72)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_87c471da6d310d72)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_87c471da6d310d72)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_87c471da6d310d72)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_87c471da6d310d72)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_87c471da6d310d72)]
    #[bench::space_run(args = (8usize), setup = setup_rust_87c471da6d310d72)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_87c471da6d310d72)]
    #[bench::alternating(args = (10usize), setup = setup_rust_87c471da6d310d72)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_87c471da6d310d72)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_87c471da6d310d72)]
    fn rust_87c471da6d310d72(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_87c471da6d310d72"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_87c471da6d310d72(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_87C471DA6D310D72,
        GROUP_NAME,
        "count_rust_byte_x09_x20_0_87c471da6d310d72"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_87c471da6d310d72)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_87c471da6d310d72)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_87c471da6d310d72)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_87c471da6d310d72)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_87c471da6d310d72)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_87c471da6d310d72)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_87c471da6d310d72)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_87c471da6d310d72)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_87c471da6d310d72)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_87c471da6d310d72)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_87c471da6d310d72)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_87c471da6d310d72)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_87c471da6d310d72)]
    fn reference_87c471da6d310d72(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_87c471da6d310d72"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6cabf2049a426ae1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6CABF2049A426AE1,
        GROUP_NAME,
        "count_rust_0_2_a_z_6cabf2049a426ae1"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6cabf2049a426ae1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6cabf2049a426ae1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6cabf2049a426ae1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6cabf2049a426ae1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6cabf2049a426ae1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6cabf2049a426ae1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6cabf2049a426ae1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6cabf2049a426ae1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6cabf2049a426ae1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6cabf2049a426ae1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6cabf2049a426ae1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6cabf2049a426ae1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6cabf2049a426ae1)]
    fn rust_6cabf2049a426ae1(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6cabf2049a426ae1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6cabf2049a426ae1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6CABF2049A426AE1,
        GROUP_NAME,
        "count_rust_0_2_a_z_6cabf2049a426ae1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6cabf2049a426ae1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6cabf2049a426ae1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6cabf2049a426ae1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6cabf2049a426ae1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6cabf2049a426ae1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6cabf2049a426ae1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6cabf2049a426ae1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6cabf2049a426ae1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6cabf2049a426ae1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6cabf2049a426ae1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6cabf2049a426ae1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6cabf2049a426ae1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6cabf2049a426ae1)]
    fn reference_6cabf2049a426ae1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6cabf2049a426ae1"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c689d1f66a398374(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C689D1F66A398374,
        GROUP_NAME,
        "count_rust_0_2_t_mobile_c689d1f66a398374"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c689d1f66a398374)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c689d1f66a398374)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c689d1f66a398374)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c689d1f66a398374)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c689d1f66a398374)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c689d1f66a398374)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c689d1f66a398374)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c689d1f66a398374)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c689d1f66a398374)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c689d1f66a398374)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c689d1f66a398374)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c689d1f66a398374)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c689d1f66a398374)]
    fn rust_c689d1f66a398374(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c689d1f66a398374"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c689d1f66a398374(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C689D1F66A398374,
        GROUP_NAME,
        "count_rust_0_2_t_mobile_c689d1f66a398374"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c689d1f66a398374)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c689d1f66a398374)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c689d1f66a398374)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c689d1f66a398374)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c689d1f66a398374)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c689d1f66a398374)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c689d1f66a398374)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c689d1f66a398374)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c689d1f66a398374)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c689d1f66a398374)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c689d1f66a398374)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c689d1f66a398374)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c689d1f66a398374)]
    fn reference_c689d1f66a398374(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c689d1f66a398374"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1857f023556d966c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1857F023556D966C,
        GROUP_NAME,
        "count_rust_0_2_t_mobile_1857f023556d966c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1857f023556d966c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1857f023556d966c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1857f023556d966c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1857f023556d966c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1857f023556d966c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1857f023556d966c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1857f023556d966c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1857f023556d966c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1857f023556d966c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1857f023556d966c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1857f023556d966c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1857f023556d966c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1857f023556d966c)]
    fn rust_1857f023556d966c(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1857f023556d966c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1857f023556d966c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1857F023556D966C,
        GROUP_NAME,
        "count_rust_0_2_t_mobile_1857f023556d966c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1857f023556d966c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1857f023556d966c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1857f023556d966c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1857f023556d966c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1857f023556d966c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1857f023556d966c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1857f023556d966c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1857f023556d966c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1857f023556d966c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1857f023556d966c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1857f023556d966c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1857f023556d966c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1857f023556d966c)]
    fn reference_1857f023556d966c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1857f023556d966c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d857990f4cf95b7a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D857990F4CF95B7A,
        GROUP_NAME,
        "count_rust_sonyericsson_a_za_z0_d857990f4cf95b7a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d857990f4cf95b7a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d857990f4cf95b7a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d857990f4cf95b7a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d857990f4cf95b7a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d857990f4cf95b7a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d857990f4cf95b7a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d857990f4cf95b7a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d857990f4cf95b7a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d857990f4cf95b7a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d857990f4cf95b7a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d857990f4cf95b7a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d857990f4cf95b7a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d857990f4cf95b7a)]
    fn rust_d857990f4cf95b7a(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d857990f4cf95b7a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d857990f4cf95b7a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D857990F4CF95B7A,
        GROUP_NAME,
        "count_rust_sonyericsson_a_za_z0_d857990f4cf95b7a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d857990f4cf95b7a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d857990f4cf95b7a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d857990f4cf95b7a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d857990f4cf95b7a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d857990f4cf95b7a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d857990f4cf95b7a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d857990f4cf95b7a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d857990f4cf95b7a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d857990f4cf95b7a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d857990f4cf95b7a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d857990f4cf95b7a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d857990f4cf95b7a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d857990f4cf95b7a)]
    fn reference_d857990f4cf95b7a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d857990f4cf95b7a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4a6429ae3bee7d36(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4A6429AE3BEE7D36,
        GROUP_NAME,
        "count_rust_boundary_a_za_z0_4a6429ae3bee7d36"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4a6429ae3bee7d36)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4a6429ae3bee7d36)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4a6429ae3bee7d36)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4a6429ae3bee7d36)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4a6429ae3bee7d36)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4a6429ae3bee7d36)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4a6429ae3bee7d36)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4a6429ae3bee7d36)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4a6429ae3bee7d36)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4a6429ae3bee7d36)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4a6429ae3bee7d36)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4a6429ae3bee7d36)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4a6429ae3bee7d36)]
    fn rust_4a6429ae3bee7d36(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4a6429ae3bee7d36"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4a6429ae3bee7d36(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4A6429AE3BEE7D36,
        GROUP_NAME,
        "count_rust_boundary_a_za_z0_4a6429ae3bee7d36"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4a6429ae3bee7d36)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4a6429ae3bee7d36)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4a6429ae3bee7d36)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4a6429ae3bee7d36)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4a6429ae3bee7d36)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4a6429ae3bee7d36)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4a6429ae3bee7d36)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4a6429ae3bee7d36)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4a6429ae3bee7d36)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4a6429ae3bee7d36)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4a6429ae3bee7d36)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4a6429ae3bee7d36)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4a6429ae3bee7d36)]
    fn reference_4a6429ae3bee7d36(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4a6429ae3bee7d36"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b6e3cc8ac5a9a625(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B6E3CC8AC5A9A625,
        GROUP_NAME,
        "count_rust_x_0_9a_fa_b6e3cc8ac5a9a625"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b6e3cc8ac5a9a625)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b6e3cc8ac5a9a625)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b6e3cc8ac5a9a625)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b6e3cc8ac5a9a625)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b6e3cc8ac5a9a625)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b6e3cc8ac5a9a625)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b6e3cc8ac5a9a625)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b6e3cc8ac5a9a625)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b6e3cc8ac5a9a625)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b6e3cc8ac5a9a625)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b6e3cc8ac5a9a625)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b6e3cc8ac5a9a625)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b6e3cc8ac5a9a625)]
    fn rust_b6e3cc8ac5a9a625(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b6e3cc8ac5a9a625"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b6e3cc8ac5a9a625(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B6E3CC8AC5A9A625,
        GROUP_NAME,
        "count_rust_x_0_9a_fa_b6e3cc8ac5a9a625"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b6e3cc8ac5a9a625)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b6e3cc8ac5a9a625)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b6e3cc8ac5a9a625)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b6e3cc8ac5a9a625)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b6e3cc8ac5a9a625)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b6e3cc8ac5a9a625)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b6e3cc8ac5a9a625)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b6e3cc8ac5a9a625)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b6e3cc8ac5a9a625)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b6e3cc8ac5a9a625)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b6e3cc8ac5a9a625)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b6e3cc8ac5a9a625)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b6e3cc8ac5a9a625)]
    fn reference_b6e3cc8ac5a9a625(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b6e3cc8ac5a9a625"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_069657f27aee80ed(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_069657F27AEE80ED,
        GROUP_NAME,
        "count_rust_0_2_thinkpad_tablet_069657f27aee80ed"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_069657f27aee80ed)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_069657f27aee80ed)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_069657f27aee80ed)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_069657f27aee80ed)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_069657f27aee80ed)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_069657f27aee80ed)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_069657f27aee80ed)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_069657f27aee80ed)]
    #[bench::space_run(args = (8usize), setup = setup_rust_069657f27aee80ed)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_069657f27aee80ed)]
    #[bench::alternating(args = (10usize), setup = setup_rust_069657f27aee80ed)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_069657f27aee80ed)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_069657f27aee80ed)]
    fn rust_069657f27aee80ed(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_069657f27aee80ed"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_069657f27aee80ed(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_069657F27AEE80ED,
        GROUP_NAME,
        "count_rust_0_2_thinkpad_tablet_069657f27aee80ed"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_069657f27aee80ed)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_069657f27aee80ed)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_069657f27aee80ed)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_069657f27aee80ed)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_069657f27aee80ed)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_069657f27aee80ed)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_069657f27aee80ed)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_069657f27aee80ed)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_069657f27aee80ed)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_069657f27aee80ed)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_069657f27aee80ed)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_069657f27aee80ed)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_069657f27aee80ed)]
    fn reference_069657f27aee80ed(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_069657f27aee80ed"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_27d374a16cea2ead(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_27D374A16CEA2EAD,
        GROUP_NAME,
        "count_rust_0_2_t_mobile_27d374a16cea2ead"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_27d374a16cea2ead)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_27d374a16cea2ead)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_27d374a16cea2ead)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_27d374a16cea2ead)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_27d374a16cea2ead)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_27d374a16cea2ead)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_27d374a16cea2ead)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_27d374a16cea2ead)]
    #[bench::space_run(args = (8usize), setup = setup_rust_27d374a16cea2ead)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_27d374a16cea2ead)]
    #[bench::alternating(args = (10usize), setup = setup_rust_27d374a16cea2ead)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_27d374a16cea2ead)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_27d374a16cea2ead)]
    fn rust_27d374a16cea2ead(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_27d374a16cea2ead"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_27d374a16cea2ead(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_27D374A16CEA2EAD,
        GROUP_NAME,
        "count_rust_0_2_t_mobile_27d374a16cea2ead"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_27d374a16cea2ead)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_27d374a16cea2ead)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_27d374a16cea2ead)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_27d374a16cea2ead)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_27d374a16cea2ead)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_27d374a16cea2ead)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_27d374a16cea2ead)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_27d374a16cea2ead)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_27d374a16cea2ead)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_27d374a16cea2ead)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_27d374a16cea2ead)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_27d374a16cea2ead)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_27d374a16cea2ead)]
    fn reference_27d374a16cea2ead(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_27d374a16cea2ead"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_64540b1a03e408e9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_64540B1A03E408E9,
        GROUP_NAME,
        "count_rust_0_2_vp9plus_64540b1a03e408e9"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_64540b1a03e408e9)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_64540b1a03e408e9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_64540b1a03e408e9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_64540b1a03e408e9)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_64540b1a03e408e9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_64540b1a03e408e9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_64540b1a03e408e9)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_64540b1a03e408e9)]
    #[bench::space_run(args = (8usize), setup = setup_rust_64540b1a03e408e9)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_64540b1a03e408e9)]
    #[bench::alternating(args = (10usize), setup = setup_rust_64540b1a03e408e9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_64540b1a03e408e9)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_64540b1a03e408e9)]
    fn rust_64540b1a03e408e9(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_64540b1a03e408e9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_64540b1a03e408e9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_64540B1A03E408E9,
        GROUP_NAME,
        "count_rust_0_2_vp9plus_64540b1a03e408e9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_64540b1a03e408e9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_64540b1a03e408e9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_64540b1a03e408e9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_64540b1a03e408e9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_64540b1a03e408e9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_64540b1a03e408e9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_64540b1a03e408e9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_64540b1a03e408e9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_64540b1a03e408e9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_64540b1a03e408e9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_64540b1a03e408e9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_64540b1a03e408e9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_64540b1a03e408e9)]
    fn reference_64540b1a03e408e9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_64540b1a03e408e9"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_72fdd32a759f2ecd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_72FDD32A759F2ECD,
        GROUP_NAME,
        "count_rust_0_2_201m_build_72fdd32a759f2ecd"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_72fdd32a759f2ecd)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_72fdd32a759f2ecd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_72fdd32a759f2ecd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_72fdd32a759f2ecd)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_72fdd32a759f2ecd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_72fdd32a759f2ecd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_72fdd32a759f2ecd)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_72fdd32a759f2ecd)]
    #[bench::space_run(args = (8usize), setup = setup_rust_72fdd32a759f2ecd)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_72fdd32a759f2ecd)]
    #[bench::alternating(args = (10usize), setup = setup_rust_72fdd32a759f2ecd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_72fdd32a759f2ecd)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_72fdd32a759f2ecd)]
    fn rust_72fdd32a759f2ecd(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_72fdd32a759f2ecd"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_72fdd32a759f2ecd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_72FDD32A759F2ECD,
        GROUP_NAME,
        "count_rust_0_2_201m_build_72fdd32a759f2ecd"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_72fdd32a759f2ecd)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_72fdd32a759f2ecd)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_72fdd32a759f2ecd)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_72fdd32a759f2ecd)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_72fdd32a759f2ecd)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_72fdd32a759f2ecd)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_72fdd32a759f2ecd)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_72fdd32a759f2ecd)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_72fdd32a759f2ecd)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_72fdd32a759f2ecd)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_72fdd32a759f2ecd)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_72fdd32a759f2ecd)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_72fdd32a759f2ecd)]
    fn reference_72fdd32a759f2ecd(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_72fdd32a759f2ecd"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_78796b10d3582a09(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_78796B10D3582A09,
        GROUP_NAME,
        "count_rust_0_2_e3_build_78796b10d3582a09"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_78796b10d3582a09)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_78796b10d3582a09)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_78796b10d3582a09)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_78796b10d3582a09)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_78796b10d3582a09)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_78796b10d3582a09)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_78796b10d3582a09)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_78796b10d3582a09)]
    #[bench::space_run(args = (8usize), setup = setup_rust_78796b10d3582a09)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_78796b10d3582a09)]
    #[bench::alternating(args = (10usize), setup = setup_rust_78796b10d3582a09)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_78796b10d3582a09)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_78796b10d3582a09)]
    fn rust_78796b10d3582a09(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_78796b10d3582a09"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_78796b10d3582a09(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_78796B10D3582A09,
        GROUP_NAME,
        "count_rust_0_2_e3_build_78796b10d3582a09"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_78796b10d3582a09)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_78796b10d3582a09)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_78796b10d3582a09)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_78796b10d3582a09)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_78796b10d3582a09)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_78796b10d3582a09)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_78796b10d3582a09)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_78796b10d3582a09)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_78796b10d3582a09)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_78796b10d3582a09)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_78796b10d3582a09)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_78796b10d3582a09)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_78796b10d3582a09)]
    fn reference_78796b10d3582a09(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_78796b10d3582a09"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_939e554fe58ec118(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_939E554FE58EC118,
        GROUP_NAME,
        "count_rust_0_2_t_mobile_939e554fe58ec118"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_939e554fe58ec118)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_939e554fe58ec118)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_939e554fe58ec118)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_939e554fe58ec118)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_939e554fe58ec118)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_939e554fe58ec118)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_939e554fe58ec118)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_939e554fe58ec118)]
    #[bench::space_run(args = (8usize), setup = setup_rust_939e554fe58ec118)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_939e554fe58ec118)]
    #[bench::alternating(args = (10usize), setup = setup_rust_939e554fe58ec118)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_939e554fe58ec118)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_939e554fe58ec118)]
    fn rust_939e554fe58ec118(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_939e554fe58ec118"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_939e554fe58ec118(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_939E554FE58EC118,
        GROUP_NAME,
        "count_rust_0_2_t_mobile_939e554fe58ec118"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_939e554fe58ec118)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_939e554fe58ec118)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_939e554fe58ec118)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_939e554fe58ec118)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_939e554fe58ec118)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_939e554fe58ec118)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_939e554fe58ec118)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_939e554fe58ec118)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_939e554fe58ec118)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_939e554fe58ec118)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_939e554fe58ec118)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_939e554fe58ec118)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_939e554fe58ec118)]
    fn reference_939e554fe58ec118(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_939e554fe58ec118"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b87c56434537abd0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B87C56434537ABD0,
        GROUP_NAME,
        "count_rust_0_2_t_mobile_b87c56434537abd0"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b87c56434537abd0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b87c56434537abd0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b87c56434537abd0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b87c56434537abd0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b87c56434537abd0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b87c56434537abd0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b87c56434537abd0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b87c56434537abd0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b87c56434537abd0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b87c56434537abd0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b87c56434537abd0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b87c56434537abd0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b87c56434537abd0)]
    fn rust_b87c56434537abd0(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b87c56434537abd0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b87c56434537abd0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B87C56434537ABD0,
        GROUP_NAME,
        "count_rust_0_2_t_mobile_b87c56434537abd0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b87c56434537abd0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b87c56434537abd0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b87c56434537abd0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b87c56434537abd0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b87c56434537abd0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b87c56434537abd0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b87c56434537abd0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b87c56434537abd0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b87c56434537abd0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b87c56434537abd0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b87c56434537abd0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b87c56434537abd0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b87c56434537abd0)]
    fn reference_b87c56434537abd0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b87c56434537abd0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ca2d3973ef180097(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_CA2D3973EF180097,
        GROUP_NAME,
        "count_rust_0_2_t_mobile_ca2d3973ef180097"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ca2d3973ef180097)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ca2d3973ef180097)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ca2d3973ef180097)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ca2d3973ef180097)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ca2d3973ef180097)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ca2d3973ef180097)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ca2d3973ef180097)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ca2d3973ef180097)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ca2d3973ef180097)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ca2d3973ef180097)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ca2d3973ef180097)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ca2d3973ef180097)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ca2d3973ef180097)]
    fn rust_ca2d3973ef180097(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ca2d3973ef180097"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ca2d3973ef180097(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CA2D3973EF180097,
        GROUP_NAME,
        "count_rust_0_2_t_mobile_ca2d3973ef180097"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ca2d3973ef180097)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ca2d3973ef180097)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ca2d3973ef180097)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ca2d3973ef180097)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ca2d3973ef180097)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ca2d3973ef180097)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ca2d3973ef180097)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ca2d3973ef180097)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ca2d3973ef180097)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ca2d3973ef180097)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ca2d3973ef180097)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ca2d3973ef180097)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ca2d3973ef180097)]
    fn reference_ca2d3973ef180097(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ca2d3973ef180097"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1c857d844235707b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_1C857D844235707B, GROUP_NAME, "count_rust_pm_pl_1c857d844235707b")]
    #[bench::empty(args = (0usize), setup = setup_rust_1c857d844235707b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1c857d844235707b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1c857d844235707b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1c857d844235707b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1c857d844235707b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1c857d844235707b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1c857d844235707b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1c857d844235707b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1c857d844235707b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1c857d844235707b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1c857d844235707b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1c857d844235707b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1c857d844235707b)]
    fn rust_1c857d844235707b(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1c857d844235707b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1c857d844235707b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1C857D844235707B,
        GROUP_NAME,
        "count_rust_pm_pl_1c857d844235707b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1c857d844235707b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1c857d844235707b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1c857d844235707b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1c857d844235707b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1c857d844235707b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1c857d844235707b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1c857d844235707b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1c857d844235707b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1c857d844235707b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1c857d844235707b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1c857d844235707b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1c857d844235707b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1c857d844235707b)]
    fn reference_1c857d844235707b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1c857d844235707b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0fff931e4e6acc39(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0FFF931E4E6ACC39,
        GROUP_NAME,
        "count_rust_uuu_0_50_00_0fff931e4e6acc39"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0fff931e4e6acc39)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0fff931e4e6acc39)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0fff931e4e6acc39)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0fff931e4e6acc39)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0fff931e4e6acc39)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0fff931e4e6acc39)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0fff931e4e6acc39)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0fff931e4e6acc39)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0fff931e4e6acc39)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0fff931e4e6acc39)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0fff931e4e6acc39)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0fff931e4e6acc39)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0fff931e4e6acc39)]
    fn rust_0fff931e4e6acc39(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0fff931e4e6acc39"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0fff931e4e6acc39(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0FFF931E4E6ACC39,
        GROUP_NAME,
        "count_rust_uuu_0_50_00_0fff931e4e6acc39"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0fff931e4e6acc39)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0fff931e4e6acc39)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0fff931e4e6acc39)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0fff931e4e6acc39)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0fff931e4e6acc39)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0fff931e4e6acc39)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0fff931e4e6acc39)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0fff931e4e6acc39)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0fff931e4e6acc39)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0fff931e4e6acc39)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0fff931e4e6acc39)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0fff931e4e6acc39)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0fff931e4e6acc39)]
    fn reference_0fff931e4e6acc39(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0fff931e4e6acc39"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_286111430dfe8a31(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_286111430DFE8A31,
        GROUP_NAME,
        "count_rust_101_120_101_99_286111430dfe8a31"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_286111430dfe8a31)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_286111430dfe8a31)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_286111430dfe8a31)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_286111430dfe8a31)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_286111430dfe8a31)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_286111430dfe8a31)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_286111430dfe8a31)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_286111430dfe8a31)]
    #[bench::space_run(args = (8usize), setup = setup_rust_286111430dfe8a31)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_286111430dfe8a31)]
    #[bench::alternating(args = (10usize), setup = setup_rust_286111430dfe8a31)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_286111430dfe8a31)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_286111430dfe8a31)]
    fn rust_286111430dfe8a31(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_286111430dfe8a31"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_286111430dfe8a31(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_286111430DFE8A31,
        GROUP_NAME,
        "count_rust_101_120_101_99_286111430dfe8a31"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_286111430dfe8a31)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_286111430dfe8a31)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_286111430dfe8a31)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_286111430dfe8a31)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_286111430dfe8a31)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_286111430dfe8a31)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_286111430dfe8a31)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_286111430dfe8a31)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_286111430dfe8a31)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_286111430dfe8a31)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_286111430dfe8a31)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_286111430dfe8a31)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_286111430dfe8a31)]
    fn reference_286111430dfe8a31(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_286111430dfe8a31"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3e99eff6a61481c0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3E99EFF6A61481C0,
        GROUP_NAME,
        "count_rust_cannot_insert_duplicate_key_3e99eff6a61481c0"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3e99eff6a61481c0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3e99eff6a61481c0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3e99eff6a61481c0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3e99eff6a61481c0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3e99eff6a61481c0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3e99eff6a61481c0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3e99eff6a61481c0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3e99eff6a61481c0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3e99eff6a61481c0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3e99eff6a61481c0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3e99eff6a61481c0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3e99eff6a61481c0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3e99eff6a61481c0)]
    fn rust_3e99eff6a61481c0(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3e99eff6a61481c0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3e99eff6a61481c0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3E99EFF6A61481C0,
        GROUP_NAME,
        "count_rust_cannot_insert_duplicate_key_3e99eff6a61481c0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3e99eff6a61481c0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3e99eff6a61481c0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3e99eff6a61481c0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3e99eff6a61481c0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3e99eff6a61481c0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3e99eff6a61481c0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3e99eff6a61481c0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3e99eff6a61481c0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3e99eff6a61481c0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3e99eff6a61481c0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3e99eff6a61481c0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3e99eff6a61481c0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3e99eff6a61481c0)]
    fn reference_3e99eff6a61481c0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3e99eff6a61481c0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_57f1a359765bd8ed(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_57F1A359765BD8ED,
        GROUP_NAME,
        "count_rust_99_109_100_46_57f1a359765bd8ed"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_57f1a359765bd8ed)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_57f1a359765bd8ed)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_57f1a359765bd8ed)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_57f1a359765bd8ed)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_57f1a359765bd8ed)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_57f1a359765bd8ed)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_57f1a359765bd8ed)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_57f1a359765bd8ed)]
    #[bench::space_run(args = (8usize), setup = setup_rust_57f1a359765bd8ed)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_57f1a359765bd8ed)]
    #[bench::alternating(args = (10usize), setup = setup_rust_57f1a359765bd8ed)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_57f1a359765bd8ed)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_57f1a359765bd8ed)]
    fn rust_57f1a359765bd8ed(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_57f1a359765bd8ed"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_57f1a359765bd8ed(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_57F1A359765BD8ED,
        GROUP_NAME,
        "count_rust_99_109_100_46_57f1a359765bd8ed"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_57f1a359765bd8ed)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_57f1a359765bd8ed)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_57f1a359765bd8ed)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_57f1a359765bd8ed)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_57f1a359765bd8ed)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_57f1a359765bd8ed)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_57f1a359765bd8ed)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_57f1a359765bd8ed)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_57f1a359765bd8ed)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_57f1a359765bd8ed)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_57f1a359765bd8ed)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_57f1a359765bd8ed)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_57f1a359765bd8ed)]
    fn reference_57f1a359765bd8ed(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_57f1a359765bd8ed"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5bfd1dfdfcfcd465(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5BFD1DFDFCFCD465,
        GROUP_NAME,
        "count_rust_106_97_118_97_5bfd1dfdfcfcd465"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5bfd1dfdfcfcd465)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5bfd1dfdfcfcd465)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5bfd1dfdfcfcd465)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5bfd1dfdfcfcd465)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5bfd1dfdfcfcd465)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5bfd1dfdfcfcd465)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5bfd1dfdfcfcd465)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5bfd1dfdfcfcd465)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5bfd1dfdfcfcd465)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5bfd1dfdfcfcd465)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5bfd1dfdfcfcd465)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5bfd1dfdfcfcd465)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5bfd1dfdfcfcd465)]
    fn rust_5bfd1dfdfcfcd465(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5bfd1dfdfcfcd465"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5bfd1dfdfcfcd465(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5BFD1DFDFCFCD465,
        GROUP_NAME,
        "count_rust_106_97_118_97_5bfd1dfdfcfcd465"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5bfd1dfdfcfcd465)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5bfd1dfdfcfcd465)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5bfd1dfdfcfcd465)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5bfd1dfdfcfcd465)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5bfd1dfdfcfcd465)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5bfd1dfdfcfcd465)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5bfd1dfdfcfcd465)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5bfd1dfdfcfcd465)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5bfd1dfdfcfcd465)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5bfd1dfdfcfcd465)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5bfd1dfdfcfcd465)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5bfd1dfdfcfcd465)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5bfd1dfdfcfcd465)]
    fn reference_5bfd1dfdfcfcd465(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5bfd1dfdfcfcd465"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_71239d870a2d4508(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_71239D870A2D4508,
        GROUP_NAME,
        "count_rust_subtype_flash_71239d870a2d4508"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_71239d870a2d4508)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_71239d870a2d4508)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_71239d870a2d4508)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_71239d870a2d4508)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_71239d870a2d4508)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_71239d870a2d4508)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_71239d870a2d4508)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_71239d870a2d4508)]
    #[bench::space_run(args = (8usize), setup = setup_rust_71239d870a2d4508)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_71239d870a2d4508)]
    #[bench::alternating(args = (10usize), setup = setup_rust_71239d870a2d4508)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_71239d870a2d4508)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_71239d870a2d4508)]
    fn rust_71239d870a2d4508(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_71239d870a2d4508"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_71239d870a2d4508(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_71239D870A2D4508,
        GROUP_NAME,
        "count_rust_subtype_flash_71239d870a2d4508"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_71239d870a2d4508)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_71239d870a2d4508)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_71239d870a2d4508)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_71239d870a2d4508)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_71239d870a2d4508)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_71239d870a2d4508)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_71239d870a2d4508)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_71239d870a2d4508)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_71239d870a2d4508)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_71239d870a2d4508)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_71239d870a2d4508)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_71239d870a2d4508)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_71239d870a2d4508)]
    fn reference_71239d870a2d4508(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_71239d870a2d4508"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8e4ac545b4c61209(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8E4AC545B4C61209,
        GROUP_NAME,
        "count_rust_file_get_contents_https_8e4ac545b4c61209"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8e4ac545b4c61209)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8e4ac545b4c61209)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8e4ac545b4c61209)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8e4ac545b4c61209)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8e4ac545b4c61209)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8e4ac545b4c61209)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8e4ac545b4c61209)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8e4ac545b4c61209)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8e4ac545b4c61209)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8e4ac545b4c61209)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8e4ac545b4c61209)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8e4ac545b4c61209)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8e4ac545b4c61209)]
    fn rust_8e4ac545b4c61209(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8e4ac545b4c61209"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8e4ac545b4c61209(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8E4AC545B4C61209,
        GROUP_NAME,
        "count_rust_file_get_contents_https_8e4ac545b4c61209"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8e4ac545b4c61209)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8e4ac545b4c61209)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8e4ac545b4c61209)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8e4ac545b4c61209)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8e4ac545b4c61209)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8e4ac545b4c61209)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8e4ac545b4c61209)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8e4ac545b4c61209)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8e4ac545b4c61209)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8e4ac545b4c61209)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8e4ac545b4c61209)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8e4ac545b4c61209)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8e4ac545b4c61209)]
    fn reference_8e4ac545b4c61209(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8e4ac545b4c61209"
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
                criterion::BenchmarkId::new(RUST_781A0B5B7C789325.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_781a0b5b7c789325(regime);
                    bencher.iter(|| rust_781a0b5b7c789325(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_781A0B5B7C789325.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_781a0b5b7c789325(regime);
                    bencher.iter(|| reference_781a0b5b7c789325(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9C155765961A3C6E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9c155765961a3c6e(regime);
                    bencher.iter(|| rust_9c155765961a3c6e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9C155765961A3C6E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9c155765961a3c6e(regime);
                    bencher.iter(|| reference_9c155765961a3c6e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_36529C8B07C213E2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_36529c8b07c213e2(regime);
                    bencher.iter(|| rust_36529c8b07c213e2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_36529C8B07C213E2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_36529c8b07c213e2(regime);
                    bencher.iter(|| reference_36529c8b07c213e2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0CE9C395ED53D4AC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0ce9c395ed53d4ac(regime);
                    bencher.iter(|| rust_0ce9c395ed53d4ac(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0CE9C395ED53D4AC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0ce9c395ed53d4ac(regime);
                    bencher.iter(|| reference_0ce9c395ed53d4ac(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_AE6A52AD2A5275BC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ae6a52ad2a5275bc(regime);
                    bencher.iter(|| rust_ae6a52ad2a5275bc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_AE6A52AD2A5275BC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ae6a52ad2a5275bc(regime);
                    bencher.iter(|| reference_ae6a52ad2a5275bc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D418782559B2FC65.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d418782559b2fc65(regime);
                    bencher.iter(|| rust_d418782559b2fc65(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D418782559B2FC65.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d418782559b2fc65(regime);
                    bencher.iter(|| reference_d418782559b2fc65(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F4B8D536FFCA8436.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f4b8d536ffca8436(regime);
                    bencher.iter(|| rust_f4b8d536ffca8436(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F4B8D536FFCA8436.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f4b8d536ffca8436(regime);
                    bencher.iter(|| reference_f4b8d536ffca8436(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1650B16E8379BBE1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1650b16e8379bbe1(regime);
                    bencher.iter(|| rust_1650b16e8379bbe1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1650B16E8379BBE1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1650b16e8379bbe1(regime);
                    bencher.iter(|| reference_1650b16e8379bbe1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_35EDF7A4CCC29EFA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_35edf7a4ccc29efa(regime);
                    bencher.iter(|| rust_35edf7a4ccc29efa(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_35EDF7A4CCC29EFA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_35edf7a4ccc29efa(regime);
                    bencher.iter(|| reference_35edf7a4ccc29efa(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_87C471DA6D310D72.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_87c471da6d310d72(regime);
                    bencher.iter(|| rust_87c471da6d310d72(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_87C471DA6D310D72.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_87c471da6d310d72(regime);
                    bencher.iter(|| reference_87c471da6d310d72(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6CABF2049A426AE1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6cabf2049a426ae1(regime);
                    bencher.iter(|| rust_6cabf2049a426ae1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6CABF2049A426AE1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6cabf2049a426ae1(regime);
                    bencher.iter(|| reference_6cabf2049a426ae1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C689D1F66A398374.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c689d1f66a398374(regime);
                    bencher.iter(|| rust_c689d1f66a398374(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C689D1F66A398374.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c689d1f66a398374(regime);
                    bencher.iter(|| reference_c689d1f66a398374(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1857F023556D966C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1857f023556d966c(regime);
                    bencher.iter(|| rust_1857f023556d966c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1857F023556D966C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1857f023556d966c(regime);
                    bencher.iter(|| reference_1857f023556d966c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D857990F4CF95B7A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d857990f4cf95b7a(regime);
                    bencher.iter(|| rust_d857990f4cf95b7a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D857990F4CF95B7A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d857990f4cf95b7a(regime);
                    bencher.iter(|| reference_d857990f4cf95b7a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4A6429AE3BEE7D36.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4a6429ae3bee7d36(regime);
                    bencher.iter(|| rust_4a6429ae3bee7d36(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4A6429AE3BEE7D36.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4a6429ae3bee7d36(regime);
                    bencher.iter(|| reference_4a6429ae3bee7d36(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B6E3CC8AC5A9A625.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b6e3cc8ac5a9a625(regime);
                    bencher.iter(|| rust_b6e3cc8ac5a9a625(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B6E3CC8AC5A9A625.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b6e3cc8ac5a9a625(regime);
                    bencher.iter(|| reference_b6e3cc8ac5a9a625(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_069657F27AEE80ED.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_069657f27aee80ed(regime);
                    bencher.iter(|| rust_069657f27aee80ed(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_069657F27AEE80ED.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_069657f27aee80ed(regime);
                    bencher.iter(|| reference_069657f27aee80ed(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_27D374A16CEA2EAD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_27d374a16cea2ead(regime);
                    bencher.iter(|| rust_27d374a16cea2ead(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_27D374A16CEA2EAD.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_27d374a16cea2ead(regime);
                    bencher.iter(|| reference_27d374a16cea2ead(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_64540B1A03E408E9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_64540b1a03e408e9(regime);
                    bencher.iter(|| rust_64540b1a03e408e9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_64540B1A03E408E9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_64540b1a03e408e9(regime);
                    bencher.iter(|| reference_64540b1a03e408e9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_72FDD32A759F2ECD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_72fdd32a759f2ecd(regime);
                    bencher.iter(|| rust_72fdd32a759f2ecd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_72FDD32A759F2ECD.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_72fdd32a759f2ecd(regime);
                    bencher.iter(|| reference_72fdd32a759f2ecd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_78796B10D3582A09.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_78796b10d3582a09(regime);
                    bencher.iter(|| rust_78796b10d3582a09(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_78796B10D3582A09.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_78796b10d3582a09(regime);
                    bencher.iter(|| reference_78796b10d3582a09(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_939E554FE58EC118.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_939e554fe58ec118(regime);
                    bencher.iter(|| rust_939e554fe58ec118(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_939E554FE58EC118.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_939e554fe58ec118(regime);
                    bencher.iter(|| reference_939e554fe58ec118(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B87C56434537ABD0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b87c56434537abd0(regime);
                    bencher.iter(|| rust_b87c56434537abd0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B87C56434537ABD0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b87c56434537abd0(regime);
                    bencher.iter(|| reference_b87c56434537abd0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CA2D3973EF180097.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ca2d3973ef180097(regime);
                    bencher.iter(|| rust_ca2d3973ef180097(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CA2D3973EF180097.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ca2d3973ef180097(regime);
                    bencher.iter(|| reference_ca2d3973ef180097(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1C857D844235707B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1c857d844235707b(regime);
                    bencher.iter(|| rust_1c857d844235707b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1C857D844235707B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1c857d844235707b(regime);
                    bencher.iter(|| reference_1c857d844235707b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0FFF931E4E6ACC39.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0fff931e4e6acc39(regime);
                    bencher.iter(|| rust_0fff931e4e6acc39(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0FFF931E4E6ACC39.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0fff931e4e6acc39(regime);
                    bencher.iter(|| reference_0fff931e4e6acc39(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_286111430DFE8A31.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_286111430dfe8a31(regime);
                    bencher.iter(|| rust_286111430dfe8a31(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_286111430DFE8A31.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_286111430dfe8a31(regime);
                    bencher.iter(|| reference_286111430dfe8a31(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3E99EFF6A61481C0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3e99eff6a61481c0(regime);
                    bencher.iter(|| rust_3e99eff6a61481c0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3E99EFF6A61481C0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3e99eff6a61481c0(regime);
                    bencher.iter(|| reference_3e99eff6a61481c0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_57F1A359765BD8ED.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_57f1a359765bd8ed(regime);
                    bencher.iter(|| rust_57f1a359765bd8ed(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_57F1A359765BD8ED.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_57f1a359765bd8ed(regime);
                    bencher.iter(|| reference_57f1a359765bd8ed(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5BFD1DFDFCFCD465.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5bfd1dfdfcfcd465(regime);
                    bencher.iter(|| rust_5bfd1dfdfcfcd465(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5BFD1DFDFCFCD465.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5bfd1dfdfcfcd465(regime);
                    bencher.iter(|| reference_5bfd1dfdfcfcd465(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_71239D870A2D4508.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_71239d870a2d4508(regime);
                    bencher.iter(|| rust_71239d870a2d4508(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_71239D870A2D4508.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_71239d870a2d4508(regime);
                    bencher.iter(|| reference_71239d870a2d4508(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8E4AC545B4C61209.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8e4ac545b4c61209(regime);
                    bencher.iter(|| rust_8e4ac545b4c61209(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8E4AC545B4C61209.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8e4ac545b4c61209(regime);
                    bencher.iter(|| reference_8e4ac545b4c61209(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [RUST_781A0B5B7C789325 , REFERENCE_781A0B5B7C789325 , RUST_9C155765961A3C6E , REFERENCE_9C155765961A3C6E , RUST_36529C8B07C213E2 , REFERENCE_36529C8B07C213E2 , RUST_0CE9C395ED53D4AC , REFERENCE_0CE9C395ED53D4AC , RUST_AE6A52AD2A5275BC , REFERENCE_AE6A52AD2A5275BC , RUST_D418782559B2FC65 , REFERENCE_D418782559B2FC65 , RUST_F4B8D536FFCA8436 , REFERENCE_F4B8D536FFCA8436 , RUST_1650B16E8379BBE1 , REFERENCE_1650B16E8379BBE1 , RUST_35EDF7A4CCC29EFA , REFERENCE_35EDF7A4CCC29EFA , RUST_87C471DA6D310D72 , REFERENCE_87C471DA6D310D72 , RUST_6CABF2049A426AE1 , REFERENCE_6CABF2049A426AE1 , RUST_C689D1F66A398374 , REFERENCE_C689D1F66A398374 , RUST_1857F023556D966C , REFERENCE_1857F023556D966C , RUST_D857990F4CF95B7A , REFERENCE_D857990F4CF95B7A , RUST_4A6429AE3BEE7D36 , REFERENCE_4A6429AE3BEE7D36 , RUST_B6E3CC8AC5A9A625 , REFERENCE_B6E3CC8AC5A9A625 , RUST_069657F27AEE80ED , REFERENCE_069657F27AEE80ED , RUST_27D374A16CEA2EAD , REFERENCE_27D374A16CEA2EAD , RUST_64540B1A03E408E9 , REFERENCE_64540B1A03E408E9 , RUST_72FDD32A759F2ECD , REFERENCE_72FDD32A759F2ECD , RUST_78796B10D3582A09 , REFERENCE_78796B10D3582A09 , RUST_939E554FE58EC118 , REFERENCE_939E554FE58EC118 , RUST_B87C56434537ABD0 , REFERENCE_B87C56434537ABD0 , RUST_CA2D3973EF180097 , REFERENCE_CA2D3973EF180097 , RUST_1C857D844235707B , REFERENCE_1C857D844235707B , RUST_0FFF931E4E6ACC39 , REFERENCE_0FFF931E4E6ACC39 , RUST_286111430DFE8A31 , REFERENCE_286111430DFE8A31 , RUST_3E99EFF6A61481C0 , REFERENCE_3E99EFF6A61481C0 , RUST_57F1A359765BD8ED , REFERENCE_57F1A359765BD8ED , RUST_5BFD1DFDFCFCD465 , REFERENCE_5BFD1DFDFCFCD465 , RUST_71239D870A2D4508 , REFERENCE_71239D870A2D4508 , RUST_8E4AC545B4C61209 , REFERENCE_8E4AC545B4C61209] , } , } ,);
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
