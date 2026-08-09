//! Count workloads for related pcre expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_pcre_repeat_unicode_022";
regexity::regex!(Native0, "DidRemove:\\s+remote", dialect = Pcre);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "DidRemove:\\s+remote", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(
    Native1,
    "AppData\\\\Local\\\\Temp\\\\MSDCSC\\\\.+\\.exe",
    dialect = Pcre
);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(
    Rust1,
    "AppData\\\\Local\\\\Temp\\\\MSDCSC\\\\.+\\.exe",
    dialect = Rust
);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(
    Native2,
    "Created an attachment \\(id=\\d+\\)",
    dialect = Pcre
);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, "Created an attachment \\(id=\\d+\\)", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(Native3, "\\\\x[{][\\dA-Fa-f]+[}]", dialect = Pcre);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Rust3, "\\\\x[{][\\dA-Fa-f]+[}]", dialect = Rust);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(Native4, "Puffin/[\\d\\.]+AP", dialect = Pcre);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Rust4, "Puffin/[\\d\\.]+AP", dialect = Rust);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(Native5, "Puffin/[\\d\\.]+AT", dialect = Pcre);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Rust5, "Puffin/[\\d\\.]+AT", dialect = Rust);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(Native6, "Puffin/[\\d\\.]+IP", dialect = Pcre);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Rust6, "Puffin/[\\d\\.]+IP", dialect = Rust);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(Native7, "Puffin/[\\d\\.]+IT", dialect = Pcre);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Rust7, "Puffin/[\\d\\.]+IT", dialect = Rust);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(Native8, " \\(\\$Revision: \\d+ \\$\\)", dialect = Pcre);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Rust8, " \\(\\$Revision: \\d+ \\$\\)", dialect = Rust);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(
    Native9,
    "gist\\.githubusercontent\\.com/.+/raw",
    dialect = Pcre
);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(
    Rust9,
    "gist\\.githubusercontent\\.com/.+/raw",
    dialect = Rust
);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(Native10, "#@~\\^.+\\^#~@", dialect = Pcre);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Rust10, "#@~\\^.+\\^#~@", dialect = Rust);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(
    Native11,
    "position-specific\\s+scoring matrix",
    dialect = Pcre
);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(
    Rust11,
    "position-specific\\s+scoring matrix",
    dialect = Rust
);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(Native12, "\\{[\\w\\x80-\\xFF]+\\}", dialect = Pcre);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Rust12, "\\{[\\w\\x80-\\xFF]+\\}", dialect = Rust);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(
    Native13,
    "<meta[^>]+charset=[a-z0-9_\"-]+[^>]*>",
    dialect = Pcre
);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(
    Rust13,
    "<meta[^>]+charset=[a-z0-9_\"-]+[^>]*>",
    dialect = Rust
);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(
    Native14,
    "max\\.\\s+Y\\s+(\\S+)\\s+\\S+\\s+\\S+\\s+(\\S+)",
    dialect = Pcre
);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(
    Rust14,
    "max\\.\\s+Y\\s+(\\S+)\\s+\\S+\\s+\\S+\\s+(\\S+)",
    dialect = Rust
);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(
    Native15,
    "mean\\s+S\\s+(\\S+)\\s+\\S+\\s+\\S+\\s+(\\S+)",
    dialect = Pcre
);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(
    Rust15,
    "mean\\s+S\\s+(\\S+)\\s+\\S+\\s+\\S+\\s+(\\S+)",
    dialect = Rust
);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(Native16, "eval\\s+'sub\\s+(\\w+)\\s.", dialect = Pcre);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(Rust16, "eval\\s+'sub\\s+(\\w+)\\s.", dialect = Rust);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(Native17, ",[^\\s.]+(?:\\.[^\\s.]+)", dialect = Pcre);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(Rust17, ",[^\\s.]+(?:\\.[^\\s.]+)", dialect = Rust);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(
    Native18,
    "Microsoft Outlook 15\\.\\d+\\.\\d+",
    dialect = Pcre
);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(Rust18, "Microsoft Outlook 15\\.\\d+\\.\\d+", dialect = Rust);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(Native19, "alias\\s+(?:-group\\s+\\S+\\s+)", dialect = Pcre);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(Rust19, "alias\\s+(?:-group\\s+\\S+\\s+)", dialect = Rust);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(
    Native20,
    "image\\s+copy\\s+\\d+\\s*,\\s*\\d+\\s+\\d+\\s*,\\s*\\d+\\s*\\x22\\|",
    dialect = Pcre
);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(
    Rust20,
    "image\\s+copy\\s+\\d+\\s*,\\s*\\d+\\s+\\d+\\s*,\\s*\\d+\\s*\\x22\\|",
    dialect = Rust
);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(Native21, " at \\S+ line \\d+.*", dialect = Pcre);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(Rust21, " at \\S+ line \\d+.*", dialect = Rust);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(Native22, " at \\S+ line \\d+.*\\n?", dialect = Pcre);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(Rust22, " at \\S+ line \\d+.*\\n?", dialect = Rust);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(
    Native23,
    "HbbTV/\\d+\\.\\d+\\.\\d+.{0,100}(firetv)-firefox-plugin (\\d+).(\\d+).(\\d+)",
    dialect = Pcre
);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(
    Rust23,
    "HbbTV/\\d+\\.\\d+\\.\\d+.{0,100}(firetv)-firefox-plugin (\\d+).(\\d+).(\\d+)",
    dialect = Rust
);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(
    Native24,
    "HbbTV/\\d+\\.\\d+\\.\\d+ \\(;(Samsung);SmartTV([0-9]{4});.{0,200}MST12DEUC",
    dialect = Pcre
);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(
    Rust24,
    "HbbTV/\\d+\\.\\d+\\.\\d+ \\(;(Samsung);SmartTV([0-9]{4});.{0,200}MST12DEUC",
    dialect = Rust
);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(
    Native25,
    "HbbTV/\\d+\\.\\d+\\.\\d+ \\(;(Samsung);SmartTV([0-9]{4});.{0,200}FXPDEUC",
    dialect = Pcre
);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(
    Rust25,
    "HbbTV/\\d+\\.\\d+\\.\\d+ \\(;(Samsung);SmartTV([0-9]{4});.{0,200}FXPDEUC",
    dialect = Rust
);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(
    Native26,
    "HbbTV/\\d+\\.\\d+\\.\\d+ \\( ;(LG)E ;NetCast 3.0",
    dialect = Pcre
);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(
    Rust26,
    "HbbTV/\\d+\\.\\d+\\.\\d+ \\( ;(LG)E ;NetCast 3.0",
    dialect = Rust
);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(
    Native27,
    "HbbTV/\\d+\\.\\d+\\.\\d+ \\( ;(LG)E ;NetCast 4.0",
    dialect = Pcre
);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(
    Rust27,
    "HbbTV/\\d+\\.\\d+\\.\\d+ \\( ;(LG)E ;NetCast 4.0",
    dialect = Rust
);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(Native28, "my\\s+\\$args\\s+=\\s+\\$args;", dialect = Pcre);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(Rust28, "my\\s+\\$args\\s+=\\s+\\$args;", dialect = Rust);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(
    Native29,
    " \\d+ [.] \\d+ [.] \\d+ [.] \\d+ ",
    dialect = Pcre
);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(Rust29, " \\d+ [.] \\d+ [.] \\d+ [.] \\d+ ", dialect = Rust);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(
    Native30,
    " \\d+ \\. \\d+ \\. \\d+ \\. \\d+ ",
    dialect = Pcre
);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(Rust30, " \\d+ \\. \\d+ \\. \\d+ \\. \\d+ ", dialect = Rust);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(
    Native31,
    "warning: \\d+\\.\\d+\\.\\d+-compliant syntax, but you are running \\d+\\.\\d+\\.\\d+\\.",
    dialect = Pcre
);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(
    Rust31,
    "warning: \\d+\\.\\d+\\.\\d+-compliant syntax, but you are running \\d+\\.\\d+\\.\\d+\\.",
    dialect = Rust
);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 4805usize,
        id: "9d6b8331f70fdc00",
        pattern: "DidRemove:\\s+remote",
        engine: "Perl Regexp",
        url: "https://github.com/apache/spamassassin/blob/1b0e6cbed712745b9f564d71e0a2771e2d988a3b/lib/Mail/SpamAssassin/Client.pm",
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
        index: 4624usize,
        id: "9f17310a53dff129",
        pattern: "AppData\\\\Local\\\\Temp\\\\MSDCSC\\\\.+\\.exe",
        engine: "YARA regex",
        url: "https://github.com/Yara-Rules/rules/blob/0f93570194a80d2f2032869055808b0ddcdfb360/malware/RAT_DarkComet.yar",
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
        index: 4787usize,
        id: "ac053e6c0cc85433",
        pattern: "Created an attachment \\(id=\\d+\\)",
        engine: "Perl Regexp",
        url: "https://github.com/bugzilla/bugzilla/blob/5756ec67b506c20ff4b2c32d80e6fcf35e536b76/importxml.pl",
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
        index: 7552usize,
        id: "c4db0a07c2a0b4dc",
        pattern: "\\\\x[{][\\dA-Fa-f]+[}]",
        engine: "Perl Regexp",
        url: "https://github.com/Perl-Critic/Perl-Critic/blob/368a20326ab47ec7c4b800a2c943feea87cd183e/lib/Perl/Critic/Policy/ValuesAndExpressions/ProhibitEscapedCharacters.pm",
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
        index: 5091usize,
        id: "c74ee4f2a6b76f00",
        pattern: "Puffin/[\\d\\.]+AP",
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
        index: 5092usize,
        id: "c74ee8f2a6b775cc",
        pattern: "Puffin/[\\d\\.]+AT",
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
        index: 5093usize,
        id: "c76a34f2a6cebea8",
        pattern: "Puffin/[\\d\\.]+IP",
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
        index: 5094usize,
        id: "c76a38f2a6cec574",
        pattern: "Puffin/[\\d\\.]+IT",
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
        index: 165usize,
        id: "cfe9a362375ebe04",
        pattern: " \\(\\$Revision: \\d+ \\$\\)",
        engine: "Perl Regexp",
        url: "https://github.com/Perl/perl5/blob/5471ee4780a9d8b494a14df68e23d585ed0a6166/pod/buildtoc",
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
        index: 13322usize,
        id: "d5f9da12dea0277f",
        pattern: "gist\\.githubusercontent\\.com/.+/raw",
        engine: "Ruby Onigmo",
        url: "https://github.com/Homebrew/brew/blob/129222b69eba9db6099742c4d1fd3ff49866b452/Library/Homebrew/rubocops/patches.rb",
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
        index: 324usize,
        id: "e2cbea616c1ab31e",
        pattern: "#@~\\^.+\\^#~@",
        engine: "YARA regex",
        url: "https://github.com/Yara-Rules/rules/blob/0f93570194a80d2f2032869055808b0ddcdfb360/maldocs/Maldoc_Contains_VBE_File.yar",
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
        index: 13654usize,
        id: "e9294790a7d805bf",
        pattern: "position-specific\\s+scoring matrix",
        engine: "Perl Regexp",
        url: "https://github.com/bioperl/bioperl-live/blob/e0c4fec81a3e26157ce2e60facc6711595165c78/lib/Bio/Matrix/PSM/IO/meme.pm",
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
        index: 8488usize,
        id: "f7755a1dfa03f59c",
        pattern: "\\{[\\w\\x80-\\xFF]+\\}",
        engine: "PHP PCRE2",
        url: "https://github.com/symfony/symfony/blob/93fcc92c8bf9b9e444da19e2e24d801d39634bde/src/Symfony/Component/Routing/RouteCompiler.php",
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
        index: 4426usize,
        id: "85e92003de4336b1",
        pattern: "<meta[^>]+charset=[a-z0-9_\"-]+[^>]*>",
        engine: "PHP PCRE2",
        url: "https://github.com/roundcube/roundcubemail/blob/3283b0e9e86f38e73d8f3736857d48ab9c175867/program/actions/mail/index.php",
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
        index: 13543usize,
        id: "90f1cb197d8ef116",
        pattern: "max\\.\\s+Y\\s+(\\S+)\\s+\\S+\\s+\\S+\\s+(\\S+)",
        engine: "Perl Regexp",
        url: "https://github.com/bioperl/bioperl-live/blob/e0c4fec81a3e26157ce2e60facc6711595165c78/lib/Bio/Tools/Signalp.pm",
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
        index: 13545usize,
        id: "dd636946b2dca82f",
        pattern: "mean\\s+S\\s+(\\S+)\\s+\\S+\\s+\\S+\\s+(\\S+)",
        engine: "Perl Regexp",
        url: "https://github.com/bioperl/bioperl-live/blob/e0c4fec81a3e26157ce2e60facc6711595165c78/lib/Bio/Tools/Signalp.pm",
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
        index: 13243usize,
        id: "b2e5ba9408c36b9a",
        pattern: "eval\\s+'sub\\s+(\\w+)\\s.",
        engine: "Perl Regexp",
        url: "https://github.com/Perl/perl5/blob/5471ee4780a9d8b494a14df68e23d585ed0a6166/h2pl/mkvars",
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
        index: 3275usize,
        id: "1fa2d63beb9e103f",
        pattern: ",[^\\s.]+(?:\\.[^\\s.]+)",
        engine: "Perl Regexp",
        url: "https://github.com/oetiker/SmokePing/blob/54e23d2e48841e1579853dd45d0ed934965ef80a/lib/Smokeping/probes/WebProxyFilter.pm",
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
        index: 4975usize,
        id: "f671e3504ffb7388",
        pattern: "Microsoft Outlook 15\\.\\d+\\.\\d+",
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
        index: 13058usize,
        id: "a2250668564d7763",
        pattern: "alias\\s+(?:-group\\s+\\S+\\s+)",
        engine: "Perl Regexp",
        url: "https://github.com/git/git/blob/f78ce2f7b6df702f93d40b85d6bda92a3f65da79/git-send-email.perl",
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
        index: 13463usize,
        id: "c1257a7aab30f9c2",
        pattern: "image\\s+copy\\s+\\d+\\s*,\\s*\\d+\\s+\\d+\\s*,\\s*\\d+\\s*\\x22\\|",
        engine: "Suricata PCRE",
        url: "https://github.com/ptresearch/AttackDetection/blob/c97fab325bba4baaf7a80d1c2e398ffe7161a163/GraphicsMagick_shell_vulnerability/GraphicsMagick.rules",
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
        index: 221usize,
        id: "905b571356ebfb27",
        pattern: " at \\S+ line \\d+.*",
        engine: "Perl Regexp",
        url: "https://github.com/miyagawa/cpanminus/blob/c146b5b5f3426f9c957db929e39703ec5e1ec9a9/App-cpanminus/fatlib/CPAN/Meta/YAML.pm",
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
        index: 222usize,
        id: "2cb46b070c5fa946",
        pattern: " at \\S+ line \\d+.*\\n?",
        engine: "Perl Regexp",
        url: "https://github.com/git/git/blob/f78ce2f7b6df702f93d40b85d6bda92a3f65da79/gitweb/gitweb.perl",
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
        index: 4891usize,
        id: "56e502619f902453",
        pattern: "HbbTV/\\d+\\.\\d+\\.\\d+.{0,100}(firetv)-firefox-plugin (\\d+).(\\d+).(\\d+)",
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
        index: 4890usize,
        id: "0bb3d44788cc1deb",
        pattern: "HbbTV/\\d+\\.\\d+\\.\\d+ \\(;(Samsung);SmartTV([0-9]{4});.{0,200}MST12DEUC",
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
        index: 4889usize,
        id: "2d4891186d30f026",
        pattern: "HbbTV/\\d+\\.\\d+\\.\\d+ \\(;(Samsung);SmartTV([0-9]{4});.{0,200}FXPDEUC",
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
        index: 4886usize,
        id: "f01155408606b467",
        pattern: "HbbTV/\\d+\\.\\d+\\.\\d+ \\( ;(LG)E ;NetCast 3.0",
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
        index: 4887usize,
        id: "f89f80408ad7636a",
        pattern: "HbbTV/\\d+\\.\\d+\\.\\d+ \\( ;(LG)E ;NetCast 4.0",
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
        index: 13569usize,
        id: "98a8ea996b835c0f",
        pattern: "my\\s+\\$args\\s+=\\s+\\$args;",
        engine: "Perl Regexp",
        url: "https://github.com/bugzilla/bugzilla/blob/5756ec67b506c20ff4b2c32d80e6fcf35e536b76/contrib/extension-convert.pl",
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
        index: 210usize,
        id: "c6fa970093aa36c3",
        pattern: " \\d+ [.] \\d+ [.] \\d+ [.] \\d+ ",
        engine: "Perl Regexp",
        url: "https://github.com/Perl-Critic/Perl-Critic/blob/368a20326ab47ec7c4b800a2c943feea87cd183e/lib/Perl/Critic/Policy/RegularExpressions/ProhibitEscapedMetacharacters.pm",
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
        index: 211usize,
        id: "e53a6bb2806b1acb",
        pattern: " \\d+ \\. \\d+ \\. \\d+ \\. \\d+ ",
        engine: "Perl Regexp",
        url: "https://github.com/Perl-Critic/Perl-Critic/blob/368a20326ab47ec7c4b800a2c943feea87cd183e/lib/Perl/Critic/Policy/RegularExpressions/ProhibitEscapedMetacharacters.pm",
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
        index: 13900usize,
        id: "6514530cf5a0cb69",
        pattern: "warning: \\d+\\.\\d+\\.\\d+-compliant syntax, but you are running \\d+\\.\\d+\\.\\d+\\.",
        engine: "Ruby Onigmo",
        url: "https://github.com/Homebrew/brew/blob/129222b69eba9db6099742c4d1fd3ff49866b452/Library/Homebrew/warnings.rb",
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
    fn setup_rust_9d6b8331f70fdc00(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9D6B8331F70FDC00,
        GROUP_NAME,
        "count_rust_didremove_s_remote_9d6b8331f70fdc00"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9d6b8331f70fdc00)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9d6b8331f70fdc00)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9d6b8331f70fdc00)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9d6b8331f70fdc00)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9d6b8331f70fdc00)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9d6b8331f70fdc00)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9d6b8331f70fdc00)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9d6b8331f70fdc00)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9d6b8331f70fdc00)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9d6b8331f70fdc00)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9d6b8331f70fdc00)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9d6b8331f70fdc00)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9d6b8331f70fdc00)]
    fn rust_9d6b8331f70fdc00(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9d6b8331f70fdc00"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9d6b8331f70fdc00(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9D6B8331F70FDC00,
        GROUP_NAME,
        "count_rust_didremove_s_remote_9d6b8331f70fdc00"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9d6b8331f70fdc00)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9d6b8331f70fdc00)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9d6b8331f70fdc00)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9d6b8331f70fdc00)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9d6b8331f70fdc00)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9d6b8331f70fdc00)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9d6b8331f70fdc00)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9d6b8331f70fdc00)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9d6b8331f70fdc00)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9d6b8331f70fdc00)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9d6b8331f70fdc00)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9d6b8331f70fdc00)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9d6b8331f70fdc00)]
    fn reference_9d6b8331f70fdc00(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9d6b8331f70fdc00"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9f17310a53dff129(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9F17310A53DFF129,
        GROUP_NAME,
        "count_rust_appdata_local_temp_msdcsc_9f17310a53dff129"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9f17310a53dff129)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9f17310a53dff129)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9f17310a53dff129)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9f17310a53dff129)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9f17310a53dff129)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9f17310a53dff129)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9f17310a53dff129)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9f17310a53dff129)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9f17310a53dff129)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9f17310a53dff129)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9f17310a53dff129)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9f17310a53dff129)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9f17310a53dff129)]
    fn rust_9f17310a53dff129(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9f17310a53dff129"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9f17310a53dff129(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9F17310A53DFF129,
        GROUP_NAME,
        "count_rust_appdata_local_temp_msdcsc_9f17310a53dff129"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9f17310a53dff129)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9f17310a53dff129)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9f17310a53dff129)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9f17310a53dff129)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9f17310a53dff129)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9f17310a53dff129)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9f17310a53dff129)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9f17310a53dff129)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9f17310a53dff129)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9f17310a53dff129)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9f17310a53dff129)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9f17310a53dff129)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9f17310a53dff129)]
    fn reference_9f17310a53dff129(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9f17310a53dff129"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ac053e6c0cc85433(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_AC053E6C0CC85433,
        GROUP_NAME,
        "count_rust_created_an_attachment_id_ac053e6c0cc85433"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ac053e6c0cc85433)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ac053e6c0cc85433)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ac053e6c0cc85433)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ac053e6c0cc85433)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ac053e6c0cc85433)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ac053e6c0cc85433)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ac053e6c0cc85433)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ac053e6c0cc85433)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ac053e6c0cc85433)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ac053e6c0cc85433)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ac053e6c0cc85433)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ac053e6c0cc85433)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ac053e6c0cc85433)]
    fn rust_ac053e6c0cc85433(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ac053e6c0cc85433"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ac053e6c0cc85433(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_AC053E6C0CC85433,
        GROUP_NAME,
        "count_rust_created_an_attachment_id_ac053e6c0cc85433"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ac053e6c0cc85433)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ac053e6c0cc85433)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ac053e6c0cc85433)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ac053e6c0cc85433)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ac053e6c0cc85433)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ac053e6c0cc85433)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ac053e6c0cc85433)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ac053e6c0cc85433)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ac053e6c0cc85433)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ac053e6c0cc85433)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ac053e6c0cc85433)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ac053e6c0cc85433)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ac053e6c0cc85433)]
    fn reference_ac053e6c0cc85433(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ac053e6c0cc85433"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c4db0a07c2a0b4dc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C4DB0A07C2A0B4DC,
        GROUP_NAME,
        "count_rust_x_da_fa_f_c4db0a07c2a0b4dc"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c4db0a07c2a0b4dc)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c4db0a07c2a0b4dc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c4db0a07c2a0b4dc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c4db0a07c2a0b4dc)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c4db0a07c2a0b4dc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c4db0a07c2a0b4dc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c4db0a07c2a0b4dc)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c4db0a07c2a0b4dc)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c4db0a07c2a0b4dc)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c4db0a07c2a0b4dc)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c4db0a07c2a0b4dc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c4db0a07c2a0b4dc)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c4db0a07c2a0b4dc)]
    fn rust_c4db0a07c2a0b4dc(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c4db0a07c2a0b4dc"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c4db0a07c2a0b4dc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C4DB0A07C2A0B4DC,
        GROUP_NAME,
        "count_rust_x_da_fa_f_c4db0a07c2a0b4dc"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c4db0a07c2a0b4dc)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c4db0a07c2a0b4dc)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c4db0a07c2a0b4dc)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c4db0a07c2a0b4dc)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c4db0a07c2a0b4dc)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c4db0a07c2a0b4dc)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c4db0a07c2a0b4dc)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c4db0a07c2a0b4dc)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c4db0a07c2a0b4dc)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c4db0a07c2a0b4dc)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c4db0a07c2a0b4dc)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c4db0a07c2a0b4dc)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c4db0a07c2a0b4dc)]
    fn reference_c4db0a07c2a0b4dc(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c4db0a07c2a0b4dc"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c74ee4f2a6b76f00(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C74EE4F2A6B76F00,
        GROUP_NAME,
        "count_rust_puffin_d_ap_c74ee4f2a6b76f00"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c74ee4f2a6b76f00)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c74ee4f2a6b76f00)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c74ee4f2a6b76f00)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c74ee4f2a6b76f00)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c74ee4f2a6b76f00)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c74ee4f2a6b76f00)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c74ee4f2a6b76f00)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c74ee4f2a6b76f00)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c74ee4f2a6b76f00)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c74ee4f2a6b76f00)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c74ee4f2a6b76f00)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c74ee4f2a6b76f00)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c74ee4f2a6b76f00)]
    fn rust_c74ee4f2a6b76f00(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c74ee4f2a6b76f00"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c74ee4f2a6b76f00(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C74EE4F2A6B76F00,
        GROUP_NAME,
        "count_rust_puffin_d_ap_c74ee4f2a6b76f00"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c74ee4f2a6b76f00)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c74ee4f2a6b76f00)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c74ee4f2a6b76f00)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c74ee4f2a6b76f00)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c74ee4f2a6b76f00)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c74ee4f2a6b76f00)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c74ee4f2a6b76f00)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c74ee4f2a6b76f00)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c74ee4f2a6b76f00)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c74ee4f2a6b76f00)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c74ee4f2a6b76f00)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c74ee4f2a6b76f00)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c74ee4f2a6b76f00)]
    fn reference_c74ee4f2a6b76f00(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c74ee4f2a6b76f00"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c74ee8f2a6b775cc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C74EE8F2A6B775CC,
        GROUP_NAME,
        "count_rust_puffin_d_at_c74ee8f2a6b775cc"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c74ee8f2a6b775cc)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c74ee8f2a6b775cc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c74ee8f2a6b775cc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c74ee8f2a6b775cc)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c74ee8f2a6b775cc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c74ee8f2a6b775cc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c74ee8f2a6b775cc)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c74ee8f2a6b775cc)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c74ee8f2a6b775cc)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c74ee8f2a6b775cc)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c74ee8f2a6b775cc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c74ee8f2a6b775cc)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c74ee8f2a6b775cc)]
    fn rust_c74ee8f2a6b775cc(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c74ee8f2a6b775cc"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c74ee8f2a6b775cc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C74EE8F2A6B775CC,
        GROUP_NAME,
        "count_rust_puffin_d_at_c74ee8f2a6b775cc"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c74ee8f2a6b775cc)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c74ee8f2a6b775cc)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c74ee8f2a6b775cc)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c74ee8f2a6b775cc)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c74ee8f2a6b775cc)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c74ee8f2a6b775cc)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c74ee8f2a6b775cc)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c74ee8f2a6b775cc)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c74ee8f2a6b775cc)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c74ee8f2a6b775cc)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c74ee8f2a6b775cc)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c74ee8f2a6b775cc)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c74ee8f2a6b775cc)]
    fn reference_c74ee8f2a6b775cc(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c74ee8f2a6b775cc"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c76a34f2a6cebea8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C76A34F2A6CEBEA8,
        GROUP_NAME,
        "count_rust_puffin_d_ip_c76a34f2a6cebea8"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c76a34f2a6cebea8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c76a34f2a6cebea8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c76a34f2a6cebea8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c76a34f2a6cebea8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c76a34f2a6cebea8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c76a34f2a6cebea8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c76a34f2a6cebea8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c76a34f2a6cebea8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c76a34f2a6cebea8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c76a34f2a6cebea8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c76a34f2a6cebea8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c76a34f2a6cebea8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c76a34f2a6cebea8)]
    fn rust_c76a34f2a6cebea8(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c76a34f2a6cebea8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c76a34f2a6cebea8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C76A34F2A6CEBEA8,
        GROUP_NAME,
        "count_rust_puffin_d_ip_c76a34f2a6cebea8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c76a34f2a6cebea8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c76a34f2a6cebea8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c76a34f2a6cebea8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c76a34f2a6cebea8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c76a34f2a6cebea8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c76a34f2a6cebea8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c76a34f2a6cebea8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c76a34f2a6cebea8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c76a34f2a6cebea8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c76a34f2a6cebea8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c76a34f2a6cebea8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c76a34f2a6cebea8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c76a34f2a6cebea8)]
    fn reference_c76a34f2a6cebea8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c76a34f2a6cebea8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c76a38f2a6cec574(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C76A38F2A6CEC574,
        GROUP_NAME,
        "count_rust_puffin_d_it_c76a38f2a6cec574"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c76a38f2a6cec574)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c76a38f2a6cec574)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c76a38f2a6cec574)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c76a38f2a6cec574)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c76a38f2a6cec574)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c76a38f2a6cec574)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c76a38f2a6cec574)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c76a38f2a6cec574)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c76a38f2a6cec574)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c76a38f2a6cec574)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c76a38f2a6cec574)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c76a38f2a6cec574)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c76a38f2a6cec574)]
    fn rust_c76a38f2a6cec574(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c76a38f2a6cec574"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c76a38f2a6cec574(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C76A38F2A6CEC574,
        GROUP_NAME,
        "count_rust_puffin_d_it_c76a38f2a6cec574"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c76a38f2a6cec574)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c76a38f2a6cec574)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c76a38f2a6cec574)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c76a38f2a6cec574)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c76a38f2a6cec574)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c76a38f2a6cec574)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c76a38f2a6cec574)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c76a38f2a6cec574)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c76a38f2a6cec574)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c76a38f2a6cec574)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c76a38f2a6cec574)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c76a38f2a6cec574)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c76a38f2a6cec574)]
    fn reference_c76a38f2a6cec574(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c76a38f2a6cec574"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_cfe9a362375ebe04(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_CFE9A362375EBE04,
        GROUP_NAME,
        "count_rust_revision_d_cfe9a362375ebe04"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_cfe9a362375ebe04)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_cfe9a362375ebe04)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_cfe9a362375ebe04)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_cfe9a362375ebe04)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_cfe9a362375ebe04)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_cfe9a362375ebe04)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_cfe9a362375ebe04)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_cfe9a362375ebe04)]
    #[bench::space_run(args = (8usize), setup = setup_rust_cfe9a362375ebe04)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_cfe9a362375ebe04)]
    #[bench::alternating(args = (10usize), setup = setup_rust_cfe9a362375ebe04)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_cfe9a362375ebe04)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_cfe9a362375ebe04)]
    fn rust_cfe9a362375ebe04(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_cfe9a362375ebe04"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_cfe9a362375ebe04(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CFE9A362375EBE04,
        GROUP_NAME,
        "count_rust_revision_d_cfe9a362375ebe04"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_cfe9a362375ebe04)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_cfe9a362375ebe04)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_cfe9a362375ebe04)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_cfe9a362375ebe04)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_cfe9a362375ebe04)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_cfe9a362375ebe04)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_cfe9a362375ebe04)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_cfe9a362375ebe04)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_cfe9a362375ebe04)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_cfe9a362375ebe04)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_cfe9a362375ebe04)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_cfe9a362375ebe04)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_cfe9a362375ebe04)]
    fn reference_cfe9a362375ebe04(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_cfe9a362375ebe04"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d5f9da12dea0277f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D5F9DA12DEA0277F,
        GROUP_NAME,
        "count_rust_gist_githubusercontent_com_r_d5f9da12dea0277f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d5f9da12dea0277f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d5f9da12dea0277f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d5f9da12dea0277f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d5f9da12dea0277f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d5f9da12dea0277f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d5f9da12dea0277f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d5f9da12dea0277f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d5f9da12dea0277f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d5f9da12dea0277f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d5f9da12dea0277f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d5f9da12dea0277f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d5f9da12dea0277f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d5f9da12dea0277f)]
    fn rust_d5f9da12dea0277f(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d5f9da12dea0277f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d5f9da12dea0277f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D5F9DA12DEA0277F,
        GROUP_NAME,
        "count_rust_gist_githubusercontent_com_r_d5f9da12dea0277f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d5f9da12dea0277f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d5f9da12dea0277f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d5f9da12dea0277f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d5f9da12dea0277f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d5f9da12dea0277f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d5f9da12dea0277f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d5f9da12dea0277f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d5f9da12dea0277f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d5f9da12dea0277f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d5f9da12dea0277f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d5f9da12dea0277f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d5f9da12dea0277f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d5f9da12dea0277f)]
    fn reference_d5f9da12dea0277f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d5f9da12dea0277f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e2cbea616c1ab31e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E2CBEA616C1AB31E,
        GROUP_NAME,
        "count_rust_pattern_e2cbea616c1ab31e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e2cbea616c1ab31e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e2cbea616c1ab31e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e2cbea616c1ab31e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e2cbea616c1ab31e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e2cbea616c1ab31e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e2cbea616c1ab31e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e2cbea616c1ab31e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e2cbea616c1ab31e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e2cbea616c1ab31e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e2cbea616c1ab31e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e2cbea616c1ab31e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e2cbea616c1ab31e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e2cbea616c1ab31e)]
    fn rust_e2cbea616c1ab31e(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e2cbea616c1ab31e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e2cbea616c1ab31e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E2CBEA616C1AB31E,
        GROUP_NAME,
        "count_rust_pattern_e2cbea616c1ab31e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e2cbea616c1ab31e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e2cbea616c1ab31e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e2cbea616c1ab31e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e2cbea616c1ab31e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e2cbea616c1ab31e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e2cbea616c1ab31e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e2cbea616c1ab31e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e2cbea616c1ab31e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e2cbea616c1ab31e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e2cbea616c1ab31e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e2cbea616c1ab31e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e2cbea616c1ab31e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e2cbea616c1ab31e)]
    fn reference_e2cbea616c1ab31e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e2cbea616c1ab31e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e9294790a7d805bf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E9294790A7D805BF,
        GROUP_NAME,
        "count_rust_position_specific_s_scoring_e9294790a7d805bf"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e9294790a7d805bf)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e9294790a7d805bf)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e9294790a7d805bf)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e9294790a7d805bf)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e9294790a7d805bf)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e9294790a7d805bf)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e9294790a7d805bf)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e9294790a7d805bf)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e9294790a7d805bf)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e9294790a7d805bf)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e9294790a7d805bf)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e9294790a7d805bf)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e9294790a7d805bf)]
    fn rust_e9294790a7d805bf(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e9294790a7d805bf"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e9294790a7d805bf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E9294790A7D805BF,
        GROUP_NAME,
        "count_rust_position_specific_s_scoring_e9294790a7d805bf"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e9294790a7d805bf)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e9294790a7d805bf)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e9294790a7d805bf)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e9294790a7d805bf)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e9294790a7d805bf)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e9294790a7d805bf)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e9294790a7d805bf)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e9294790a7d805bf)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e9294790a7d805bf)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e9294790a7d805bf)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e9294790a7d805bf)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e9294790a7d805bf)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e9294790a7d805bf)]
    fn reference_e9294790a7d805bf(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e9294790a7d805bf"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f7755a1dfa03f59c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F7755A1DFA03F59C,
        GROUP_NAME,
        "count_rust_w_x80_xff_f7755a1dfa03f59c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f7755a1dfa03f59c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f7755a1dfa03f59c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f7755a1dfa03f59c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f7755a1dfa03f59c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f7755a1dfa03f59c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f7755a1dfa03f59c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f7755a1dfa03f59c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f7755a1dfa03f59c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f7755a1dfa03f59c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f7755a1dfa03f59c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f7755a1dfa03f59c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f7755a1dfa03f59c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f7755a1dfa03f59c)]
    fn rust_f7755a1dfa03f59c(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f7755a1dfa03f59c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f7755a1dfa03f59c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F7755A1DFA03F59C,
        GROUP_NAME,
        "count_rust_w_x80_xff_f7755a1dfa03f59c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f7755a1dfa03f59c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f7755a1dfa03f59c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f7755a1dfa03f59c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f7755a1dfa03f59c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f7755a1dfa03f59c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f7755a1dfa03f59c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f7755a1dfa03f59c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f7755a1dfa03f59c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f7755a1dfa03f59c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f7755a1dfa03f59c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f7755a1dfa03f59c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f7755a1dfa03f59c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f7755a1dfa03f59c)]
    fn reference_f7755a1dfa03f59c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f7755a1dfa03f59c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_85e92003de4336b1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_85E92003DE4336B1,
        GROUP_NAME,
        "count_rust_meta_charset_a_z0_85e92003de4336b1"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_85e92003de4336b1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_85e92003de4336b1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_85e92003de4336b1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_85e92003de4336b1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_85e92003de4336b1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_85e92003de4336b1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_85e92003de4336b1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_85e92003de4336b1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_85e92003de4336b1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_85e92003de4336b1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_85e92003de4336b1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_85e92003de4336b1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_85e92003de4336b1)]
    fn rust_85e92003de4336b1(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_85e92003de4336b1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_85e92003de4336b1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_85E92003DE4336B1,
        GROUP_NAME,
        "count_rust_meta_charset_a_z0_85e92003de4336b1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_85e92003de4336b1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_85e92003de4336b1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_85e92003de4336b1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_85e92003de4336b1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_85e92003de4336b1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_85e92003de4336b1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_85e92003de4336b1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_85e92003de4336b1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_85e92003de4336b1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_85e92003de4336b1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_85e92003de4336b1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_85e92003de4336b1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_85e92003de4336b1)]
    fn reference_85e92003de4336b1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_85e92003de4336b1"
        );
        std::hint::black_box(result)
    }
    fn setup_native_90f1cb197d8ef116(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_90F1CB197D8EF116,
        GROUP_NAME,
        "count_pcre_max_s_y_s_90f1cb197d8ef116"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_90f1cb197d8ef116)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_90f1cb197d8ef116)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_90f1cb197d8ef116)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_90f1cb197d8ef116)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_90f1cb197d8ef116)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_90f1cb197d8ef116)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_90f1cb197d8ef116)]
    #[bench::zero_run(args = (7usize), setup = setup_native_90f1cb197d8ef116)]
    #[bench::space_run(args = (8usize), setup = setup_native_90f1cb197d8ef116)]
    #[bench::newline_run(args = (9usize), setup = setup_native_90f1cb197d8ef116)]
    #[bench::alternating(args = (10usize), setup = setup_native_90f1cb197d8ef116)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_90f1cb197d8ef116)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_90f1cb197d8ef116)]
    fn native_90f1cb197d8ef116(input: support::Input) -> usize {
        let result = native_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_90f1cb197d8ef116"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_90f1cb197d8ef116(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_90F1CB197D8EF116,
        GROUP_NAME,
        "count_rust_max_s_y_s_90f1cb197d8ef116"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_90f1cb197d8ef116)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_90f1cb197d8ef116)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_90f1cb197d8ef116)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_90f1cb197d8ef116)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_90f1cb197d8ef116)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_90f1cb197d8ef116)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_90f1cb197d8ef116)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_90f1cb197d8ef116)]
    #[bench::space_run(args = (8usize), setup = setup_rust_90f1cb197d8ef116)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_90f1cb197d8ef116)]
    #[bench::alternating(args = (10usize), setup = setup_rust_90f1cb197d8ef116)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_90f1cb197d8ef116)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_90f1cb197d8ef116)]
    fn rust_90f1cb197d8ef116(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_90f1cb197d8ef116"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_90f1cb197d8ef116(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_90F1CB197D8EF116,
        GROUP_NAME,
        "count_rust_max_s_y_s_90f1cb197d8ef116"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_90f1cb197d8ef116)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_90f1cb197d8ef116)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_90f1cb197d8ef116)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_90f1cb197d8ef116)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_90f1cb197d8ef116)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_90f1cb197d8ef116)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_90f1cb197d8ef116)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_90f1cb197d8ef116)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_90f1cb197d8ef116)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_90f1cb197d8ef116)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_90f1cb197d8ef116)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_90f1cb197d8ef116)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_90f1cb197d8ef116)]
    fn reference_90f1cb197d8ef116(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_90f1cb197d8ef116"
        );
        std::hint::black_box(result)
    }
    fn setup_native_dd636946b2dca82f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_DD636946B2DCA82F,
        GROUP_NAME,
        "count_pcre_mean_s_s_s_dd636946b2dca82f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_dd636946b2dca82f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_dd636946b2dca82f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_dd636946b2dca82f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_dd636946b2dca82f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_dd636946b2dca82f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_dd636946b2dca82f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_dd636946b2dca82f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_dd636946b2dca82f)]
    #[bench::space_run(args = (8usize), setup = setup_native_dd636946b2dca82f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_dd636946b2dca82f)]
    #[bench::alternating(args = (10usize), setup = setup_native_dd636946b2dca82f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_dd636946b2dca82f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_dd636946b2dca82f)]
    fn native_dd636946b2dca82f(input: support::Input) -> usize {
        let result = native_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_dd636946b2dca82f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_dd636946b2dca82f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_DD636946B2DCA82F,
        GROUP_NAME,
        "count_rust_mean_s_s_s_dd636946b2dca82f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_dd636946b2dca82f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_dd636946b2dca82f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_dd636946b2dca82f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_dd636946b2dca82f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_dd636946b2dca82f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_dd636946b2dca82f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_dd636946b2dca82f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_dd636946b2dca82f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_dd636946b2dca82f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_dd636946b2dca82f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_dd636946b2dca82f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_dd636946b2dca82f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_dd636946b2dca82f)]
    fn rust_dd636946b2dca82f(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_dd636946b2dca82f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_dd636946b2dca82f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DD636946B2DCA82F,
        GROUP_NAME,
        "count_rust_mean_s_s_s_dd636946b2dca82f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_dd636946b2dca82f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_dd636946b2dca82f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_dd636946b2dca82f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_dd636946b2dca82f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_dd636946b2dca82f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_dd636946b2dca82f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_dd636946b2dca82f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_dd636946b2dca82f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_dd636946b2dca82f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_dd636946b2dca82f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_dd636946b2dca82f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_dd636946b2dca82f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_dd636946b2dca82f)]
    fn reference_dd636946b2dca82f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_dd636946b2dca82f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b2e5ba9408c36b9a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B2E5BA9408C36B9A,
        GROUP_NAME,
        "count_pcre_eval_s_sub_s_b2e5ba9408c36b9a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b2e5ba9408c36b9a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b2e5ba9408c36b9a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b2e5ba9408c36b9a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b2e5ba9408c36b9a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b2e5ba9408c36b9a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b2e5ba9408c36b9a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b2e5ba9408c36b9a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b2e5ba9408c36b9a)]
    #[bench::space_run(args = (8usize), setup = setup_native_b2e5ba9408c36b9a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b2e5ba9408c36b9a)]
    #[bench::alternating(args = (10usize), setup = setup_native_b2e5ba9408c36b9a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b2e5ba9408c36b9a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b2e5ba9408c36b9a)]
    fn native_b2e5ba9408c36b9a(input: support::Input) -> usize {
        let result = native_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b2e5ba9408c36b9a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b2e5ba9408c36b9a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B2E5BA9408C36B9A,
        GROUP_NAME,
        "count_rust_eval_s_sub_s_b2e5ba9408c36b9a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b2e5ba9408c36b9a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b2e5ba9408c36b9a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b2e5ba9408c36b9a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b2e5ba9408c36b9a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b2e5ba9408c36b9a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b2e5ba9408c36b9a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b2e5ba9408c36b9a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b2e5ba9408c36b9a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b2e5ba9408c36b9a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b2e5ba9408c36b9a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b2e5ba9408c36b9a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b2e5ba9408c36b9a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b2e5ba9408c36b9a)]
    fn rust_b2e5ba9408c36b9a(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b2e5ba9408c36b9a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b2e5ba9408c36b9a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B2E5BA9408C36B9A,
        GROUP_NAME,
        "count_rust_eval_s_sub_s_b2e5ba9408c36b9a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b2e5ba9408c36b9a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b2e5ba9408c36b9a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b2e5ba9408c36b9a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b2e5ba9408c36b9a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b2e5ba9408c36b9a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b2e5ba9408c36b9a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b2e5ba9408c36b9a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b2e5ba9408c36b9a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b2e5ba9408c36b9a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b2e5ba9408c36b9a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b2e5ba9408c36b9a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b2e5ba9408c36b9a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b2e5ba9408c36b9a)]
    fn reference_b2e5ba9408c36b9a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b2e5ba9408c36b9a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1fa2d63beb9e103f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_1FA2D63BEB9E103F, GROUP_NAME, "count_rust_s_s_1fa2d63beb9e103f")]
    #[bench::empty(args = (0usize), setup = setup_rust_1fa2d63beb9e103f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1fa2d63beb9e103f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1fa2d63beb9e103f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1fa2d63beb9e103f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1fa2d63beb9e103f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1fa2d63beb9e103f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1fa2d63beb9e103f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1fa2d63beb9e103f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1fa2d63beb9e103f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1fa2d63beb9e103f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1fa2d63beb9e103f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1fa2d63beb9e103f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1fa2d63beb9e103f)]
    fn rust_1fa2d63beb9e103f(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1fa2d63beb9e103f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1fa2d63beb9e103f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1FA2D63BEB9E103F,
        GROUP_NAME,
        "count_rust_s_s_1fa2d63beb9e103f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1fa2d63beb9e103f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1fa2d63beb9e103f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1fa2d63beb9e103f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1fa2d63beb9e103f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1fa2d63beb9e103f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1fa2d63beb9e103f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1fa2d63beb9e103f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1fa2d63beb9e103f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1fa2d63beb9e103f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1fa2d63beb9e103f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1fa2d63beb9e103f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1fa2d63beb9e103f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1fa2d63beb9e103f)]
    fn reference_1fa2d63beb9e103f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1fa2d63beb9e103f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f671e3504ffb7388(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F671E3504FFB7388,
        GROUP_NAME,
        "count_rust_microsoft_outlook_15_d_f671e3504ffb7388"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f671e3504ffb7388)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f671e3504ffb7388)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f671e3504ffb7388)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f671e3504ffb7388)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f671e3504ffb7388)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f671e3504ffb7388)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f671e3504ffb7388)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f671e3504ffb7388)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f671e3504ffb7388)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f671e3504ffb7388)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f671e3504ffb7388)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f671e3504ffb7388)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f671e3504ffb7388)]
    fn rust_f671e3504ffb7388(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f671e3504ffb7388"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f671e3504ffb7388(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F671E3504FFB7388,
        GROUP_NAME,
        "count_rust_microsoft_outlook_15_d_f671e3504ffb7388"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f671e3504ffb7388)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f671e3504ffb7388)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f671e3504ffb7388)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f671e3504ffb7388)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f671e3504ffb7388)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f671e3504ffb7388)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f671e3504ffb7388)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f671e3504ffb7388)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f671e3504ffb7388)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f671e3504ffb7388)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f671e3504ffb7388)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f671e3504ffb7388)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f671e3504ffb7388)]
    fn reference_f671e3504ffb7388(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f671e3504ffb7388"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a2250668564d7763(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A2250668564D7763,
        GROUP_NAME,
        "count_rust_alias_s_group_s_a2250668564d7763"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a2250668564d7763)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a2250668564d7763)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a2250668564d7763)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a2250668564d7763)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a2250668564d7763)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a2250668564d7763)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a2250668564d7763)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a2250668564d7763)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a2250668564d7763)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a2250668564d7763)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a2250668564d7763)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a2250668564d7763)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a2250668564d7763)]
    fn rust_a2250668564d7763(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a2250668564d7763"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a2250668564d7763(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A2250668564D7763,
        GROUP_NAME,
        "count_rust_alias_s_group_s_a2250668564d7763"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a2250668564d7763)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a2250668564d7763)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a2250668564d7763)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a2250668564d7763)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a2250668564d7763)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a2250668564d7763)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a2250668564d7763)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a2250668564d7763)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a2250668564d7763)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a2250668564d7763)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a2250668564d7763)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a2250668564d7763)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a2250668564d7763)]
    fn reference_a2250668564d7763(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a2250668564d7763"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c1257a7aab30f9c2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C1257A7AAB30F9C2,
        GROUP_NAME,
        "count_rust_image_s_copy_s_c1257a7aab30f9c2"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c1257a7aab30f9c2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c1257a7aab30f9c2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c1257a7aab30f9c2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c1257a7aab30f9c2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c1257a7aab30f9c2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c1257a7aab30f9c2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c1257a7aab30f9c2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c1257a7aab30f9c2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c1257a7aab30f9c2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c1257a7aab30f9c2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c1257a7aab30f9c2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c1257a7aab30f9c2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c1257a7aab30f9c2)]
    fn rust_c1257a7aab30f9c2(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c1257a7aab30f9c2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c1257a7aab30f9c2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C1257A7AAB30F9C2,
        GROUP_NAME,
        "count_rust_image_s_copy_s_c1257a7aab30f9c2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c1257a7aab30f9c2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c1257a7aab30f9c2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c1257a7aab30f9c2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c1257a7aab30f9c2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c1257a7aab30f9c2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c1257a7aab30f9c2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c1257a7aab30f9c2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c1257a7aab30f9c2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c1257a7aab30f9c2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c1257a7aab30f9c2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c1257a7aab30f9c2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c1257a7aab30f9c2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c1257a7aab30f9c2)]
    fn reference_c1257a7aab30f9c2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c1257a7aab30f9c2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_905b571356ebfb27(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_905B571356EBFB27,
        GROUP_NAME,
        "count_rust_at_s_line_d_905b571356ebfb27"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_905b571356ebfb27)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_905b571356ebfb27)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_905b571356ebfb27)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_905b571356ebfb27)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_905b571356ebfb27)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_905b571356ebfb27)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_905b571356ebfb27)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_905b571356ebfb27)]
    #[bench::space_run(args = (8usize), setup = setup_rust_905b571356ebfb27)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_905b571356ebfb27)]
    #[bench::alternating(args = (10usize), setup = setup_rust_905b571356ebfb27)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_905b571356ebfb27)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_905b571356ebfb27)]
    fn rust_905b571356ebfb27(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_905b571356ebfb27"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_905b571356ebfb27(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_905B571356EBFB27,
        GROUP_NAME,
        "count_rust_at_s_line_d_905b571356ebfb27"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_905b571356ebfb27)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_905b571356ebfb27)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_905b571356ebfb27)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_905b571356ebfb27)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_905b571356ebfb27)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_905b571356ebfb27)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_905b571356ebfb27)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_905b571356ebfb27)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_905b571356ebfb27)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_905b571356ebfb27)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_905b571356ebfb27)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_905b571356ebfb27)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_905b571356ebfb27)]
    fn reference_905b571356ebfb27(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_905b571356ebfb27"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2cb46b070c5fa946(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2CB46B070C5FA946,
        GROUP_NAME,
        "count_rust_at_s_line_d_2cb46b070c5fa946"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2cb46b070c5fa946)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2cb46b070c5fa946)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2cb46b070c5fa946)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2cb46b070c5fa946)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2cb46b070c5fa946)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2cb46b070c5fa946)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2cb46b070c5fa946)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2cb46b070c5fa946)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2cb46b070c5fa946)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2cb46b070c5fa946)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2cb46b070c5fa946)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2cb46b070c5fa946)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2cb46b070c5fa946)]
    fn rust_2cb46b070c5fa946(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2cb46b070c5fa946"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2cb46b070c5fa946(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2CB46B070C5FA946,
        GROUP_NAME,
        "count_rust_at_s_line_d_2cb46b070c5fa946"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2cb46b070c5fa946)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2cb46b070c5fa946)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2cb46b070c5fa946)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2cb46b070c5fa946)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2cb46b070c5fa946)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2cb46b070c5fa946)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2cb46b070c5fa946)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2cb46b070c5fa946)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2cb46b070c5fa946)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2cb46b070c5fa946)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2cb46b070c5fa946)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2cb46b070c5fa946)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2cb46b070c5fa946)]
    fn reference_2cb46b070c5fa946(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2cb46b070c5fa946"
        );
        std::hint::black_box(result)
    }
    fn setup_native_56e502619f902453(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_56E502619F902453,
        GROUP_NAME,
        "count_pcre_hbbtv_d_d_d_56e502619f902453"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_56e502619f902453)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_56e502619f902453)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_56e502619f902453)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_56e502619f902453)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_56e502619f902453)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_56e502619f902453)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_56e502619f902453)]
    #[bench::zero_run(args = (7usize), setup = setup_native_56e502619f902453)]
    #[bench::space_run(args = (8usize), setup = setup_native_56e502619f902453)]
    #[bench::newline_run(args = (9usize), setup = setup_native_56e502619f902453)]
    #[bench::alternating(args = (10usize), setup = setup_native_56e502619f902453)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_56e502619f902453)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_56e502619f902453)]
    fn native_56e502619f902453(input: support::Input) -> usize {
        let result = native_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_56e502619f902453"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_56e502619f902453(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_56E502619F902453,
        GROUP_NAME,
        "count_rust_hbbtv_d_d_d_56e502619f902453"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_56e502619f902453)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_56e502619f902453)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_56e502619f902453)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_56e502619f902453)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_56e502619f902453)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_56e502619f902453)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_56e502619f902453)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_56e502619f902453)]
    #[bench::space_run(args = (8usize), setup = setup_rust_56e502619f902453)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_56e502619f902453)]
    #[bench::alternating(args = (10usize), setup = setup_rust_56e502619f902453)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_56e502619f902453)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_56e502619f902453)]
    fn rust_56e502619f902453(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_56e502619f902453"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_56e502619f902453(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_56E502619F902453,
        GROUP_NAME,
        "count_rust_hbbtv_d_d_d_56e502619f902453"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_56e502619f902453)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_56e502619f902453)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_56e502619f902453)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_56e502619f902453)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_56e502619f902453)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_56e502619f902453)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_56e502619f902453)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_56e502619f902453)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_56e502619f902453)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_56e502619f902453)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_56e502619f902453)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_56e502619f902453)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_56e502619f902453)]
    fn reference_56e502619f902453(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_56e502619f902453"
        );
        std::hint::black_box(result)
    }
    fn setup_native_0bb3d44788cc1deb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_0BB3D44788CC1DEB,
        GROUP_NAME,
        "count_pcre_hbbtv_d_d_d_0bb3d44788cc1deb"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_0bb3d44788cc1deb)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_0bb3d44788cc1deb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_0bb3d44788cc1deb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_0bb3d44788cc1deb)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_0bb3d44788cc1deb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_0bb3d44788cc1deb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_0bb3d44788cc1deb)]
    #[bench::zero_run(args = (7usize), setup = setup_native_0bb3d44788cc1deb)]
    #[bench::space_run(args = (8usize), setup = setup_native_0bb3d44788cc1deb)]
    #[bench::newline_run(args = (9usize), setup = setup_native_0bb3d44788cc1deb)]
    #[bench::alternating(args = (10usize), setup = setup_native_0bb3d44788cc1deb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_0bb3d44788cc1deb)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_0bb3d44788cc1deb)]
    fn native_0bb3d44788cc1deb(input: support::Input) -> usize {
        let result = native_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_0bb3d44788cc1deb"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0bb3d44788cc1deb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0BB3D44788CC1DEB,
        GROUP_NAME,
        "count_rust_hbbtv_d_d_d_0bb3d44788cc1deb"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0bb3d44788cc1deb)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0bb3d44788cc1deb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0bb3d44788cc1deb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0bb3d44788cc1deb)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0bb3d44788cc1deb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0bb3d44788cc1deb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0bb3d44788cc1deb)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0bb3d44788cc1deb)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0bb3d44788cc1deb)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0bb3d44788cc1deb)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0bb3d44788cc1deb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0bb3d44788cc1deb)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0bb3d44788cc1deb)]
    fn rust_0bb3d44788cc1deb(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0bb3d44788cc1deb"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0bb3d44788cc1deb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0BB3D44788CC1DEB,
        GROUP_NAME,
        "count_rust_hbbtv_d_d_d_0bb3d44788cc1deb"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0bb3d44788cc1deb)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0bb3d44788cc1deb)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0bb3d44788cc1deb)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0bb3d44788cc1deb)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0bb3d44788cc1deb)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0bb3d44788cc1deb)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0bb3d44788cc1deb)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0bb3d44788cc1deb)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0bb3d44788cc1deb)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0bb3d44788cc1deb)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0bb3d44788cc1deb)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0bb3d44788cc1deb)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0bb3d44788cc1deb)]
    fn reference_0bb3d44788cc1deb(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0bb3d44788cc1deb"
        );
        std::hint::black_box(result)
    }
    fn setup_native_2d4891186d30f026(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_2D4891186D30F026,
        GROUP_NAME,
        "count_pcre_hbbtv_d_d_d_2d4891186d30f026"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_2d4891186d30f026)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_2d4891186d30f026)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_2d4891186d30f026)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_2d4891186d30f026)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_2d4891186d30f026)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_2d4891186d30f026)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_2d4891186d30f026)]
    #[bench::zero_run(args = (7usize), setup = setup_native_2d4891186d30f026)]
    #[bench::space_run(args = (8usize), setup = setup_native_2d4891186d30f026)]
    #[bench::newline_run(args = (9usize), setup = setup_native_2d4891186d30f026)]
    #[bench::alternating(args = (10usize), setup = setup_native_2d4891186d30f026)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_2d4891186d30f026)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_2d4891186d30f026)]
    fn native_2d4891186d30f026(input: support::Input) -> usize {
        let result = native_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_2d4891186d30f026"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2d4891186d30f026(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2D4891186D30F026,
        GROUP_NAME,
        "count_rust_hbbtv_d_d_d_2d4891186d30f026"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2d4891186d30f026)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2d4891186d30f026)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2d4891186d30f026)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2d4891186d30f026)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2d4891186d30f026)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2d4891186d30f026)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2d4891186d30f026)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2d4891186d30f026)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2d4891186d30f026)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2d4891186d30f026)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2d4891186d30f026)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2d4891186d30f026)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2d4891186d30f026)]
    fn rust_2d4891186d30f026(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2d4891186d30f026"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2d4891186d30f026(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2D4891186D30F026,
        GROUP_NAME,
        "count_rust_hbbtv_d_d_d_2d4891186d30f026"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2d4891186d30f026)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2d4891186d30f026)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2d4891186d30f026)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2d4891186d30f026)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2d4891186d30f026)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2d4891186d30f026)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2d4891186d30f026)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2d4891186d30f026)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2d4891186d30f026)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2d4891186d30f026)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2d4891186d30f026)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2d4891186d30f026)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2d4891186d30f026)]
    fn reference_2d4891186d30f026(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2d4891186d30f026"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f01155408606b467(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F01155408606B467,
        GROUP_NAME,
        "count_rust_hbbtv_d_d_d_f01155408606b467"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f01155408606b467)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f01155408606b467)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f01155408606b467)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f01155408606b467)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f01155408606b467)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f01155408606b467)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f01155408606b467)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f01155408606b467)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f01155408606b467)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f01155408606b467)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f01155408606b467)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f01155408606b467)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f01155408606b467)]
    fn rust_f01155408606b467(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f01155408606b467"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f01155408606b467(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F01155408606B467,
        GROUP_NAME,
        "count_rust_hbbtv_d_d_d_f01155408606b467"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f01155408606b467)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f01155408606b467)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f01155408606b467)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f01155408606b467)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f01155408606b467)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f01155408606b467)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f01155408606b467)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f01155408606b467)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f01155408606b467)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f01155408606b467)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f01155408606b467)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f01155408606b467)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f01155408606b467)]
    fn reference_f01155408606b467(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f01155408606b467"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f89f80408ad7636a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F89F80408AD7636A,
        GROUP_NAME,
        "count_rust_hbbtv_d_d_d_f89f80408ad7636a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f89f80408ad7636a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f89f80408ad7636a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f89f80408ad7636a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f89f80408ad7636a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f89f80408ad7636a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f89f80408ad7636a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f89f80408ad7636a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f89f80408ad7636a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f89f80408ad7636a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f89f80408ad7636a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f89f80408ad7636a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f89f80408ad7636a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f89f80408ad7636a)]
    fn rust_f89f80408ad7636a(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f89f80408ad7636a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f89f80408ad7636a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F89F80408AD7636A,
        GROUP_NAME,
        "count_rust_hbbtv_d_d_d_f89f80408ad7636a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f89f80408ad7636a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f89f80408ad7636a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f89f80408ad7636a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f89f80408ad7636a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f89f80408ad7636a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f89f80408ad7636a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f89f80408ad7636a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f89f80408ad7636a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f89f80408ad7636a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f89f80408ad7636a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f89f80408ad7636a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f89f80408ad7636a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f89f80408ad7636a)]
    fn reference_f89f80408ad7636a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f89f80408ad7636a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_98a8ea996b835c0f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_98A8EA996B835C0F,
        GROUP_NAME,
        "count_rust_my_s_args_s_98a8ea996b835c0f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_98a8ea996b835c0f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_98a8ea996b835c0f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_98a8ea996b835c0f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_98a8ea996b835c0f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_98a8ea996b835c0f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_98a8ea996b835c0f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_98a8ea996b835c0f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_98a8ea996b835c0f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_98a8ea996b835c0f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_98a8ea996b835c0f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_98a8ea996b835c0f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_98a8ea996b835c0f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_98a8ea996b835c0f)]
    fn rust_98a8ea996b835c0f(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_98a8ea996b835c0f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_98a8ea996b835c0f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_98A8EA996B835C0F,
        GROUP_NAME,
        "count_rust_my_s_args_s_98a8ea996b835c0f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_98a8ea996b835c0f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_98a8ea996b835c0f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_98a8ea996b835c0f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_98a8ea996b835c0f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_98a8ea996b835c0f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_98a8ea996b835c0f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_98a8ea996b835c0f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_98a8ea996b835c0f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_98a8ea996b835c0f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_98a8ea996b835c0f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_98a8ea996b835c0f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_98a8ea996b835c0f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_98a8ea996b835c0f)]
    fn reference_98a8ea996b835c0f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_98a8ea996b835c0f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c6fa970093aa36c3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C6FA970093AA36C3,
        GROUP_NAME,
        "count_rust_d_d_d_d_c6fa970093aa36c3"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c6fa970093aa36c3)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c6fa970093aa36c3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c6fa970093aa36c3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c6fa970093aa36c3)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c6fa970093aa36c3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c6fa970093aa36c3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c6fa970093aa36c3)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c6fa970093aa36c3)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c6fa970093aa36c3)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c6fa970093aa36c3)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c6fa970093aa36c3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c6fa970093aa36c3)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c6fa970093aa36c3)]
    fn rust_c6fa970093aa36c3(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c6fa970093aa36c3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c6fa970093aa36c3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C6FA970093AA36C3,
        GROUP_NAME,
        "count_rust_d_d_d_d_c6fa970093aa36c3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c6fa970093aa36c3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c6fa970093aa36c3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c6fa970093aa36c3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c6fa970093aa36c3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c6fa970093aa36c3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c6fa970093aa36c3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c6fa970093aa36c3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c6fa970093aa36c3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c6fa970093aa36c3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c6fa970093aa36c3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c6fa970093aa36c3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c6fa970093aa36c3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c6fa970093aa36c3)]
    fn reference_c6fa970093aa36c3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c6fa970093aa36c3"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e53a6bb2806b1acb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E53A6BB2806B1ACB,
        GROUP_NAME,
        "count_rust_d_d_d_d_e53a6bb2806b1acb"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e53a6bb2806b1acb)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e53a6bb2806b1acb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e53a6bb2806b1acb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e53a6bb2806b1acb)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e53a6bb2806b1acb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e53a6bb2806b1acb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e53a6bb2806b1acb)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e53a6bb2806b1acb)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e53a6bb2806b1acb)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e53a6bb2806b1acb)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e53a6bb2806b1acb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e53a6bb2806b1acb)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e53a6bb2806b1acb)]
    fn rust_e53a6bb2806b1acb(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e53a6bb2806b1acb"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e53a6bb2806b1acb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E53A6BB2806B1ACB,
        GROUP_NAME,
        "count_rust_d_d_d_d_e53a6bb2806b1acb"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e53a6bb2806b1acb)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e53a6bb2806b1acb)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e53a6bb2806b1acb)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e53a6bb2806b1acb)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e53a6bb2806b1acb)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e53a6bb2806b1acb)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e53a6bb2806b1acb)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e53a6bb2806b1acb)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e53a6bb2806b1acb)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e53a6bb2806b1acb)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e53a6bb2806b1acb)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e53a6bb2806b1acb)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e53a6bb2806b1acb)]
    fn reference_e53a6bb2806b1acb(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e53a6bb2806b1acb"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6514530cf5a0cb69(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6514530CF5A0CB69,
        GROUP_NAME,
        "count_rust_warning_d_d_d_6514530cf5a0cb69"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6514530cf5a0cb69)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6514530cf5a0cb69)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6514530cf5a0cb69)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6514530cf5a0cb69)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6514530cf5a0cb69)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6514530cf5a0cb69)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6514530cf5a0cb69)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6514530cf5a0cb69)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6514530cf5a0cb69)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6514530cf5a0cb69)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6514530cf5a0cb69)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6514530cf5a0cb69)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6514530cf5a0cb69)]
    fn rust_6514530cf5a0cb69(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6514530cf5a0cb69"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6514530cf5a0cb69(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6514530CF5A0CB69,
        GROUP_NAME,
        "count_rust_warning_d_d_d_6514530cf5a0cb69"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6514530cf5a0cb69)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6514530cf5a0cb69)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6514530cf5a0cb69)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6514530cf5a0cb69)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6514530cf5a0cb69)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6514530cf5a0cb69)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6514530cf5a0cb69)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6514530cf5a0cb69)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6514530cf5a0cb69)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6514530cf5a0cb69)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6514530cf5a0cb69)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6514530cf5a0cb69)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6514530cf5a0cb69)]
    fn reference_6514530cf5a0cb69(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6514530cf5a0cb69"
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
                criterion::BenchmarkId::new(RUST_9D6B8331F70FDC00.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9d6b8331f70fdc00(regime);
                    bencher.iter(|| rust_9d6b8331f70fdc00(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9D6B8331F70FDC00.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9d6b8331f70fdc00(regime);
                    bencher.iter(|| reference_9d6b8331f70fdc00(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9F17310A53DFF129.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9f17310a53dff129(regime);
                    bencher.iter(|| rust_9f17310a53dff129(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9F17310A53DFF129.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9f17310a53dff129(regime);
                    bencher.iter(|| reference_9f17310a53dff129(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_AC053E6C0CC85433.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ac053e6c0cc85433(regime);
                    bencher.iter(|| rust_ac053e6c0cc85433(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_AC053E6C0CC85433.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ac053e6c0cc85433(regime);
                    bencher.iter(|| reference_ac053e6c0cc85433(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C4DB0A07C2A0B4DC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c4db0a07c2a0b4dc(regime);
                    bencher.iter(|| rust_c4db0a07c2a0b4dc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C4DB0A07C2A0B4DC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c4db0a07c2a0b4dc(regime);
                    bencher.iter(|| reference_c4db0a07c2a0b4dc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C74EE4F2A6B76F00.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c74ee4f2a6b76f00(regime);
                    bencher.iter(|| rust_c74ee4f2a6b76f00(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C74EE4F2A6B76F00.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c74ee4f2a6b76f00(regime);
                    bencher.iter(|| reference_c74ee4f2a6b76f00(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C74EE8F2A6B775CC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c74ee8f2a6b775cc(regime);
                    bencher.iter(|| rust_c74ee8f2a6b775cc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C74EE8F2A6B775CC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c74ee8f2a6b775cc(regime);
                    bencher.iter(|| reference_c74ee8f2a6b775cc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C76A34F2A6CEBEA8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c76a34f2a6cebea8(regime);
                    bencher.iter(|| rust_c76a34f2a6cebea8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C76A34F2A6CEBEA8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c76a34f2a6cebea8(regime);
                    bencher.iter(|| reference_c76a34f2a6cebea8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C76A38F2A6CEC574.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c76a38f2a6cec574(regime);
                    bencher.iter(|| rust_c76a38f2a6cec574(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C76A38F2A6CEC574.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c76a38f2a6cec574(regime);
                    bencher.iter(|| reference_c76a38f2a6cec574(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CFE9A362375EBE04.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_cfe9a362375ebe04(regime);
                    bencher.iter(|| rust_cfe9a362375ebe04(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CFE9A362375EBE04.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_cfe9a362375ebe04(regime);
                    bencher.iter(|| reference_cfe9a362375ebe04(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D5F9DA12DEA0277F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d5f9da12dea0277f(regime);
                    bencher.iter(|| rust_d5f9da12dea0277f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D5F9DA12DEA0277F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d5f9da12dea0277f(regime);
                    bencher.iter(|| reference_d5f9da12dea0277f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E2CBEA616C1AB31E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e2cbea616c1ab31e(regime);
                    bencher.iter(|| rust_e2cbea616c1ab31e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E2CBEA616C1AB31E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e2cbea616c1ab31e(regime);
                    bencher.iter(|| reference_e2cbea616c1ab31e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E9294790A7D805BF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e9294790a7d805bf(regime);
                    bencher.iter(|| rust_e9294790a7d805bf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E9294790A7D805BF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e9294790a7d805bf(regime);
                    bencher.iter(|| reference_e9294790a7d805bf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F7755A1DFA03F59C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f7755a1dfa03f59c(regime);
                    bencher.iter(|| rust_f7755a1dfa03f59c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F7755A1DFA03F59C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f7755a1dfa03f59c(regime);
                    bencher.iter(|| reference_f7755a1dfa03f59c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_85E92003DE4336B1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_85e92003de4336b1(regime);
                    bencher.iter(|| rust_85e92003de4336b1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_85E92003DE4336B1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_85e92003de4336b1(regime);
                    bencher.iter(|| reference_85e92003de4336b1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_90F1CB197D8EF116.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_90f1cb197d8ef116(regime);
                    bencher.iter(|| native_90f1cb197d8ef116(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_90F1CB197D8EF116.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_90f1cb197d8ef116(regime);
                    bencher.iter(|| rust_90f1cb197d8ef116(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_90F1CB197D8EF116.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_90f1cb197d8ef116(regime);
                    bencher.iter(|| reference_90f1cb197d8ef116(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_DD636946B2DCA82F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_dd636946b2dca82f(regime);
                    bencher.iter(|| native_dd636946b2dca82f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DD636946B2DCA82F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_dd636946b2dca82f(regime);
                    bencher.iter(|| rust_dd636946b2dca82f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DD636946B2DCA82F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_dd636946b2dca82f(regime);
                    bencher.iter(|| reference_dd636946b2dca82f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B2E5BA9408C36B9A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b2e5ba9408c36b9a(regime);
                    bencher.iter(|| native_b2e5ba9408c36b9a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B2E5BA9408C36B9A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b2e5ba9408c36b9a(regime);
                    bencher.iter(|| rust_b2e5ba9408c36b9a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B2E5BA9408C36B9A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b2e5ba9408c36b9a(regime);
                    bencher.iter(|| reference_b2e5ba9408c36b9a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1FA2D63BEB9E103F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1fa2d63beb9e103f(regime);
                    bencher.iter(|| rust_1fa2d63beb9e103f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1FA2D63BEB9E103F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1fa2d63beb9e103f(regime);
                    bencher.iter(|| reference_1fa2d63beb9e103f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F671E3504FFB7388.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f671e3504ffb7388(regime);
                    bencher.iter(|| rust_f671e3504ffb7388(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F671E3504FFB7388.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f671e3504ffb7388(regime);
                    bencher.iter(|| reference_f671e3504ffb7388(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A2250668564D7763.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a2250668564d7763(regime);
                    bencher.iter(|| rust_a2250668564d7763(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A2250668564D7763.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a2250668564d7763(regime);
                    bencher.iter(|| reference_a2250668564d7763(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C1257A7AAB30F9C2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c1257a7aab30f9c2(regime);
                    bencher.iter(|| rust_c1257a7aab30f9c2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C1257A7AAB30F9C2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c1257a7aab30f9c2(regime);
                    bencher.iter(|| reference_c1257a7aab30f9c2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_905B571356EBFB27.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_905b571356ebfb27(regime);
                    bencher.iter(|| rust_905b571356ebfb27(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_905B571356EBFB27.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_905b571356ebfb27(regime);
                    bencher.iter(|| reference_905b571356ebfb27(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2CB46B070C5FA946.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2cb46b070c5fa946(regime);
                    bencher.iter(|| rust_2cb46b070c5fa946(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2CB46B070C5FA946.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2cb46b070c5fa946(regime);
                    bencher.iter(|| reference_2cb46b070c5fa946(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_56E502619F902453.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_56e502619f902453(regime);
                    bencher.iter(|| native_56e502619f902453(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_56E502619F902453.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_56e502619f902453(regime);
                    bencher.iter(|| rust_56e502619f902453(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_56E502619F902453.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_56e502619f902453(regime);
                    bencher.iter(|| reference_56e502619f902453(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_0BB3D44788CC1DEB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_0bb3d44788cc1deb(regime);
                    bencher.iter(|| native_0bb3d44788cc1deb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0BB3D44788CC1DEB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0bb3d44788cc1deb(regime);
                    bencher.iter(|| rust_0bb3d44788cc1deb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0BB3D44788CC1DEB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0bb3d44788cc1deb(regime);
                    bencher.iter(|| reference_0bb3d44788cc1deb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_2D4891186D30F026.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_2d4891186d30f026(regime);
                    bencher.iter(|| native_2d4891186d30f026(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2D4891186D30F026.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2d4891186d30f026(regime);
                    bencher.iter(|| rust_2d4891186d30f026(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2D4891186D30F026.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2d4891186d30f026(regime);
                    bencher.iter(|| reference_2d4891186d30f026(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F01155408606B467.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f01155408606b467(regime);
                    bencher.iter(|| rust_f01155408606b467(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F01155408606B467.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f01155408606b467(regime);
                    bencher.iter(|| reference_f01155408606b467(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F89F80408AD7636A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f89f80408ad7636a(regime);
                    bencher.iter(|| rust_f89f80408ad7636a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F89F80408AD7636A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f89f80408ad7636a(regime);
                    bencher.iter(|| reference_f89f80408ad7636a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_98A8EA996B835C0F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_98a8ea996b835c0f(regime);
                    bencher.iter(|| rust_98a8ea996b835c0f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_98A8EA996B835C0F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_98a8ea996b835c0f(regime);
                    bencher.iter(|| reference_98a8ea996b835c0f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C6FA970093AA36C3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c6fa970093aa36c3(regime);
                    bencher.iter(|| rust_c6fa970093aa36c3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C6FA970093AA36C3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c6fa970093aa36c3(regime);
                    bencher.iter(|| reference_c6fa970093aa36c3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E53A6BB2806B1ACB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e53a6bb2806b1acb(regime);
                    bencher.iter(|| rust_e53a6bb2806b1acb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E53A6BB2806B1ACB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e53a6bb2806b1acb(regime);
                    bencher.iter(|| reference_e53a6bb2806b1acb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6514530CF5A0CB69.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6514530cf5a0cb69(regime);
                    bencher.iter(|| rust_6514530cf5a0cb69(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6514530CF5A0CB69.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6514530cf5a0cb69(regime);
                    bencher.iter(|| reference_6514530cf5a0cb69(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [RUST_9D6B8331F70FDC00 , REFERENCE_9D6B8331F70FDC00 , RUST_9F17310A53DFF129 , REFERENCE_9F17310A53DFF129 , RUST_AC053E6C0CC85433 , REFERENCE_AC053E6C0CC85433 , RUST_C4DB0A07C2A0B4DC , REFERENCE_C4DB0A07C2A0B4DC , RUST_C74EE4F2A6B76F00 , REFERENCE_C74EE4F2A6B76F00 , RUST_C74EE8F2A6B775CC , REFERENCE_C74EE8F2A6B775CC , RUST_C76A34F2A6CEBEA8 , REFERENCE_C76A34F2A6CEBEA8 , RUST_C76A38F2A6CEC574 , REFERENCE_C76A38F2A6CEC574 , RUST_CFE9A362375EBE04 , REFERENCE_CFE9A362375EBE04 , RUST_D5F9DA12DEA0277F , REFERENCE_D5F9DA12DEA0277F , RUST_E2CBEA616C1AB31E , REFERENCE_E2CBEA616C1AB31E , RUST_E9294790A7D805BF , REFERENCE_E9294790A7D805BF , RUST_F7755A1DFA03F59C , REFERENCE_F7755A1DFA03F59C , RUST_85E92003DE4336B1 , REFERENCE_85E92003DE4336B1 , NATIVE_90F1CB197D8EF116 , RUST_90F1CB197D8EF116 , REFERENCE_90F1CB197D8EF116 , NATIVE_DD636946B2DCA82F , RUST_DD636946B2DCA82F , REFERENCE_DD636946B2DCA82F , NATIVE_B2E5BA9408C36B9A , RUST_B2E5BA9408C36B9A , REFERENCE_B2E5BA9408C36B9A , RUST_1FA2D63BEB9E103F , REFERENCE_1FA2D63BEB9E103F , RUST_F671E3504FFB7388 , REFERENCE_F671E3504FFB7388 , RUST_A2250668564D7763 , REFERENCE_A2250668564D7763 , RUST_C1257A7AAB30F9C2 , REFERENCE_C1257A7AAB30F9C2 , RUST_905B571356EBFB27 , REFERENCE_905B571356EBFB27 , RUST_2CB46B070C5FA946 , REFERENCE_2CB46B070C5FA946 , NATIVE_56E502619F902453 , RUST_56E502619F902453 , REFERENCE_56E502619F902453 , NATIVE_0BB3D44788CC1DEB , RUST_0BB3D44788CC1DEB , REFERENCE_0BB3D44788CC1DEB , NATIVE_2D4891186D30F026 , RUST_2D4891186D30F026 , REFERENCE_2D4891186D30F026 , RUST_F01155408606B467 , REFERENCE_F01155408606B467 , RUST_F89F80408AD7636A , REFERENCE_F89F80408AD7636A , RUST_98A8EA996B835C0F , REFERENCE_98A8EA996B835C0F , RUST_C6FA970093AA36C3 , REFERENCE_C6FA970093AA36C3 , RUST_E53A6BB2806B1ACB , REFERENCE_E53A6BB2806B1ACB , RUST_6514530CF5A0CB69 , REFERENCE_6514530CF5A0CB69] , } , } ,);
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
