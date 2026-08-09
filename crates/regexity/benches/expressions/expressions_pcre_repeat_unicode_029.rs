//! Count workloads for related pcre expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_pcre_repeat_unicode_029";
regexity::regex!(Native0, "\\(.*Mac OS 8.*\\)", dialect = Pcre);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "\\(.*Mac OS 8.*\\)", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(Native1, "IconFile\\s*=\\s*http", dialect = Pcre);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "IconFile\\s*=\\s*http", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(Native2, "\\(.*OpenBSD.*\\)", dialect = Pcre);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, "\\(.*OpenBSD.*\\)", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(Native3, "file=[^&]*\\x60[^&]*\\x60", dialect = Pcre);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Rust3, "file=[^&]*\\x60[^&]*\\x60", dialect = Rust);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(Native4, "xlink:href\\s*=\\s*\\x22\\|", dialect = Pcre);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Rust4, "xlink:href\\s*=\\s*\\x22\\|", dialect = Rust);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(Native5, "\\(.*Windows NT 6\\.3.*\\)", dialect = Pcre);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Rust5, "\\(.*Windows NT 6\\.3.*\\)", dialect = Rust);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(Native6, "\\(.*Windows NT 10\\.0.*\\)", dialect = Pcre);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Rust6, "\\(.*Windows NT 10\\.0.*\\)", dialect = Rust);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(Native7, "\\(.*SunOS 5.*\\)", dialect = Pcre);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Rust7, "\\(.*SunOS 5.*\\)", dialect = Rust);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(Native8, "\\(.*OS\\/2.*\\)", dialect = Pcre);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Rust8, "\\(.*OS\\/2.*\\)", dialect = Rust);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(Native9, "\\(.*MIPS.*\\)", dialect = Pcre);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Rust9, "\\(.*MIPS.*\\)", dialect = Rust);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(Native10, "\\(.*PowerPC.*\\)", dialect = Pcre);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Rust10, "\\(.*PowerPC.*\\)", dialect = Rust);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(Native11, "\\(.*x86_64.*\\)", dialect = Pcre);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Rust11, "\\(.*x86_64.*\\)", dialect = Rust);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(Native12, "\\(.*amd64.*\\)", dialect = Pcre);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Rust12, "\\(.*amd64.*\\)", dialect = Rust);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(Native13, "\\(.*9000.*\\)", dialect = Pcre);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(Rust13, "\\(.*9000.*\\)", dialect = Rust);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(Native14, "\\(.*Windows NT 6\\.0.*\\)", dialect = Pcre);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(Rust14, "\\(.*Windows NT 6\\.0.*\\)", dialect = Rust);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(Native15, "\\(.*Windows 2000.*\\)", dialect = Pcre);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Rust15, "\\(.*Windows 2000.*\\)", dialect = Rust);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(Native16, "\\(.*16bit.*\\)", dialect = Pcre);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(Rust16, "\\(.*16bit.*\\)", dialect = Rust);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(Native17, "\\(.*IRIX.*\\)", dialect = Pcre);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(Rust17, "\\(.*IRIX.*\\)", dialect = Rust);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(Native18, "\\(.*Windows XP.*\\)", dialect = Pcre);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(Rust18, "\\(.*Windows XP.*\\)", dialect = Rust);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(Native19, "\\(.*IA64.*\\)", dialect = Pcre);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(Rust19, "\\(.*IA64.*\\)", dialect = Rust);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(Native20, "\\(.*Android.*\\)", dialect = Pcre);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(Rust20, "\\(.*Android.*\\)", dialect = Rust);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(Native21, "\\(.*WOW64.*\\)", dialect = Pcre);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(Rust21, "\\(.*WOW64.*\\)", dialect = Rust);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(Native22, "\\(.*Mac OS X.*\\)", dialect = Pcre);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(Rust22, "\\(.*Mac OS X.*\\)", dialect = Rust);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(Native23, "\\(.*Win.*9[8x].*4\\.9.*\\)", dialect = Pcre);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(Rust23, "\\(.*Win.*9[8x].*4\\.9.*\\)", dialect = Rust);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(
    Native24,
    "\\x22options\\x22\\s*:\\s*\\x22O:\\d+:",
    dialect = Pcre
);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(
    Rust24,
    "\\x22options\\x22\\s*:\\s*\\x22O:\\d+:",
    dialect = Rust
);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(
    Native25,
    "===[^\\n]*Liquid.*index\\.liquid</tt>[^\\n]*",
    dialect = Pcre
);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(
    Rust25,
    "===[^\\n]*Liquid.*index\\.liquid</tt>[^\\n]*",
    dialect = Rust
);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(Native26, "#.*link\\s*=\\s*\\S+/(\\S+)", dialect = Pcre);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(Rust26, "#.*link\\s*=\\s*\\S+/(\\S+)", dialect = Rust);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(Native27, "\\(.*Windows CE.*PPC.*\\)", dialect = Pcre);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(Rust27, "\\(.*Windows CE.*PPC.*\\)", dialect = Rust);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(Native28, "\\(.*SunOS.*i86pc.*\\)", dialect = Pcre);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(Rust28, "\\(.*SunOS.*i86pc.*\\)", dialect = Rust);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(Native29, "\\(.*Mac.*PowerPC.*\\)", dialect = Pcre);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(Rust29, "\\(.*Mac.*PowerPC.*\\)", dialect = Rust);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(Native30, "\\(.*Intel.*Mac OS X.*\\)", dialect = Pcre);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(Rust30, "\\(.*Intel.*Mac OS X.*\\)", dialect = Rust);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(Native31, "\\(.*Mac.*PPC.*\\)", dialect = Pcre);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(Rust31, "\\(.*Mac.*PPC.*\\)", dialect = Rust);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 6427usize,
        id: "bca46a6d3697bf21",
        pattern: "\\(.*Mac OS 8.*\\)",
        engine: "Perl Regexp",
        url: "https://github.com/bugzilla/bugzilla/blob/5756ec67b506c20ff4b2c32d80e6fcf35e536b76/Bugzilla/UserAgent.pm",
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
        index: 4909usize,
        id: "bd530042d57f1fef",
        pattern: "IconFile\\s*=\\s*http",
        engine: "YARA regex",
        url: "https://github.com/Neo23x0/signature-base/blob/e737ebd96c27a52ee99485d4d3e02e9c256d1d3a/yara/gen_url_persitence.yar",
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
        index: 6450usize,
        id: "c0735f5a69b6bedd",
        pattern: "\\(.*OpenBSD.*\\)",
        engine: "Perl Regexp",
        url: "https://github.com/bugzilla/bugzilla/blob/5756ec67b506c20ff4b2c32d80e6fcf35e536b76/Bugzilla/UserAgent.pm",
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
        index: 13275usize,
        id: "c51762343a0cdc3a",
        pattern: "file=[^&]*\\x60[^&]*\\x60",
        engine: "Suricata PCRE",
        url: "https://github.com/ptresearch/AttackDetection/blob/c97fab325bba4baaf7a80d1c2e398ffe7161a163/FreePBX_13_14_rce/FreePBX_13_14_rce.rules",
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
        index: 13923usize,
        id: "c5d3e3d04aff4f73",
        pattern: "xlink:href\\s*=\\s*\\x22\\|",
        engine: "Suricata PCRE",
        url: "https://github.com/ptresearch/AttackDetection/blob/c97fab325bba4baaf7a80d1c2e398ffe7161a163/GraphicsMagick_shell_vulnerability/GraphicsMagick.rules",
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
        index: 6484usize,
        id: "c932f21d402380a6",
        pattern: "\\(.*Windows NT 6\\.3.*\\)",
        engine: "Perl Regexp",
        url: "https://github.com/bugzilla/bugzilla/blob/5756ec67b506c20ff4b2c32d80e6fcf35e536b76/Bugzilla/UserAgent.pm",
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
        index: 6477usize,
        id: "cf4698dff2c34d02",
        pattern: "\\(.*Windows NT 10\\.0.*\\)",
        engine: "Perl Regexp",
        url: "https://github.com/bugzilla/bugzilla/blob/5756ec67b506c20ff4b2c32d80e6fcf35e536b76/Bugzilla/UserAgent.pm",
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
        index: 6453usize,
        id: "d01552e50f01af0b",
        pattern: "\\(.*SunOS 5.*\\)",
        engine: "Perl Regexp",
        url: "https://github.com/bugzilla/bugzilla/blob/5756ec67b506c20ff4b2c32d80e6fcf35e536b76/Bugzilla/UserAgent.pm",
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
        index: 6449usize,
        id: "d51e53eaf1dd5fd7",
        pattern: "\\(.*OS\\/2.*\\)",
        engine: "Perl Regexp",
        url: "https://github.com/bugzilla/bugzilla/blob/5756ec67b506c20ff4b2c32d80e6fcf35e536b76/Bugzilla/UserAgent.pm",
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
        index: 6426usize,
        id: "d569c58c6cf2ddb5",
        pattern: "\\(.*MIPS.*\\)",
        engine: "Perl Regexp",
        url: "https://github.com/bugzilla/bugzilla/blob/5756ec67b506c20ff4b2c32d80e6fcf35e536b76/Bugzilla/UserAgent.pm",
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
        index: 6451usize,
        id: "d767b73825f1bfc0",
        pattern: "\\(.*PowerPC.*\\)",
        engine: "Perl Regexp",
        url: "https://github.com/bugzilla/bugzilla/blob/5756ec67b506c20ff4b2c32d80e6fcf35e536b76/Bugzilla/UserAgent.pm",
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
        index: 6498usize,
        id: "d8aade0c20f47cff",
        pattern: "\\(.*x86_64.*\\)",
        engine: "Perl Regexp",
        url: "https://github.com/bugzilla/bugzilla/blob/5756ec67b506c20ff4b2c32d80e6fcf35e536b76/Bugzilla/UserAgent.pm",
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
        index: 6493usize,
        id: "df9e0a262d396764",
        pattern: "\\(.*amd64.*\\)",
        engine: "Perl Regexp",
        url: "https://github.com/bugzilla/bugzilla/blob/5756ec67b506c20ff4b2c32d80e6fcf35e536b76/Bugzilla/UserAgent.pm",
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
        index: 6413usize,
        id: "e10759b60887f87b",
        pattern: "\\(.*9000.*\\)",
        engine: "Perl Regexp",
        url: "https://github.com/bugzilla/bugzilla/blob/5756ec67b506c20ff4b2c32d80e6fcf35e536b76/Bugzilla/UserAgent.pm",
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
        index: 6481usize,
        id: "e2b51c01d88fe8af",
        pattern: "\\(.*Windows NT 6\\.0.*\\)",
        engine: "Perl Regexp",
        url: "https://github.com/bugzilla/bugzilla/blob/5756ec67b506c20ff4b2c32d80e6fcf35e536b76/Bugzilla/UserAgent.pm",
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
        index: 6474usize,
        id: "e39ff8b2b97b7d4b",
        pattern: "\\(.*Windows 2000.*\\)",
        engine: "Perl Regexp",
        url: "https://github.com/bugzilla/bugzilla/blob/5756ec67b506c20ff4b2c32d80e6fcf35e536b76/Bugzilla/UserAgent.pm",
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
        index: 6410usize,
        id: "e52c1046cf6f4e26",
        pattern: "\\(.*16bit.*\\)",
        engine: "Perl Regexp",
        url: "https://github.com/bugzilla/bugzilla/blob/5756ec67b506c20ff4b2c32d80e6fcf35e536b76/Bugzilla/UserAgent.pm",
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
        index: 6422usize,
        id: "ec87cd335d742868",
        pattern: "\\(.*IRIX.*\\)",
        engine: "Perl Regexp",
        url: "https://github.com/bugzilla/bugzilla/blob/5756ec67b506c20ff4b2c32d80e6fcf35e536b76/Bugzilla/UserAgent.pm",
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
        index: 6486usize,
        id: "ecafacd58e35b3ad",
        pattern: "\\(.*Windows XP.*\\)",
        engine: "Perl Regexp",
        url: "https://github.com/bugzilla/bugzilla/blob/5756ec67b506c20ff4b2c32d80e6fcf35e536b76/Bugzilla/UserAgent.pm",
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
        index: 6421usize,
        id: "f5f5d26c3e8f89ba",
        pattern: "\\(.*IA64.*\\)",
        engine: "Perl Regexp",
        url: "https://github.com/bugzilla/bugzilla/blob/5756ec67b506c20ff4b2c32d80e6fcf35e536b76/Bugzilla/UserAgent.pm",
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
        index: 6415usize,
        id: "f76a24b17d48186b",
        pattern: "\\(.*Android.*\\)",
        engine: "Perl Regexp",
        url: "https://github.com/bugzilla/bugzilla/blob/5756ec67b506c20ff4b2c32d80e6fcf35e536b76/Bugzilla/UserAgent.pm",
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
        index: 6464usize,
        id: "f8cdace93b1089cd",
        pattern: "\\(.*WOW64.*\\)",
        engine: "Perl Regexp",
        url: "https://github.com/bugzilla/bugzilla/blob/5756ec67b506c20ff4b2c32d80e6fcf35e536b76/Bugzilla/UserAgent.pm",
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
        index: 6442usize,
        id: "fb148731e01a5901",
        pattern: "\\(.*Mac OS X.*\\)",
        engine: "Perl Regexp",
        url: "https://github.com/bugzilla/bugzilla/blob/5756ec67b506c20ff4b2c32d80e6fcf35e536b76/Bugzilla/UserAgent.pm",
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
        index: 6472usize,
        id: "793daaf24afa33f6",
        pattern: "\\(.*Win.*9[8x].*4\\.9.*\\)",
        engine: "Perl Regexp",
        url: "https://github.com/bugzilla/bugzilla/blob/5756ec67b506c20ff4b2c32d80e6fcf35e536b76/Bugzilla/UserAgent.pm",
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
        index: 8417usize,
        id: "a0b057a7e227339d",
        pattern: "\\x22options\\x22\\s*:\\s*\\x22O:\\d+:",
        engine: "Suricata PCRE",
        url: "https://github.com/ptresearch/AttackDetection/blob/c97fab325bba4baaf7a80d1c2e398ffe7161a163/CVE-2019-6340/cve-2019-6340.rules",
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
        index: 4492usize,
        id: "4922e222169de6ad",
        pattern: "===[^\\n]*Liquid.*index\\.liquid</tt>[^\\n]*",
        engine: "Ruby Onigmo",
        url: "https://github.com/sinatra/sinatra/blob/cb22afd7902b566b6eaba6c4ea89739494a65d12/Rakefile",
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
        index: 321usize,
        id: "dc562958bcb7080d",
        pattern: "#.*link\\s*=\\s*\\S+/(\\S+)",
        engine: "Perl Regexp",
        url: "https://github.com/Perl/perl5/blob/5471ee4780a9d8b494a14df68e23d585ed0a6166/installman",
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
        index: 6475usize,
        id: "0e3f4040e77d452c",
        pattern: "\\(.*Windows CE.*PPC.*\\)",
        engine: "Perl Regexp",
        url: "https://github.com/bugzilla/bugzilla/blob/5756ec67b506c20ff4b2c32d80e6fcf35e536b76/Bugzilla/UserAgent.pm",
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
        index: 6462usize,
        id: "110afd1af1bd9fee",
        pattern: "\\(.*SunOS.*i86pc.*\\)",
        engine: "Perl Regexp",
        url: "https://github.com/bugzilla/bugzilla/blob/5756ec67b506c20ff4b2c32d80e6fcf35e536b76/Bugzilla/UserAgent.pm",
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
        index: 6446usize,
        id: "41d13dfaeb68ff1f",
        pattern: "\\(.*Mac.*PowerPC.*\\)",
        engine: "Perl Regexp",
        url: "https://github.com/bugzilla/bugzilla/blob/5756ec67b506c20ff4b2c32d80e6fcf35e536b76/Bugzilla/UserAgent.pm",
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
        index: 6423usize,
        id: "4766568f6a9b1d23",
        pattern: "\\(.*Intel.*Mac OS X.*\\)",
        engine: "Perl Regexp",
        url: "https://github.com/bugzilla/bugzilla/blob/5756ec67b506c20ff4b2c32d80e6fcf35e536b76/Bugzilla/UserAgent.pm",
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
        index: 6445usize,
        id: "4bbf1e9378d4ed1e",
        pattern: "\\(.*Mac.*PPC.*\\)",
        engine: "Perl Regexp",
        url: "https://github.com/bugzilla/bugzilla/blob/5756ec67b506c20ff4b2c32d80e6fcf35e536b76/Bugzilla/UserAgent.pm",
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
    fn setup_rust_bca46a6d3697bf21(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_BCA46A6D3697BF21,
        GROUP_NAME,
        "count_rust_mac_os_8_bca46a6d3697bf21"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_bca46a6d3697bf21)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_bca46a6d3697bf21)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_bca46a6d3697bf21)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_bca46a6d3697bf21)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_bca46a6d3697bf21)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_bca46a6d3697bf21)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_bca46a6d3697bf21)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_bca46a6d3697bf21)]
    #[bench::space_run(args = (8usize), setup = setup_rust_bca46a6d3697bf21)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_bca46a6d3697bf21)]
    #[bench::alternating(args = (10usize), setup = setup_rust_bca46a6d3697bf21)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_bca46a6d3697bf21)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_bca46a6d3697bf21)]
    fn rust_bca46a6d3697bf21(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_bca46a6d3697bf21"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_bca46a6d3697bf21(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BCA46A6D3697BF21,
        GROUP_NAME,
        "count_rust_mac_os_8_bca46a6d3697bf21"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_bca46a6d3697bf21)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_bca46a6d3697bf21)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_bca46a6d3697bf21)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_bca46a6d3697bf21)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_bca46a6d3697bf21)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_bca46a6d3697bf21)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_bca46a6d3697bf21)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_bca46a6d3697bf21)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_bca46a6d3697bf21)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_bca46a6d3697bf21)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_bca46a6d3697bf21)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_bca46a6d3697bf21)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_bca46a6d3697bf21)]
    fn reference_bca46a6d3697bf21(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_bca46a6d3697bf21"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_bd530042d57f1fef(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_BD530042D57F1FEF,
        GROUP_NAME,
        "count_rust_iconfile_s_s_http_bd530042d57f1fef"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_bd530042d57f1fef)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_bd530042d57f1fef)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_bd530042d57f1fef)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_bd530042d57f1fef)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_bd530042d57f1fef)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_bd530042d57f1fef)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_bd530042d57f1fef)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_bd530042d57f1fef)]
    #[bench::space_run(args = (8usize), setup = setup_rust_bd530042d57f1fef)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_bd530042d57f1fef)]
    #[bench::alternating(args = (10usize), setup = setup_rust_bd530042d57f1fef)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_bd530042d57f1fef)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_bd530042d57f1fef)]
    fn rust_bd530042d57f1fef(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_bd530042d57f1fef"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_bd530042d57f1fef(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BD530042D57F1FEF,
        GROUP_NAME,
        "count_rust_iconfile_s_s_http_bd530042d57f1fef"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_bd530042d57f1fef)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_bd530042d57f1fef)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_bd530042d57f1fef)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_bd530042d57f1fef)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_bd530042d57f1fef)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_bd530042d57f1fef)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_bd530042d57f1fef)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_bd530042d57f1fef)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_bd530042d57f1fef)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_bd530042d57f1fef)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_bd530042d57f1fef)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_bd530042d57f1fef)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_bd530042d57f1fef)]
    fn reference_bd530042d57f1fef(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_bd530042d57f1fef"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c0735f5a69b6bedd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C0735F5A69B6BEDD,
        GROUP_NAME,
        "count_rust_openbsd_c0735f5a69b6bedd"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c0735f5a69b6bedd)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c0735f5a69b6bedd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c0735f5a69b6bedd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c0735f5a69b6bedd)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c0735f5a69b6bedd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c0735f5a69b6bedd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c0735f5a69b6bedd)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c0735f5a69b6bedd)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c0735f5a69b6bedd)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c0735f5a69b6bedd)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c0735f5a69b6bedd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c0735f5a69b6bedd)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c0735f5a69b6bedd)]
    fn rust_c0735f5a69b6bedd(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c0735f5a69b6bedd"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c0735f5a69b6bedd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C0735F5A69B6BEDD,
        GROUP_NAME,
        "count_rust_openbsd_c0735f5a69b6bedd"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c0735f5a69b6bedd)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c0735f5a69b6bedd)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c0735f5a69b6bedd)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c0735f5a69b6bedd)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c0735f5a69b6bedd)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c0735f5a69b6bedd)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c0735f5a69b6bedd)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c0735f5a69b6bedd)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c0735f5a69b6bedd)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c0735f5a69b6bedd)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c0735f5a69b6bedd)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c0735f5a69b6bedd)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c0735f5a69b6bedd)]
    fn reference_c0735f5a69b6bedd(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c0735f5a69b6bedd"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c51762343a0cdc3a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C51762343A0CDC3A,
        GROUP_NAME,
        "count_rust_file_x60_x60_c51762343a0cdc3a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c51762343a0cdc3a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c51762343a0cdc3a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c51762343a0cdc3a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c51762343a0cdc3a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c51762343a0cdc3a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c51762343a0cdc3a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c51762343a0cdc3a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c51762343a0cdc3a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c51762343a0cdc3a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c51762343a0cdc3a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c51762343a0cdc3a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c51762343a0cdc3a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c51762343a0cdc3a)]
    fn rust_c51762343a0cdc3a(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c51762343a0cdc3a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c51762343a0cdc3a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C51762343A0CDC3A,
        GROUP_NAME,
        "count_rust_file_x60_x60_c51762343a0cdc3a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c51762343a0cdc3a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c51762343a0cdc3a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c51762343a0cdc3a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c51762343a0cdc3a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c51762343a0cdc3a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c51762343a0cdc3a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c51762343a0cdc3a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c51762343a0cdc3a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c51762343a0cdc3a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c51762343a0cdc3a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c51762343a0cdc3a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c51762343a0cdc3a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c51762343a0cdc3a)]
    fn reference_c51762343a0cdc3a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c51762343a0cdc3a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c5d3e3d04aff4f73(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C5D3E3D04AFF4F73,
        GROUP_NAME,
        "count_rust_xlink_href_s_s_c5d3e3d04aff4f73"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c5d3e3d04aff4f73)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c5d3e3d04aff4f73)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c5d3e3d04aff4f73)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c5d3e3d04aff4f73)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c5d3e3d04aff4f73)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c5d3e3d04aff4f73)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c5d3e3d04aff4f73)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c5d3e3d04aff4f73)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c5d3e3d04aff4f73)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c5d3e3d04aff4f73)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c5d3e3d04aff4f73)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c5d3e3d04aff4f73)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c5d3e3d04aff4f73)]
    fn rust_c5d3e3d04aff4f73(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c5d3e3d04aff4f73"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c5d3e3d04aff4f73(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C5D3E3D04AFF4F73,
        GROUP_NAME,
        "count_rust_xlink_href_s_s_c5d3e3d04aff4f73"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c5d3e3d04aff4f73)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c5d3e3d04aff4f73)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c5d3e3d04aff4f73)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c5d3e3d04aff4f73)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c5d3e3d04aff4f73)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c5d3e3d04aff4f73)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c5d3e3d04aff4f73)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c5d3e3d04aff4f73)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c5d3e3d04aff4f73)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c5d3e3d04aff4f73)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c5d3e3d04aff4f73)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c5d3e3d04aff4f73)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c5d3e3d04aff4f73)]
    fn reference_c5d3e3d04aff4f73(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c5d3e3d04aff4f73"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c932f21d402380a6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C932F21D402380A6,
        GROUP_NAME,
        "count_rust_windows_nt_6_3_c932f21d402380a6"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c932f21d402380a6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c932f21d402380a6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c932f21d402380a6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c932f21d402380a6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c932f21d402380a6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c932f21d402380a6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c932f21d402380a6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c932f21d402380a6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c932f21d402380a6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c932f21d402380a6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c932f21d402380a6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c932f21d402380a6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c932f21d402380a6)]
    fn rust_c932f21d402380a6(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c932f21d402380a6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c932f21d402380a6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C932F21D402380A6,
        GROUP_NAME,
        "count_rust_windows_nt_6_3_c932f21d402380a6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c932f21d402380a6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c932f21d402380a6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c932f21d402380a6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c932f21d402380a6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c932f21d402380a6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c932f21d402380a6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c932f21d402380a6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c932f21d402380a6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c932f21d402380a6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c932f21d402380a6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c932f21d402380a6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c932f21d402380a6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c932f21d402380a6)]
    fn reference_c932f21d402380a6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c932f21d402380a6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_cf4698dff2c34d02(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_CF4698DFF2C34D02,
        GROUP_NAME,
        "count_rust_windows_nt_10_0_cf4698dff2c34d02"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_cf4698dff2c34d02)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_cf4698dff2c34d02)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_cf4698dff2c34d02)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_cf4698dff2c34d02)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_cf4698dff2c34d02)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_cf4698dff2c34d02)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_cf4698dff2c34d02)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_cf4698dff2c34d02)]
    #[bench::space_run(args = (8usize), setup = setup_rust_cf4698dff2c34d02)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_cf4698dff2c34d02)]
    #[bench::alternating(args = (10usize), setup = setup_rust_cf4698dff2c34d02)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_cf4698dff2c34d02)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_cf4698dff2c34d02)]
    fn rust_cf4698dff2c34d02(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_cf4698dff2c34d02"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_cf4698dff2c34d02(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CF4698DFF2C34D02,
        GROUP_NAME,
        "count_rust_windows_nt_10_0_cf4698dff2c34d02"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_cf4698dff2c34d02)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_cf4698dff2c34d02)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_cf4698dff2c34d02)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_cf4698dff2c34d02)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_cf4698dff2c34d02)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_cf4698dff2c34d02)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_cf4698dff2c34d02)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_cf4698dff2c34d02)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_cf4698dff2c34d02)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_cf4698dff2c34d02)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_cf4698dff2c34d02)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_cf4698dff2c34d02)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_cf4698dff2c34d02)]
    fn reference_cf4698dff2c34d02(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_cf4698dff2c34d02"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d01552e50f01af0b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D01552E50F01AF0B,
        GROUP_NAME,
        "count_rust_sunos_5_d01552e50f01af0b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d01552e50f01af0b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d01552e50f01af0b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d01552e50f01af0b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d01552e50f01af0b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d01552e50f01af0b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d01552e50f01af0b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d01552e50f01af0b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d01552e50f01af0b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d01552e50f01af0b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d01552e50f01af0b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d01552e50f01af0b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d01552e50f01af0b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d01552e50f01af0b)]
    fn rust_d01552e50f01af0b(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d01552e50f01af0b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d01552e50f01af0b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D01552E50F01AF0B,
        GROUP_NAME,
        "count_rust_sunos_5_d01552e50f01af0b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d01552e50f01af0b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d01552e50f01af0b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d01552e50f01af0b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d01552e50f01af0b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d01552e50f01af0b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d01552e50f01af0b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d01552e50f01af0b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d01552e50f01af0b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d01552e50f01af0b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d01552e50f01af0b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d01552e50f01af0b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d01552e50f01af0b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d01552e50f01af0b)]
    fn reference_d01552e50f01af0b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d01552e50f01af0b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d51e53eaf1dd5fd7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_D51E53EAF1DD5FD7, GROUP_NAME, "count_rust_os_2_d51e53eaf1dd5fd7")]
    #[bench::empty(args = (0usize), setup = setup_rust_d51e53eaf1dd5fd7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d51e53eaf1dd5fd7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d51e53eaf1dd5fd7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d51e53eaf1dd5fd7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d51e53eaf1dd5fd7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d51e53eaf1dd5fd7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d51e53eaf1dd5fd7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d51e53eaf1dd5fd7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d51e53eaf1dd5fd7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d51e53eaf1dd5fd7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d51e53eaf1dd5fd7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d51e53eaf1dd5fd7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d51e53eaf1dd5fd7)]
    fn rust_d51e53eaf1dd5fd7(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d51e53eaf1dd5fd7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d51e53eaf1dd5fd7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D51E53EAF1DD5FD7,
        GROUP_NAME,
        "count_rust_os_2_d51e53eaf1dd5fd7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d51e53eaf1dd5fd7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d51e53eaf1dd5fd7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d51e53eaf1dd5fd7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d51e53eaf1dd5fd7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d51e53eaf1dd5fd7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d51e53eaf1dd5fd7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d51e53eaf1dd5fd7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d51e53eaf1dd5fd7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d51e53eaf1dd5fd7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d51e53eaf1dd5fd7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d51e53eaf1dd5fd7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d51e53eaf1dd5fd7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d51e53eaf1dd5fd7)]
    fn reference_d51e53eaf1dd5fd7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d51e53eaf1dd5fd7"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d569c58c6cf2ddb5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_D569C58C6CF2DDB5, GROUP_NAME, "count_rust_mips_d569c58c6cf2ddb5")]
    #[bench::empty(args = (0usize), setup = setup_rust_d569c58c6cf2ddb5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d569c58c6cf2ddb5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d569c58c6cf2ddb5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d569c58c6cf2ddb5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d569c58c6cf2ddb5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d569c58c6cf2ddb5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d569c58c6cf2ddb5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d569c58c6cf2ddb5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d569c58c6cf2ddb5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d569c58c6cf2ddb5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d569c58c6cf2ddb5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d569c58c6cf2ddb5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d569c58c6cf2ddb5)]
    fn rust_d569c58c6cf2ddb5(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d569c58c6cf2ddb5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d569c58c6cf2ddb5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D569C58C6CF2DDB5,
        GROUP_NAME,
        "count_rust_mips_d569c58c6cf2ddb5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d569c58c6cf2ddb5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d569c58c6cf2ddb5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d569c58c6cf2ddb5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d569c58c6cf2ddb5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d569c58c6cf2ddb5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d569c58c6cf2ddb5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d569c58c6cf2ddb5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d569c58c6cf2ddb5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d569c58c6cf2ddb5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d569c58c6cf2ddb5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d569c58c6cf2ddb5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d569c58c6cf2ddb5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d569c58c6cf2ddb5)]
    fn reference_d569c58c6cf2ddb5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d569c58c6cf2ddb5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d767b73825f1bfc0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D767B73825F1BFC0,
        GROUP_NAME,
        "count_rust_powerpc_d767b73825f1bfc0"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d767b73825f1bfc0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d767b73825f1bfc0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d767b73825f1bfc0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d767b73825f1bfc0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d767b73825f1bfc0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d767b73825f1bfc0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d767b73825f1bfc0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d767b73825f1bfc0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d767b73825f1bfc0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d767b73825f1bfc0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d767b73825f1bfc0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d767b73825f1bfc0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d767b73825f1bfc0)]
    fn rust_d767b73825f1bfc0(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d767b73825f1bfc0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d767b73825f1bfc0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D767B73825F1BFC0,
        GROUP_NAME,
        "count_rust_powerpc_d767b73825f1bfc0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d767b73825f1bfc0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d767b73825f1bfc0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d767b73825f1bfc0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d767b73825f1bfc0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d767b73825f1bfc0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d767b73825f1bfc0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d767b73825f1bfc0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d767b73825f1bfc0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d767b73825f1bfc0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d767b73825f1bfc0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d767b73825f1bfc0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d767b73825f1bfc0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d767b73825f1bfc0)]
    fn reference_d767b73825f1bfc0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d767b73825f1bfc0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d8aade0c20f47cff(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D8AADE0C20F47CFF,
        GROUP_NAME,
        "count_rust_x86_64_d8aade0c20f47cff"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d8aade0c20f47cff)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d8aade0c20f47cff)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d8aade0c20f47cff)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d8aade0c20f47cff)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d8aade0c20f47cff)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d8aade0c20f47cff)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d8aade0c20f47cff)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d8aade0c20f47cff)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d8aade0c20f47cff)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d8aade0c20f47cff)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d8aade0c20f47cff)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d8aade0c20f47cff)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d8aade0c20f47cff)]
    fn rust_d8aade0c20f47cff(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d8aade0c20f47cff"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d8aade0c20f47cff(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D8AADE0C20F47CFF,
        GROUP_NAME,
        "count_rust_x86_64_d8aade0c20f47cff"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d8aade0c20f47cff)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d8aade0c20f47cff)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d8aade0c20f47cff)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d8aade0c20f47cff)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d8aade0c20f47cff)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d8aade0c20f47cff)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d8aade0c20f47cff)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d8aade0c20f47cff)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d8aade0c20f47cff)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d8aade0c20f47cff)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d8aade0c20f47cff)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d8aade0c20f47cff)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d8aade0c20f47cff)]
    fn reference_d8aade0c20f47cff(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d8aade0c20f47cff"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_df9e0a262d396764(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_DF9E0A262D396764, GROUP_NAME, "count_rust_amd64_df9e0a262d396764")]
    #[bench::empty(args = (0usize), setup = setup_rust_df9e0a262d396764)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_df9e0a262d396764)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_df9e0a262d396764)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_df9e0a262d396764)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_df9e0a262d396764)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_df9e0a262d396764)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_df9e0a262d396764)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_df9e0a262d396764)]
    #[bench::space_run(args = (8usize), setup = setup_rust_df9e0a262d396764)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_df9e0a262d396764)]
    #[bench::alternating(args = (10usize), setup = setup_rust_df9e0a262d396764)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_df9e0a262d396764)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_df9e0a262d396764)]
    fn rust_df9e0a262d396764(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_df9e0a262d396764"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_df9e0a262d396764(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DF9E0A262D396764,
        GROUP_NAME,
        "count_rust_amd64_df9e0a262d396764"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_df9e0a262d396764)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_df9e0a262d396764)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_df9e0a262d396764)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_df9e0a262d396764)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_df9e0a262d396764)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_df9e0a262d396764)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_df9e0a262d396764)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_df9e0a262d396764)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_df9e0a262d396764)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_df9e0a262d396764)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_df9e0a262d396764)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_df9e0a262d396764)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_df9e0a262d396764)]
    fn reference_df9e0a262d396764(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_df9e0a262d396764"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e10759b60887f87b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_E10759B60887F87B, GROUP_NAME, "count_rust_9000_e10759b60887f87b")]
    #[bench::empty(args = (0usize), setup = setup_rust_e10759b60887f87b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e10759b60887f87b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e10759b60887f87b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e10759b60887f87b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e10759b60887f87b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e10759b60887f87b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e10759b60887f87b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e10759b60887f87b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e10759b60887f87b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e10759b60887f87b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e10759b60887f87b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e10759b60887f87b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e10759b60887f87b)]
    fn rust_e10759b60887f87b(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e10759b60887f87b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e10759b60887f87b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E10759B60887F87B,
        GROUP_NAME,
        "count_rust_9000_e10759b60887f87b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e10759b60887f87b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e10759b60887f87b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e10759b60887f87b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e10759b60887f87b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e10759b60887f87b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e10759b60887f87b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e10759b60887f87b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e10759b60887f87b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e10759b60887f87b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e10759b60887f87b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e10759b60887f87b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e10759b60887f87b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e10759b60887f87b)]
    fn reference_e10759b60887f87b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e10759b60887f87b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e2b51c01d88fe8af(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E2B51C01D88FE8AF,
        GROUP_NAME,
        "count_rust_windows_nt_6_0_e2b51c01d88fe8af"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e2b51c01d88fe8af)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e2b51c01d88fe8af)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e2b51c01d88fe8af)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e2b51c01d88fe8af)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e2b51c01d88fe8af)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e2b51c01d88fe8af)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e2b51c01d88fe8af)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e2b51c01d88fe8af)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e2b51c01d88fe8af)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e2b51c01d88fe8af)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e2b51c01d88fe8af)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e2b51c01d88fe8af)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e2b51c01d88fe8af)]
    fn rust_e2b51c01d88fe8af(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e2b51c01d88fe8af"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e2b51c01d88fe8af(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E2B51C01D88FE8AF,
        GROUP_NAME,
        "count_rust_windows_nt_6_0_e2b51c01d88fe8af"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e2b51c01d88fe8af)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e2b51c01d88fe8af)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e2b51c01d88fe8af)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e2b51c01d88fe8af)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e2b51c01d88fe8af)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e2b51c01d88fe8af)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e2b51c01d88fe8af)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e2b51c01d88fe8af)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e2b51c01d88fe8af)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e2b51c01d88fe8af)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e2b51c01d88fe8af)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e2b51c01d88fe8af)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e2b51c01d88fe8af)]
    fn reference_e2b51c01d88fe8af(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e2b51c01d88fe8af"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e39ff8b2b97b7d4b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E39FF8B2B97B7D4B,
        GROUP_NAME,
        "count_rust_windows_2000_e39ff8b2b97b7d4b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e39ff8b2b97b7d4b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e39ff8b2b97b7d4b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e39ff8b2b97b7d4b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e39ff8b2b97b7d4b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e39ff8b2b97b7d4b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e39ff8b2b97b7d4b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e39ff8b2b97b7d4b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e39ff8b2b97b7d4b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e39ff8b2b97b7d4b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e39ff8b2b97b7d4b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e39ff8b2b97b7d4b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e39ff8b2b97b7d4b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e39ff8b2b97b7d4b)]
    fn rust_e39ff8b2b97b7d4b(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e39ff8b2b97b7d4b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e39ff8b2b97b7d4b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E39FF8B2B97B7D4B,
        GROUP_NAME,
        "count_rust_windows_2000_e39ff8b2b97b7d4b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e39ff8b2b97b7d4b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e39ff8b2b97b7d4b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e39ff8b2b97b7d4b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e39ff8b2b97b7d4b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e39ff8b2b97b7d4b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e39ff8b2b97b7d4b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e39ff8b2b97b7d4b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e39ff8b2b97b7d4b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e39ff8b2b97b7d4b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e39ff8b2b97b7d4b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e39ff8b2b97b7d4b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e39ff8b2b97b7d4b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e39ff8b2b97b7d4b)]
    fn reference_e39ff8b2b97b7d4b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e39ff8b2b97b7d4b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e52c1046cf6f4e26(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_E52C1046CF6F4E26, GROUP_NAME, "count_rust_16bit_e52c1046cf6f4e26")]
    #[bench::empty(args = (0usize), setup = setup_rust_e52c1046cf6f4e26)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e52c1046cf6f4e26)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e52c1046cf6f4e26)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e52c1046cf6f4e26)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e52c1046cf6f4e26)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e52c1046cf6f4e26)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e52c1046cf6f4e26)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e52c1046cf6f4e26)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e52c1046cf6f4e26)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e52c1046cf6f4e26)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e52c1046cf6f4e26)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e52c1046cf6f4e26)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e52c1046cf6f4e26)]
    fn rust_e52c1046cf6f4e26(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e52c1046cf6f4e26"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e52c1046cf6f4e26(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E52C1046CF6F4E26,
        GROUP_NAME,
        "count_rust_16bit_e52c1046cf6f4e26"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e52c1046cf6f4e26)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e52c1046cf6f4e26)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e52c1046cf6f4e26)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e52c1046cf6f4e26)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e52c1046cf6f4e26)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e52c1046cf6f4e26)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e52c1046cf6f4e26)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e52c1046cf6f4e26)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e52c1046cf6f4e26)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e52c1046cf6f4e26)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e52c1046cf6f4e26)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e52c1046cf6f4e26)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e52c1046cf6f4e26)]
    fn reference_e52c1046cf6f4e26(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e52c1046cf6f4e26"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ec87cd335d742868(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_EC87CD335D742868, GROUP_NAME, "count_rust_irix_ec87cd335d742868")]
    #[bench::empty(args = (0usize), setup = setup_rust_ec87cd335d742868)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ec87cd335d742868)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ec87cd335d742868)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ec87cd335d742868)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ec87cd335d742868)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ec87cd335d742868)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ec87cd335d742868)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ec87cd335d742868)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ec87cd335d742868)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ec87cd335d742868)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ec87cd335d742868)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ec87cd335d742868)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ec87cd335d742868)]
    fn rust_ec87cd335d742868(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ec87cd335d742868"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ec87cd335d742868(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_EC87CD335D742868,
        GROUP_NAME,
        "count_rust_irix_ec87cd335d742868"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ec87cd335d742868)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ec87cd335d742868)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ec87cd335d742868)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ec87cd335d742868)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ec87cd335d742868)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ec87cd335d742868)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ec87cd335d742868)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ec87cd335d742868)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ec87cd335d742868)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ec87cd335d742868)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ec87cd335d742868)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ec87cd335d742868)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ec87cd335d742868)]
    fn reference_ec87cd335d742868(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ec87cd335d742868"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ecafacd58e35b3ad(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_ECAFACD58E35B3AD,
        GROUP_NAME,
        "count_rust_windows_xp_ecafacd58e35b3ad"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ecafacd58e35b3ad)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ecafacd58e35b3ad)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ecafacd58e35b3ad)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ecafacd58e35b3ad)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ecafacd58e35b3ad)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ecafacd58e35b3ad)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ecafacd58e35b3ad)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ecafacd58e35b3ad)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ecafacd58e35b3ad)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ecafacd58e35b3ad)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ecafacd58e35b3ad)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ecafacd58e35b3ad)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ecafacd58e35b3ad)]
    fn rust_ecafacd58e35b3ad(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ecafacd58e35b3ad"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ecafacd58e35b3ad(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_ECAFACD58E35B3AD,
        GROUP_NAME,
        "count_rust_windows_xp_ecafacd58e35b3ad"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ecafacd58e35b3ad)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ecafacd58e35b3ad)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ecafacd58e35b3ad)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ecafacd58e35b3ad)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ecafacd58e35b3ad)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ecafacd58e35b3ad)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ecafacd58e35b3ad)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ecafacd58e35b3ad)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ecafacd58e35b3ad)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ecafacd58e35b3ad)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ecafacd58e35b3ad)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ecafacd58e35b3ad)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ecafacd58e35b3ad)]
    fn reference_ecafacd58e35b3ad(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ecafacd58e35b3ad"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f5f5d26c3e8f89ba(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_F5F5D26C3E8F89BA, GROUP_NAME, "count_rust_ia64_f5f5d26c3e8f89ba")]
    #[bench::empty(args = (0usize), setup = setup_rust_f5f5d26c3e8f89ba)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f5f5d26c3e8f89ba)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f5f5d26c3e8f89ba)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f5f5d26c3e8f89ba)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f5f5d26c3e8f89ba)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f5f5d26c3e8f89ba)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f5f5d26c3e8f89ba)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f5f5d26c3e8f89ba)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f5f5d26c3e8f89ba)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f5f5d26c3e8f89ba)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f5f5d26c3e8f89ba)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f5f5d26c3e8f89ba)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f5f5d26c3e8f89ba)]
    fn rust_f5f5d26c3e8f89ba(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f5f5d26c3e8f89ba"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f5f5d26c3e8f89ba(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F5F5D26C3E8F89BA,
        GROUP_NAME,
        "count_rust_ia64_f5f5d26c3e8f89ba"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f5f5d26c3e8f89ba)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f5f5d26c3e8f89ba)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f5f5d26c3e8f89ba)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f5f5d26c3e8f89ba)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f5f5d26c3e8f89ba)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f5f5d26c3e8f89ba)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f5f5d26c3e8f89ba)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f5f5d26c3e8f89ba)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f5f5d26c3e8f89ba)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f5f5d26c3e8f89ba)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f5f5d26c3e8f89ba)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f5f5d26c3e8f89ba)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f5f5d26c3e8f89ba)]
    fn reference_f5f5d26c3e8f89ba(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f5f5d26c3e8f89ba"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f76a24b17d48186b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F76A24B17D48186B,
        GROUP_NAME,
        "count_rust_android_f76a24b17d48186b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f76a24b17d48186b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f76a24b17d48186b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f76a24b17d48186b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f76a24b17d48186b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f76a24b17d48186b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f76a24b17d48186b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f76a24b17d48186b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f76a24b17d48186b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f76a24b17d48186b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f76a24b17d48186b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f76a24b17d48186b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f76a24b17d48186b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f76a24b17d48186b)]
    fn rust_f76a24b17d48186b(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f76a24b17d48186b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f76a24b17d48186b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F76A24B17D48186B,
        GROUP_NAME,
        "count_rust_android_f76a24b17d48186b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f76a24b17d48186b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f76a24b17d48186b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f76a24b17d48186b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f76a24b17d48186b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f76a24b17d48186b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f76a24b17d48186b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f76a24b17d48186b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f76a24b17d48186b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f76a24b17d48186b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f76a24b17d48186b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f76a24b17d48186b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f76a24b17d48186b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f76a24b17d48186b)]
    fn reference_f76a24b17d48186b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f76a24b17d48186b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f8cdace93b1089cd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_F8CDACE93B1089CD, GROUP_NAME, "count_rust_wow64_f8cdace93b1089cd")]
    #[bench::empty(args = (0usize), setup = setup_rust_f8cdace93b1089cd)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f8cdace93b1089cd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f8cdace93b1089cd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f8cdace93b1089cd)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f8cdace93b1089cd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f8cdace93b1089cd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f8cdace93b1089cd)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f8cdace93b1089cd)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f8cdace93b1089cd)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f8cdace93b1089cd)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f8cdace93b1089cd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f8cdace93b1089cd)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f8cdace93b1089cd)]
    fn rust_f8cdace93b1089cd(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f8cdace93b1089cd"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f8cdace93b1089cd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F8CDACE93B1089CD,
        GROUP_NAME,
        "count_rust_wow64_f8cdace93b1089cd"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f8cdace93b1089cd)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f8cdace93b1089cd)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f8cdace93b1089cd)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f8cdace93b1089cd)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f8cdace93b1089cd)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f8cdace93b1089cd)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f8cdace93b1089cd)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f8cdace93b1089cd)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f8cdace93b1089cd)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f8cdace93b1089cd)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f8cdace93b1089cd)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f8cdace93b1089cd)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f8cdace93b1089cd)]
    fn reference_f8cdace93b1089cd(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f8cdace93b1089cd"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_fb148731e01a5901(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_FB148731E01A5901,
        GROUP_NAME,
        "count_rust_mac_os_x_fb148731e01a5901"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_fb148731e01a5901)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_fb148731e01a5901)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_fb148731e01a5901)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_fb148731e01a5901)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_fb148731e01a5901)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_fb148731e01a5901)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_fb148731e01a5901)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_fb148731e01a5901)]
    #[bench::space_run(args = (8usize), setup = setup_rust_fb148731e01a5901)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_fb148731e01a5901)]
    #[bench::alternating(args = (10usize), setup = setup_rust_fb148731e01a5901)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_fb148731e01a5901)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_fb148731e01a5901)]
    fn rust_fb148731e01a5901(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_fb148731e01a5901"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_fb148731e01a5901(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FB148731E01A5901,
        GROUP_NAME,
        "count_rust_mac_os_x_fb148731e01a5901"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_fb148731e01a5901)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_fb148731e01a5901)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_fb148731e01a5901)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_fb148731e01a5901)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_fb148731e01a5901)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_fb148731e01a5901)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_fb148731e01a5901)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_fb148731e01a5901)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_fb148731e01a5901)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_fb148731e01a5901)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_fb148731e01a5901)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_fb148731e01a5901)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_fb148731e01a5901)]
    fn reference_fb148731e01a5901(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_fb148731e01a5901"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_793daaf24afa33f6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_793DAAF24AFA33F6,
        GROUP_NAME,
        "count_rust_win_9_8x_4_793daaf24afa33f6"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_793daaf24afa33f6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_793daaf24afa33f6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_793daaf24afa33f6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_793daaf24afa33f6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_793daaf24afa33f6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_793daaf24afa33f6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_793daaf24afa33f6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_793daaf24afa33f6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_793daaf24afa33f6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_793daaf24afa33f6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_793daaf24afa33f6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_793daaf24afa33f6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_793daaf24afa33f6)]
    fn rust_793daaf24afa33f6(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_793daaf24afa33f6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_793daaf24afa33f6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_793DAAF24AFA33F6,
        GROUP_NAME,
        "count_rust_win_9_8x_4_793daaf24afa33f6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_793daaf24afa33f6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_793daaf24afa33f6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_793daaf24afa33f6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_793daaf24afa33f6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_793daaf24afa33f6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_793daaf24afa33f6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_793daaf24afa33f6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_793daaf24afa33f6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_793daaf24afa33f6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_793daaf24afa33f6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_793daaf24afa33f6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_793daaf24afa33f6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_793daaf24afa33f6)]
    fn reference_793daaf24afa33f6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_793daaf24afa33f6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a0b057a7e227339d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A0B057A7E227339D,
        GROUP_NAME,
        "count_rust_x22options_x22_s_s_a0b057a7e227339d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a0b057a7e227339d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a0b057a7e227339d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a0b057a7e227339d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a0b057a7e227339d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a0b057a7e227339d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a0b057a7e227339d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a0b057a7e227339d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a0b057a7e227339d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a0b057a7e227339d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a0b057a7e227339d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a0b057a7e227339d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a0b057a7e227339d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a0b057a7e227339d)]
    fn rust_a0b057a7e227339d(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a0b057a7e227339d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a0b057a7e227339d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A0B057A7E227339D,
        GROUP_NAME,
        "count_rust_x22options_x22_s_s_a0b057a7e227339d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a0b057a7e227339d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a0b057a7e227339d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a0b057a7e227339d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a0b057a7e227339d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a0b057a7e227339d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a0b057a7e227339d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a0b057a7e227339d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a0b057a7e227339d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a0b057a7e227339d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a0b057a7e227339d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a0b057a7e227339d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a0b057a7e227339d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a0b057a7e227339d)]
    fn reference_a0b057a7e227339d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a0b057a7e227339d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4922e222169de6ad(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4922E222169DE6AD,
        GROUP_NAME,
        "count_rust_n_liquid_index_liquid_4922e222169de6ad"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4922e222169de6ad)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4922e222169de6ad)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4922e222169de6ad)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4922e222169de6ad)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4922e222169de6ad)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4922e222169de6ad)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4922e222169de6ad)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4922e222169de6ad)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4922e222169de6ad)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4922e222169de6ad)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4922e222169de6ad)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4922e222169de6ad)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4922e222169de6ad)]
    fn rust_4922e222169de6ad(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4922e222169de6ad"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4922e222169de6ad(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4922E222169DE6AD,
        GROUP_NAME,
        "count_rust_n_liquid_index_liquid_4922e222169de6ad"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4922e222169de6ad)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4922e222169de6ad)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4922e222169de6ad)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4922e222169de6ad)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4922e222169de6ad)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4922e222169de6ad)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4922e222169de6ad)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4922e222169de6ad)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4922e222169de6ad)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4922e222169de6ad)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4922e222169de6ad)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4922e222169de6ad)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4922e222169de6ad)]
    fn reference_4922e222169de6ad(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4922e222169de6ad"
        );
        std::hint::black_box(result)
    }
    fn setup_native_dc562958bcb7080d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_DC562958BCB7080D,
        GROUP_NAME,
        "count_pcre_link_s_s_s_dc562958bcb7080d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_dc562958bcb7080d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_dc562958bcb7080d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_dc562958bcb7080d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_dc562958bcb7080d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_dc562958bcb7080d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_dc562958bcb7080d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_dc562958bcb7080d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_dc562958bcb7080d)]
    #[bench::space_run(args = (8usize), setup = setup_native_dc562958bcb7080d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_dc562958bcb7080d)]
    #[bench::alternating(args = (10usize), setup = setup_native_dc562958bcb7080d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_dc562958bcb7080d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_dc562958bcb7080d)]
    fn native_dc562958bcb7080d(input: support::Input) -> usize {
        let result = native_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_dc562958bcb7080d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_dc562958bcb7080d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_DC562958BCB7080D,
        GROUP_NAME,
        "count_rust_link_s_s_s_dc562958bcb7080d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_dc562958bcb7080d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_dc562958bcb7080d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_dc562958bcb7080d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_dc562958bcb7080d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_dc562958bcb7080d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_dc562958bcb7080d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_dc562958bcb7080d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_dc562958bcb7080d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_dc562958bcb7080d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_dc562958bcb7080d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_dc562958bcb7080d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_dc562958bcb7080d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_dc562958bcb7080d)]
    fn rust_dc562958bcb7080d(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_dc562958bcb7080d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_dc562958bcb7080d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DC562958BCB7080D,
        GROUP_NAME,
        "count_rust_link_s_s_s_dc562958bcb7080d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_dc562958bcb7080d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_dc562958bcb7080d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_dc562958bcb7080d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_dc562958bcb7080d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_dc562958bcb7080d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_dc562958bcb7080d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_dc562958bcb7080d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_dc562958bcb7080d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_dc562958bcb7080d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_dc562958bcb7080d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_dc562958bcb7080d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_dc562958bcb7080d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_dc562958bcb7080d)]
    fn reference_dc562958bcb7080d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_dc562958bcb7080d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0e3f4040e77d452c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0E3F4040E77D452C,
        GROUP_NAME,
        "count_rust_windows_ce_ppc_0e3f4040e77d452c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0e3f4040e77d452c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0e3f4040e77d452c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0e3f4040e77d452c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0e3f4040e77d452c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0e3f4040e77d452c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0e3f4040e77d452c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0e3f4040e77d452c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0e3f4040e77d452c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0e3f4040e77d452c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0e3f4040e77d452c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0e3f4040e77d452c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0e3f4040e77d452c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0e3f4040e77d452c)]
    fn rust_0e3f4040e77d452c(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0e3f4040e77d452c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0e3f4040e77d452c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0E3F4040E77D452C,
        GROUP_NAME,
        "count_rust_windows_ce_ppc_0e3f4040e77d452c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0e3f4040e77d452c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0e3f4040e77d452c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0e3f4040e77d452c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0e3f4040e77d452c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0e3f4040e77d452c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0e3f4040e77d452c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0e3f4040e77d452c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0e3f4040e77d452c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0e3f4040e77d452c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0e3f4040e77d452c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0e3f4040e77d452c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0e3f4040e77d452c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0e3f4040e77d452c)]
    fn reference_0e3f4040e77d452c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0e3f4040e77d452c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_110afd1af1bd9fee(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_110AFD1AF1BD9FEE,
        GROUP_NAME,
        "count_rust_sunos_i86pc_110afd1af1bd9fee"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_110afd1af1bd9fee)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_110afd1af1bd9fee)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_110afd1af1bd9fee)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_110afd1af1bd9fee)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_110afd1af1bd9fee)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_110afd1af1bd9fee)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_110afd1af1bd9fee)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_110afd1af1bd9fee)]
    #[bench::space_run(args = (8usize), setup = setup_rust_110afd1af1bd9fee)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_110afd1af1bd9fee)]
    #[bench::alternating(args = (10usize), setup = setup_rust_110afd1af1bd9fee)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_110afd1af1bd9fee)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_110afd1af1bd9fee)]
    fn rust_110afd1af1bd9fee(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_110afd1af1bd9fee"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_110afd1af1bd9fee(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_110AFD1AF1BD9FEE,
        GROUP_NAME,
        "count_rust_sunos_i86pc_110afd1af1bd9fee"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_110afd1af1bd9fee)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_110afd1af1bd9fee)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_110afd1af1bd9fee)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_110afd1af1bd9fee)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_110afd1af1bd9fee)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_110afd1af1bd9fee)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_110afd1af1bd9fee)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_110afd1af1bd9fee)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_110afd1af1bd9fee)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_110afd1af1bd9fee)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_110afd1af1bd9fee)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_110afd1af1bd9fee)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_110afd1af1bd9fee)]
    fn reference_110afd1af1bd9fee(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_110afd1af1bd9fee"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_41d13dfaeb68ff1f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_41D13DFAEB68FF1F,
        GROUP_NAME,
        "count_rust_mac_powerpc_41d13dfaeb68ff1f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_41d13dfaeb68ff1f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_41d13dfaeb68ff1f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_41d13dfaeb68ff1f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_41d13dfaeb68ff1f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_41d13dfaeb68ff1f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_41d13dfaeb68ff1f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_41d13dfaeb68ff1f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_41d13dfaeb68ff1f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_41d13dfaeb68ff1f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_41d13dfaeb68ff1f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_41d13dfaeb68ff1f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_41d13dfaeb68ff1f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_41d13dfaeb68ff1f)]
    fn rust_41d13dfaeb68ff1f(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_41d13dfaeb68ff1f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_41d13dfaeb68ff1f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_41D13DFAEB68FF1F,
        GROUP_NAME,
        "count_rust_mac_powerpc_41d13dfaeb68ff1f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_41d13dfaeb68ff1f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_41d13dfaeb68ff1f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_41d13dfaeb68ff1f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_41d13dfaeb68ff1f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_41d13dfaeb68ff1f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_41d13dfaeb68ff1f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_41d13dfaeb68ff1f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_41d13dfaeb68ff1f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_41d13dfaeb68ff1f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_41d13dfaeb68ff1f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_41d13dfaeb68ff1f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_41d13dfaeb68ff1f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_41d13dfaeb68ff1f)]
    fn reference_41d13dfaeb68ff1f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_41d13dfaeb68ff1f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4766568f6a9b1d23(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4766568F6A9B1D23,
        GROUP_NAME,
        "count_rust_intel_mac_os_x_4766568f6a9b1d23"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4766568f6a9b1d23)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4766568f6a9b1d23)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4766568f6a9b1d23)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4766568f6a9b1d23)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4766568f6a9b1d23)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4766568f6a9b1d23)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4766568f6a9b1d23)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4766568f6a9b1d23)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4766568f6a9b1d23)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4766568f6a9b1d23)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4766568f6a9b1d23)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4766568f6a9b1d23)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4766568f6a9b1d23)]
    fn rust_4766568f6a9b1d23(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4766568f6a9b1d23"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4766568f6a9b1d23(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4766568F6A9B1D23,
        GROUP_NAME,
        "count_rust_intel_mac_os_x_4766568f6a9b1d23"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4766568f6a9b1d23)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4766568f6a9b1d23)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4766568f6a9b1d23)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4766568f6a9b1d23)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4766568f6a9b1d23)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4766568f6a9b1d23)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4766568f6a9b1d23)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4766568f6a9b1d23)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4766568f6a9b1d23)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4766568f6a9b1d23)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4766568f6a9b1d23)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4766568f6a9b1d23)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4766568f6a9b1d23)]
    fn reference_4766568f6a9b1d23(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4766568f6a9b1d23"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4bbf1e9378d4ed1e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4BBF1E9378D4ED1E,
        GROUP_NAME,
        "count_rust_mac_ppc_4bbf1e9378d4ed1e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4bbf1e9378d4ed1e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4bbf1e9378d4ed1e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4bbf1e9378d4ed1e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4bbf1e9378d4ed1e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4bbf1e9378d4ed1e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4bbf1e9378d4ed1e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4bbf1e9378d4ed1e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4bbf1e9378d4ed1e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4bbf1e9378d4ed1e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4bbf1e9378d4ed1e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4bbf1e9378d4ed1e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4bbf1e9378d4ed1e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4bbf1e9378d4ed1e)]
    fn rust_4bbf1e9378d4ed1e(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4bbf1e9378d4ed1e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4bbf1e9378d4ed1e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4BBF1E9378D4ED1E,
        GROUP_NAME,
        "count_rust_mac_ppc_4bbf1e9378d4ed1e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4bbf1e9378d4ed1e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4bbf1e9378d4ed1e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4bbf1e9378d4ed1e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4bbf1e9378d4ed1e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4bbf1e9378d4ed1e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4bbf1e9378d4ed1e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4bbf1e9378d4ed1e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4bbf1e9378d4ed1e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4bbf1e9378d4ed1e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4bbf1e9378d4ed1e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4bbf1e9378d4ed1e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4bbf1e9378d4ed1e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4bbf1e9378d4ed1e)]
    fn reference_4bbf1e9378d4ed1e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4bbf1e9378d4ed1e"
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
                criterion::BenchmarkId::new(RUST_BCA46A6D3697BF21.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_bca46a6d3697bf21(regime);
                    bencher.iter(|| rust_bca46a6d3697bf21(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BCA46A6D3697BF21.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_bca46a6d3697bf21(regime);
                    bencher.iter(|| reference_bca46a6d3697bf21(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BD530042D57F1FEF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_bd530042d57f1fef(regime);
                    bencher.iter(|| rust_bd530042d57f1fef(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BD530042D57F1FEF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_bd530042d57f1fef(regime);
                    bencher.iter(|| reference_bd530042d57f1fef(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C0735F5A69B6BEDD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c0735f5a69b6bedd(regime);
                    bencher.iter(|| rust_c0735f5a69b6bedd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C0735F5A69B6BEDD.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c0735f5a69b6bedd(regime);
                    bencher.iter(|| reference_c0735f5a69b6bedd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C51762343A0CDC3A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c51762343a0cdc3a(regime);
                    bencher.iter(|| rust_c51762343a0cdc3a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C51762343A0CDC3A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c51762343a0cdc3a(regime);
                    bencher.iter(|| reference_c51762343a0cdc3a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C5D3E3D04AFF4F73.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c5d3e3d04aff4f73(regime);
                    bencher.iter(|| rust_c5d3e3d04aff4f73(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C5D3E3D04AFF4F73.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c5d3e3d04aff4f73(regime);
                    bencher.iter(|| reference_c5d3e3d04aff4f73(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C932F21D402380A6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c932f21d402380a6(regime);
                    bencher.iter(|| rust_c932f21d402380a6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C932F21D402380A6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c932f21d402380a6(regime);
                    bencher.iter(|| reference_c932f21d402380a6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CF4698DFF2C34D02.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_cf4698dff2c34d02(regime);
                    bencher.iter(|| rust_cf4698dff2c34d02(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CF4698DFF2C34D02.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_cf4698dff2c34d02(regime);
                    bencher.iter(|| reference_cf4698dff2c34d02(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D01552E50F01AF0B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d01552e50f01af0b(regime);
                    bencher.iter(|| rust_d01552e50f01af0b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D01552E50F01AF0B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d01552e50f01af0b(regime);
                    bencher.iter(|| reference_d01552e50f01af0b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D51E53EAF1DD5FD7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d51e53eaf1dd5fd7(regime);
                    bencher.iter(|| rust_d51e53eaf1dd5fd7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D51E53EAF1DD5FD7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d51e53eaf1dd5fd7(regime);
                    bencher.iter(|| reference_d51e53eaf1dd5fd7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D569C58C6CF2DDB5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d569c58c6cf2ddb5(regime);
                    bencher.iter(|| rust_d569c58c6cf2ddb5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D569C58C6CF2DDB5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d569c58c6cf2ddb5(regime);
                    bencher.iter(|| reference_d569c58c6cf2ddb5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D767B73825F1BFC0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d767b73825f1bfc0(regime);
                    bencher.iter(|| rust_d767b73825f1bfc0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D767B73825F1BFC0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d767b73825f1bfc0(regime);
                    bencher.iter(|| reference_d767b73825f1bfc0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D8AADE0C20F47CFF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d8aade0c20f47cff(regime);
                    bencher.iter(|| rust_d8aade0c20f47cff(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D8AADE0C20F47CFF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d8aade0c20f47cff(regime);
                    bencher.iter(|| reference_d8aade0c20f47cff(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DF9E0A262D396764.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_df9e0a262d396764(regime);
                    bencher.iter(|| rust_df9e0a262d396764(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DF9E0A262D396764.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_df9e0a262d396764(regime);
                    bencher.iter(|| reference_df9e0a262d396764(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E10759B60887F87B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e10759b60887f87b(regime);
                    bencher.iter(|| rust_e10759b60887f87b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E10759B60887F87B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e10759b60887f87b(regime);
                    bencher.iter(|| reference_e10759b60887f87b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E2B51C01D88FE8AF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e2b51c01d88fe8af(regime);
                    bencher.iter(|| rust_e2b51c01d88fe8af(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E2B51C01D88FE8AF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e2b51c01d88fe8af(regime);
                    bencher.iter(|| reference_e2b51c01d88fe8af(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E39FF8B2B97B7D4B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e39ff8b2b97b7d4b(regime);
                    bencher.iter(|| rust_e39ff8b2b97b7d4b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E39FF8B2B97B7D4B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e39ff8b2b97b7d4b(regime);
                    bencher.iter(|| reference_e39ff8b2b97b7d4b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E52C1046CF6F4E26.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e52c1046cf6f4e26(regime);
                    bencher.iter(|| rust_e52c1046cf6f4e26(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E52C1046CF6F4E26.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e52c1046cf6f4e26(regime);
                    bencher.iter(|| reference_e52c1046cf6f4e26(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_EC87CD335D742868.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ec87cd335d742868(regime);
                    bencher.iter(|| rust_ec87cd335d742868(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_EC87CD335D742868.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ec87cd335d742868(regime);
                    bencher.iter(|| reference_ec87cd335d742868(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_ECAFACD58E35B3AD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ecafacd58e35b3ad(regime);
                    bencher.iter(|| rust_ecafacd58e35b3ad(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_ECAFACD58E35B3AD.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ecafacd58e35b3ad(regime);
                    bencher.iter(|| reference_ecafacd58e35b3ad(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F5F5D26C3E8F89BA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f5f5d26c3e8f89ba(regime);
                    bencher.iter(|| rust_f5f5d26c3e8f89ba(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F5F5D26C3E8F89BA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f5f5d26c3e8f89ba(regime);
                    bencher.iter(|| reference_f5f5d26c3e8f89ba(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F76A24B17D48186B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f76a24b17d48186b(regime);
                    bencher.iter(|| rust_f76a24b17d48186b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F76A24B17D48186B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f76a24b17d48186b(regime);
                    bencher.iter(|| reference_f76a24b17d48186b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F8CDACE93B1089CD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f8cdace93b1089cd(regime);
                    bencher.iter(|| rust_f8cdace93b1089cd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F8CDACE93B1089CD.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f8cdace93b1089cd(regime);
                    bencher.iter(|| reference_f8cdace93b1089cd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FB148731E01A5901.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_fb148731e01a5901(regime);
                    bencher.iter(|| rust_fb148731e01a5901(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FB148731E01A5901.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_fb148731e01a5901(regime);
                    bencher.iter(|| reference_fb148731e01a5901(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_793DAAF24AFA33F6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_793daaf24afa33f6(regime);
                    bencher.iter(|| rust_793daaf24afa33f6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_793DAAF24AFA33F6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_793daaf24afa33f6(regime);
                    bencher.iter(|| reference_793daaf24afa33f6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A0B057A7E227339D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a0b057a7e227339d(regime);
                    bencher.iter(|| rust_a0b057a7e227339d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A0B057A7E227339D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a0b057a7e227339d(regime);
                    bencher.iter(|| reference_a0b057a7e227339d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4922E222169DE6AD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4922e222169de6ad(regime);
                    bencher.iter(|| rust_4922e222169de6ad(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4922E222169DE6AD.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4922e222169de6ad(regime);
                    bencher.iter(|| reference_4922e222169de6ad(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_DC562958BCB7080D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_dc562958bcb7080d(regime);
                    bencher.iter(|| native_dc562958bcb7080d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DC562958BCB7080D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_dc562958bcb7080d(regime);
                    bencher.iter(|| rust_dc562958bcb7080d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DC562958BCB7080D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_dc562958bcb7080d(regime);
                    bencher.iter(|| reference_dc562958bcb7080d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0E3F4040E77D452C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0e3f4040e77d452c(regime);
                    bencher.iter(|| rust_0e3f4040e77d452c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0E3F4040E77D452C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0e3f4040e77d452c(regime);
                    bencher.iter(|| reference_0e3f4040e77d452c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_110AFD1AF1BD9FEE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_110afd1af1bd9fee(regime);
                    bencher.iter(|| rust_110afd1af1bd9fee(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_110AFD1AF1BD9FEE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_110afd1af1bd9fee(regime);
                    bencher.iter(|| reference_110afd1af1bd9fee(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_41D13DFAEB68FF1F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_41d13dfaeb68ff1f(regime);
                    bencher.iter(|| rust_41d13dfaeb68ff1f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_41D13DFAEB68FF1F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_41d13dfaeb68ff1f(regime);
                    bencher.iter(|| reference_41d13dfaeb68ff1f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4766568F6A9B1D23.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4766568f6a9b1d23(regime);
                    bencher.iter(|| rust_4766568f6a9b1d23(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4766568F6A9B1D23.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4766568f6a9b1d23(regime);
                    bencher.iter(|| reference_4766568f6a9b1d23(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4BBF1E9378D4ED1E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4bbf1e9378d4ed1e(regime);
                    bencher.iter(|| rust_4bbf1e9378d4ed1e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4BBF1E9378D4ED1E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4bbf1e9378d4ed1e(regime);
                    bencher.iter(|| reference_4bbf1e9378d4ed1e(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [RUST_BCA46A6D3697BF21 , REFERENCE_BCA46A6D3697BF21 , RUST_BD530042D57F1FEF , REFERENCE_BD530042D57F1FEF , RUST_C0735F5A69B6BEDD , REFERENCE_C0735F5A69B6BEDD , RUST_C51762343A0CDC3A , REFERENCE_C51762343A0CDC3A , RUST_C5D3E3D04AFF4F73 , REFERENCE_C5D3E3D04AFF4F73 , RUST_C932F21D402380A6 , REFERENCE_C932F21D402380A6 , RUST_CF4698DFF2C34D02 , REFERENCE_CF4698DFF2C34D02 , RUST_D01552E50F01AF0B , REFERENCE_D01552E50F01AF0B , RUST_D51E53EAF1DD5FD7 , REFERENCE_D51E53EAF1DD5FD7 , RUST_D569C58C6CF2DDB5 , REFERENCE_D569C58C6CF2DDB5 , RUST_D767B73825F1BFC0 , REFERENCE_D767B73825F1BFC0 , RUST_D8AADE0C20F47CFF , REFERENCE_D8AADE0C20F47CFF , RUST_DF9E0A262D396764 , REFERENCE_DF9E0A262D396764 , RUST_E10759B60887F87B , REFERENCE_E10759B60887F87B , RUST_E2B51C01D88FE8AF , REFERENCE_E2B51C01D88FE8AF , RUST_E39FF8B2B97B7D4B , REFERENCE_E39FF8B2B97B7D4B , RUST_E52C1046CF6F4E26 , REFERENCE_E52C1046CF6F4E26 , RUST_EC87CD335D742868 , REFERENCE_EC87CD335D742868 , RUST_ECAFACD58E35B3AD , REFERENCE_ECAFACD58E35B3AD , RUST_F5F5D26C3E8F89BA , REFERENCE_F5F5D26C3E8F89BA , RUST_F76A24B17D48186B , REFERENCE_F76A24B17D48186B , RUST_F8CDACE93B1089CD , REFERENCE_F8CDACE93B1089CD , RUST_FB148731E01A5901 , REFERENCE_FB148731E01A5901 , RUST_793DAAF24AFA33F6 , REFERENCE_793DAAF24AFA33F6 , RUST_A0B057A7E227339D , REFERENCE_A0B057A7E227339D , RUST_4922E222169DE6AD , REFERENCE_4922E222169DE6AD , NATIVE_DC562958BCB7080D , RUST_DC562958BCB7080D , REFERENCE_DC562958BCB7080D , RUST_0E3F4040E77D452C , REFERENCE_0E3F4040E77D452C , RUST_110AFD1AF1BD9FEE , REFERENCE_110AFD1AF1BD9FEE , RUST_41D13DFAEB68FF1F , REFERENCE_41D13DFAEB68FF1F , RUST_4766568F6A9B1D23 , REFERENCE_4766568F6A9B1D23 , RUST_4BBF1E9378D4ED1E , REFERENCE_4BBF1E9378D4ED1E] , } , } ,);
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
