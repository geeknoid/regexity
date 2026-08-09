//! Count workloads for related pcre expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_pcre_repeat_unicode_037";
regexity::regex!(Native0, "github.com/([^/]+)/([^/]+)/wiki", dialect = Pcre);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "github.com/([^/]+)/([^/]+)/wiki", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(
    Native1,
    "\\/\\w#[a-zA-Z0-9]{2}#[a-zA-Z0-9]{2}",
    dialect = Pcre
);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(
    Rust1,
    "\\/\\w#[a-zA-Z0-9]{2}#[a-zA-Z0-9]{2}",
    dialect = Rust
);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(
    Native2,
    "logoimagehandler.ashx[^\\n\\s]{1,400}clazz=",
    dialect = Pcre
);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(
    Rust2,
    "logoimagehandler.ashx[^\\n\\s]{1,400}clazz=",
    dialect = Rust
);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(
    Native3,
    "\\(Class<\\?>\\)\\smethod\\.invoke\\(\\w{1,20},\\s\\w{1,20},\\s0,\\s\\w{1,20}\\.length\\);",
    dialect = Pcre
);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(
    Rust3,
    "\\(Class<\\?>\\)\\smethod\\.invoke\\(\\w{1,20},\\s\\w{1,20},\\s0,\\s\\w{1,20}\\.length\\);",
    dialect = Rust
);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(Native4, "isc.org/isc/bind\\d*/", dialect = Pcre);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Rust4, "isc.org/isc/bind\\d*/", dialect = Rust);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(
    Native5,
    "https://github.com/[^/]*/[^/]*/pull",
    dialect = Pcre
);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Rust5, "https://github.com/[^/]*/[^/]*/pull", dialect = Rust);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(
    Native6,
    "https://github.com/[^/]*/[^/]*/commit/[a-fA-F0-9]*\\.diff",
    dialect = Pcre
);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(
    Rust6,
    "https://github.com/[^/]*/[^/]*/commit/[a-fA-F0-9]*\\.diff",
    dialect = Rust
);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(Native7, "\\/\\*\\s\\[User\\:\\s([0-9]+)\\]", dialect = Pcre);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Rust7, "\\/\\*\\s\\[User\\:\\s([0-9]+)\\]", dialect = Rust);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(Native8, "dl.devmate.com/(\\S+)", dialect = Pcre);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Rust8, "dl.devmate.com/(\\S+)", dialect = Rust);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(Native9, "rink.hockeyapp.net/(\\S+)", dialect = Pcre);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Rust9, "rink.hockeyapp.net/(\\S+)", dialect = Rust);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(Native10, "plus.google.com/(\\d+)", dialect = Pcre);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Rust10, "plus.google.com/(\\d+)", dialect = Rust);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(
    Native11,
    "Series60/\\d\\.\\d (LG)[\\-]?([A-Za-z0-9 \\-]+)",
    dialect = Pcre
);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(
    Rust11,
    "Series60/\\d\\.\\d (LG)[\\-]?([A-Za-z0-9 \\-]+)",
    dialect = Rust
);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(Native12, ">\\sDBG-X:\\sReturning\\s+(\\d+)", dialect = Pcre);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Rust12, ">\\sDBG-X:\\sReturning\\s+(\\d+)", dialect = Rust);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(
    Native13,
    "define\\(.RCMAIL_VERSION.,\\s*.([0-9.]+[a-z0-9-]*)",
    dialect = Pcre
);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(
    Rust13,
    "define\\(.RCMAIL_VERSION.,\\s*.([0-9.]+[a-z0-9-]*)",
    dialect = Rust
);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(
    Native14,
    "www.facebook.com/profile.php\\?id=(\\d+)",
    dialect = Pcre
);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(
    Rust14,
    "www.facebook.com/profile.php\\?id=(\\d+)",
    dialect = Rust
);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(
    Native15,
    "\\xFFSMB2\\x00\\x00\\x00\\x00.{52}(?:\\x04|\\x09|\\x0A|\\x0B|\\x0C|\\x0E|\\x11)\\x00",
    dialect = Pcre
);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(
    Rust15,
    "\\xFFSMB2\\x00\\x00\\x00\\x00.{52}(?:\\x04|\\x09|\\x0A|\\x0B|\\x0C|\\x0E|\\x11)\\x00",
    dialect = Rust
);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(
    Native16,
    "\\x00\\x21\\xF9\\x04.{4}\\x00(\\x2C|\\x21)",
    dialect = Pcre
);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(
    Rust16,
    "\\x00\\x21\\xF9\\x04.{4}\\x00(\\x2C|\\x21)",
    dialect = Rust
);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(
    Native17,
    "\\xB9.{3}\\x00\\x81\\xE9?.{3}\\x00",
    dialect = Pcre
);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(Rust17, "\\xB9.{3}\\x00\\x81\\xE9?.{3}\\x00", dialect = Rust);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(Native18, "[^a-zA-Z0-9=\\s—–-]+", dialect = Pcre);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(Rust18, "[^a-zA-Z0-9=\\s—–-]+", dialect = Rust);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(Native19, "[\\x80-\\xFF]+", dialect = Pcre);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(Rust19, "[\\x80-\\xFF]+", dialect = Rust);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(Native20, "[^a-z0-9_-]+", dialect = Pcre);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(Rust20, "[^a-z0-9_-]+", dialect = Rust);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(Native21, "[^A-Za-z0-9_.]+", dialect = Pcre);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(Rust21, "[^A-Za-z0-9_.]+", dialect = Rust);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(Native22, "[^A-Za-z0-9_-]+", dialect = Pcre);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(Rust22, "[^A-Za-z0-9_-]+", dialect = Rust);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(Native23, "[^-:_A-Za-z0-9]+", dialect = Pcre);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(Rust23, "[^-:_A-Za-z0-9]+", dialect = Rust);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(Native24, "[^[A-Za-z0-9]]+", dialect = Pcre);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(Rust24, "[^[A-Za-z0-9]]+", dialect = Rust);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(Native25, "[^A-Za-z0-9_]+", dialect = Pcre);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(Rust25, "[^A-Za-z0-9_]+", dialect = Rust);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(
    Native26,
    "[:\\/\\?#\\[\\]@!\\$&'\\(\\)\\*\\+,;=_\\.~%\\\\`^\\s|\\{\\}\"<>]+",
    dialect = Pcre
);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(
    Rust26,
    "[:\\/\\?#\\[\\]@!\\$&'\\(\\)\\*\\+,;=_\\.~%\\\\`^\\s|\\{\\}\"<>]+",
    dialect = Rust
);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(Native27, "[^\\p{L}^0-9]+", dialect = Pcre);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(Rust27, "[^\\p{L}^0-9]+", dialect = Rust);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(Native28, "[^A-Za-z0-9._-]+", dialect = Pcre);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(Rust28, "[^A-Za-z0-9._-]+", dialect = Rust);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(Native29, "[^\\p{M}\\p{L}\\p{Nd}]+", dialect = Pcre);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(Rust29, "[^\\p{M}\\p{L}\\p{Nd}]+", dialect = Rust);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(Native30, "[^\\p{ASCII}]+", dialect = Pcre);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(Rust30, "[^\\p{ASCII}]+", dialect = Rust);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(
    Native31,
    "[^\\p{M}\\p{L}\\p{Nd}._~!$&'()+,;=@]+",
    dialect = Pcre
);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(
    Rust31,
    "[^\\p{M}\\p{L}\\p{Nd}._~!$&'()+,;=@]+",
    dialect = Rust
);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 13331usize,
        id: "b5dc3f1efd024356",
        pattern: "github.com/([^/]+)/([^/]+)/wiki",
        engine: "Rust fancy-regex",
        url: "https://github.com/sigoden/aichat/blob/82976d349ad97ac9aae0655ad631dace5e2a6385/src/utils/request.rs#L46",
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
        index: 6878usize,
        id: "3f4d51ce649303d7",
        pattern: "\\/\\w#[a-zA-Z0-9]{2}#[a-zA-Z0-9]{2}",
        engine: "YARA regex",
        url: "https://github.com/Yara-Rules/rules/blob/0f93570194a80d2f2032869055808b0ddcdfb360/maldocs/Maldoc_PDF.yar",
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
        index: 13531usize,
        id: "19f7f3d988bf4dd8",
        pattern: "logoimagehandler.ashx[^\\n\\s]{1,400}clazz=",
        engine: "YARA regex",
        url: "https://github.com/Neo23x0/signature-base/blob/e737ebd96c27a52ee99485d4d3e02e9c256d1d3a/yara/apt_solarwinds_susp_sunburst.yar",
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
        index: 6506usize,
        id: "5b6d1957e13366b6",
        pattern: "\\(Class<\\?>\\)\\smethod\\.invoke\\(\\w{1,20},\\s\\w{1,20},\\s0,\\s\\w{1,20}\\.length\\);",
        engine: "YARA regex",
        url: "https://github.com/Neo23x0/signature-base/blob/e737ebd96c27a52ee99485d4d3e02e9c256d1d3a/yara/apt_cn_brickstorm_sep25.yar",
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
        index: 13489usize,
        id: "bc27764b99647999",
        pattern: "isc.org/isc/bind\\d*/",
        engine: "Ruby Onigmo",
        url: "https://github.com/Homebrew/brew/blob/129222b69eba9db6099742c4d1fd3ff49866b452/Library/Homebrew/formula_auditor.rb",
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
        index: 13392usize,
        id: "147de2d4f90e78b8",
        pattern: "https://github.com/[^/]*/[^/]*/pull",
        engine: "Ruby Onigmo",
        url: "https://github.com/Homebrew/brew/blob/129222b69eba9db6099742c4d1fd3ff49866b452/Library/Homebrew/rubocops/patches.rb",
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
        index: 13391usize,
        id: "75106c51daa28b14",
        pattern: "https://github.com/[^/]*/[^/]*/commit/[a-fA-F0-9]*\\.diff",
        engine: "Ruby Onigmo",
        url: "https://github.com/Homebrew/brew/blob/129222b69eba9db6099742c4d1fd3ff49866b452/Library/Homebrew/rubocops/patches.rb",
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
        index: 6862usize,
        id: "81a238e3607f3665",
        pattern: "\\/\\*\\s\\[User\\:\\s([0-9]+)\\]",
        engine: "PHP PCRE2",
        url: "https://github.com/MISP/MISP/blob/843b67445060e4da71ebf75cc4a9646c301f749d/app/Console/Command/StatisticsShell.php",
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
        index: 13215usize,
        id: "4c0f5882e116b468",
        pattern: "dl.devmate.com/(\\S+)",
        engine: "Ruby Onigmo",
        url: "https://github.com/Homebrew/brew/blob/129222b69eba9db6099742c4d1fd3ff49866b452/Library/Homebrew/cask/audit.rb",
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
        index: 13707usize,
        id: "567625e920eaceb2",
        pattern: "rink.hockeyapp.net/(\\S+)",
        engine: "Ruby Onigmo",
        url: "https://github.com/Homebrew/brew/blob/129222b69eba9db6099742c4d1fd3ff49866b452/Library/Homebrew/cask/audit.rb",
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
        index: 13651usize,
        id: "6ae698d5e65465ea",
        pattern: "plus.google.com/(\\d+)",
        engine: "Ruby Onigmo",
        url: "https://github.com/discourse/discourse/blob/ed9f07d9f5cebcd9160c149cd179de98256e5dea/lib/tasks/typepad.thor",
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
        index: 5158usize,
        id: "714f6ee54c9a890e",
        pattern: "Series60/\\d\\.\\d (LG)[\\-]?([A-Za-z0-9 \\-]+)",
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
        index: 4514usize,
        id: "525747baa0bef61b",
        pattern: ">\\sDBG-X:\\sReturning\\s+(\\d+)",
        engine: "Ruby Onigmo",
        url: "https://github.com/fastlane/fastlane/blob/75b41e14dca1064b9dd1f626f6ab99f1dfa918a7/fastlane_core/lib/fastlane_core/itunes_transporter.rb",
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
        index: 13204usize,
        id: "de328e5b097dd143",
        pattern: "define\\(.RCMAIL_VERSION.,\\s*.([0-9.]+[a-z0-9-]*)",
        engine: "PHP PCRE2",
        url: "https://github.com/roundcube/roundcubemail/blob/3283b0e9e86f38e73d8f3736857d48ab9c175867/bin/installto.sh",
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
        index: 13920usize,
        id: "016597626fb7f528",
        pattern: "www.facebook.com/profile.php\\?id=(\\d+)",
        engine: "Ruby Onigmo",
        url: "https://github.com/discourse/discourse/blob/ed9f07d9f5cebcd9160c149cd179de98256e5dea/lib/tasks/typepad.thor",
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
        index: 8423usize,
        id: "6bcc8cff737166fa",
        pattern: "\\xFFSMB2\\x00\\x00\\x00\\x00.{52}(?:\\x04|\\x09|\\x0A|\\x0B|\\x0C|\\x0E|\\x11)\\x00",
        engine: "Suricata PCRE",
        url: "https://github.com/ptresearch/AttackDetection/blob/c97fab325bba4baaf7a80d1c2e398ffe7161a163/eternalblue(WannaCry,Petya)/eternalblue(WannaCry,Petya).rules",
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
        index: 8402usize,
        id: "9daaf3588250c838",
        pattern: "\\x00\\x21\\xF9\\x04.{4}\\x00(\\x2C|\\x21)",
        engine: "PHP PCRE2",
        url: "https://github.com/shopware/shopware/blob/2b5e54f0824ca8225a609e68529712bdcbb696e5/src/Core/Content/Media/TypeDetector/ImageTypeDetector.php",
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
        index: 8421usize,
        id: "298d914fa54a58e8",
        pattern: "\\xB9.{3}\\x00\\x81\\xE9?.{3}\\x00",
        engine: "YARA regex",
        url: "https://github.com/Yara-Rules/rules/blob/0f93570194a80d2f2032869055808b0ddcdfb360/malware/APT_DPRK_ROKRAT.yar",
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
        index: 6091usize,
        id: "0538ce9e4b8f8984",
        pattern: "[^a-zA-Z0-9=\\s—–-]+",
        engine: "PHP PCRE2",
        url: "https://github.com/yiisoft/yii2/blob/66f00d18a29b520f85e8e8f1e32d1e7e7b556cac/framework/helpers/BaseInflector.php",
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
        index: 5840usize,
        id: "1978dc0296dbb2d9",
        pattern: "[\\x80-\\xFF]+",
        engine: "PHP PCRE2",
        url: "https://github.com/Seldaek/monolog/blob/2a50ae6f387a6da963bf2e2662803a01517a58ca/src/Monolog/Utils.php",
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
        index: 6071usize,
        id: "2145aa09aee59742",
        pattern: "[^a-z0-9_-]+",
        engine: "PHP PCRE2",
        url: "https://github.com/WordPress/wordpress-develop/blob/3f5fdc537810c3b11f8084f3d35398edad5f8f35/src/wp-admin/includes/image-edit.php",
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
        index: 5948usize,
        id: "35ada8d599fe0d87",
        pattern: "[^A-Za-z0-9_.]+",
        engine: "PHP PCRE2",
        url: "https://github.com/drupal/drupal/blob/02579164af871a3c0bd72addf198c7adc303b76b/core/lib/Drupal/Core/Database/Connection.php",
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
        index: 5944usize,
        id: "4062b1d5a0a307d2",
        pattern: "[^A-Za-z0-9_-]+",
        engine: "PHP PCRE2",
        url: "https://github.com/drupal/drupal/blob/02579164af871a3c0bd72addf198c7adc303b76b/core/modules/rest/src/Plugin/views/row/DataFieldRow.php",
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
        index: 5873usize,
        id: "5058730d1f1beace",
        pattern: "[^-:_A-Za-z0-9]+",
        engine: "Perl Regexp",
        url: "https://github.com/apache/spamassassin/blob/1b0e6cbed712745b9f564d71e0a2771e2d988a3b/build/jenkins/tap-to-junit-xml",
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
        index: 5964usize,
        id: "64d74af551a41df0",
        pattern: "[^[A-Za-z0-9]]+",
        engine: "Ruby Onigmo",
        url: "https://github.com/jekyll/jekyll/blob/74d751339d3e534aa51d5d7b0640e9bd743509e4/lib/jekyll/utils.rb",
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
        index: 5951usize,
        id: "674689832323085b",
        pattern: "[^A-Za-z0-9_]+",
        engine: "PHP PCRE2",
        url: "https://github.com/drupal/drupal/blob/02579164af871a3c0bd72addf198c7adc303b76b/core/lib/Drupal/Core/Database/Connection.php",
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
        index: 5533usize,
        id: "71520a0801a9a454",
        pattern: "[:\\/\\?#\\[\\]@!\\$&'\\(\\)\\*\\+,;=_\\.~%\\\\`^\\s|\\{\\}\"<>]+",
        engine: "Ruby Onigmo",
        url: "https://github.com/discourse/discourse/blob/ed9f07d9f5cebcd9160c149cd179de98256e5dea/lib/slug.rb",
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
        index: 5994usize,
        id: "762eeae2938c5fea",
        pattern: "[^\\p{L}^0-9]+",
        engine: "PHP PCRE2",
        url: "https://github.com/getgrav/grav/blob/893845561609a74f92cc08a2dd6ed458bcf3734c/system/src/Grav/Common/Inflector.php",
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
        index: 5937usize,
        id: "7b1fbbd7cc62999c",
        pattern: "[^A-Za-z0-9._-]+",
        engine: "Ruby Onigmo",
        url: "https://github.com/rails/rails/blob/e1f496d774049d0125b6128525d1bd3bff10e8f8/activerecord/lib/active_record/connection_adapters/postgresql/oid/well_known_generator.rb",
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
        index: 5997usize,
        id: "832c425fad32e3f1",
        pattern: "[^\\p{M}\\p{L}\\p{Nd}]+",
        engine: "Ruby Onigmo",
        url: "https://github.com/jekyll/jekyll/blob/74d751339d3e534aa51d5d7b0640e9bd743509e4/lib/jekyll/utils.rb",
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
        index: 5990usize,
        id: "a60169835bdfb88b",
        pattern: "[^\\p{ASCII}]+",
        engine: "Ruby Onigmo",
        url: "https://github.com/Homebrew/brew/blob/129222b69eba9db6099742c4d1fd3ff49866b452/Library/Homebrew/rubocops/shared/url_helper.rb",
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
        index: 5996usize,
        id: "c03fdf18eadd9962",
        pattern: "[^\\p{M}\\p{L}\\p{Nd}._~!$&'()+,;=@]+",
        engine: "Ruby Onigmo",
        url: "https://github.com/jekyll/jekyll/blob/74d751339d3e534aa51d5d7b0640e9bd743509e4/lib/jekyll/utils.rb",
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
    fn setup_rust_b5dc3f1efd024356(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B5DC3F1EFD024356,
        GROUP_NAME,
        "count_rust_github_com_wiki_b5dc3f1efd024356"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b5dc3f1efd024356)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b5dc3f1efd024356)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b5dc3f1efd024356)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b5dc3f1efd024356)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b5dc3f1efd024356)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b5dc3f1efd024356)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b5dc3f1efd024356)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b5dc3f1efd024356)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b5dc3f1efd024356)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b5dc3f1efd024356)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b5dc3f1efd024356)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b5dc3f1efd024356)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b5dc3f1efd024356)]
    fn rust_b5dc3f1efd024356(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b5dc3f1efd024356"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b5dc3f1efd024356(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B5DC3F1EFD024356,
        GROUP_NAME,
        "count_rust_github_com_wiki_b5dc3f1efd024356"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b5dc3f1efd024356)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b5dc3f1efd024356)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b5dc3f1efd024356)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b5dc3f1efd024356)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b5dc3f1efd024356)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b5dc3f1efd024356)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b5dc3f1efd024356)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b5dc3f1efd024356)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b5dc3f1efd024356)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b5dc3f1efd024356)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b5dc3f1efd024356)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b5dc3f1efd024356)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b5dc3f1efd024356)]
    fn reference_b5dc3f1efd024356(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b5dc3f1efd024356"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3f4d51ce649303d7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3F4D51CE649303D7,
        GROUP_NAME,
        "count_rust_w_a_za_z0_3f4d51ce649303d7"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3f4d51ce649303d7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3f4d51ce649303d7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3f4d51ce649303d7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3f4d51ce649303d7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3f4d51ce649303d7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3f4d51ce649303d7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3f4d51ce649303d7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3f4d51ce649303d7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3f4d51ce649303d7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3f4d51ce649303d7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3f4d51ce649303d7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3f4d51ce649303d7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3f4d51ce649303d7)]
    fn rust_3f4d51ce649303d7(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3f4d51ce649303d7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3f4d51ce649303d7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3F4D51CE649303D7,
        GROUP_NAME,
        "count_rust_w_a_za_z0_3f4d51ce649303d7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3f4d51ce649303d7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3f4d51ce649303d7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3f4d51ce649303d7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3f4d51ce649303d7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3f4d51ce649303d7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3f4d51ce649303d7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3f4d51ce649303d7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3f4d51ce649303d7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3f4d51ce649303d7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3f4d51ce649303d7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3f4d51ce649303d7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3f4d51ce649303d7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3f4d51ce649303d7)]
    fn reference_3f4d51ce649303d7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3f4d51ce649303d7"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_19f7f3d988bf4dd8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_19F7F3D988BF4DD8,
        GROUP_NAME,
        "count_rust_logoimagehandler_ashx_n_s_19f7f3d988bf4dd8"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_19f7f3d988bf4dd8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_19f7f3d988bf4dd8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_19f7f3d988bf4dd8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_19f7f3d988bf4dd8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_19f7f3d988bf4dd8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_19f7f3d988bf4dd8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_19f7f3d988bf4dd8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_19f7f3d988bf4dd8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_19f7f3d988bf4dd8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_19f7f3d988bf4dd8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_19f7f3d988bf4dd8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_19f7f3d988bf4dd8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_19f7f3d988bf4dd8)]
    fn rust_19f7f3d988bf4dd8(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_19f7f3d988bf4dd8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_19f7f3d988bf4dd8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_19F7F3D988BF4DD8,
        GROUP_NAME,
        "count_rust_logoimagehandler_ashx_n_s_19f7f3d988bf4dd8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_19f7f3d988bf4dd8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_19f7f3d988bf4dd8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_19f7f3d988bf4dd8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_19f7f3d988bf4dd8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_19f7f3d988bf4dd8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_19f7f3d988bf4dd8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_19f7f3d988bf4dd8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_19f7f3d988bf4dd8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_19f7f3d988bf4dd8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_19f7f3d988bf4dd8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_19f7f3d988bf4dd8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_19f7f3d988bf4dd8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_19f7f3d988bf4dd8)]
    fn reference_19f7f3d988bf4dd8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_19f7f3d988bf4dd8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5b6d1957e13366b6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5B6D1957E13366B6,
        GROUP_NAME,
        "count_rust_class_smethod_invoke_w_5b6d1957e13366b6"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5b6d1957e13366b6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5b6d1957e13366b6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5b6d1957e13366b6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5b6d1957e13366b6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5b6d1957e13366b6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5b6d1957e13366b6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5b6d1957e13366b6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5b6d1957e13366b6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5b6d1957e13366b6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5b6d1957e13366b6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5b6d1957e13366b6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5b6d1957e13366b6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5b6d1957e13366b6)]
    fn rust_5b6d1957e13366b6(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5b6d1957e13366b6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5b6d1957e13366b6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5B6D1957E13366B6,
        GROUP_NAME,
        "count_rust_class_smethod_invoke_w_5b6d1957e13366b6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5b6d1957e13366b6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5b6d1957e13366b6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5b6d1957e13366b6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5b6d1957e13366b6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5b6d1957e13366b6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5b6d1957e13366b6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5b6d1957e13366b6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5b6d1957e13366b6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5b6d1957e13366b6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5b6d1957e13366b6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5b6d1957e13366b6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5b6d1957e13366b6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5b6d1957e13366b6)]
    fn reference_5b6d1957e13366b6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5b6d1957e13366b6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_bc27764b99647999(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_BC27764B99647999,
        GROUP_NAME,
        "count_rust_isc_org_isc_bind_bc27764b99647999"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_bc27764b99647999)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_bc27764b99647999)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_bc27764b99647999)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_bc27764b99647999)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_bc27764b99647999)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_bc27764b99647999)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_bc27764b99647999)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_bc27764b99647999)]
    #[bench::space_run(args = (8usize), setup = setup_rust_bc27764b99647999)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_bc27764b99647999)]
    #[bench::alternating(args = (10usize), setup = setup_rust_bc27764b99647999)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_bc27764b99647999)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_bc27764b99647999)]
    fn rust_bc27764b99647999(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_bc27764b99647999"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_bc27764b99647999(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BC27764B99647999,
        GROUP_NAME,
        "count_rust_isc_org_isc_bind_bc27764b99647999"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_bc27764b99647999)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_bc27764b99647999)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_bc27764b99647999)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_bc27764b99647999)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_bc27764b99647999)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_bc27764b99647999)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_bc27764b99647999)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_bc27764b99647999)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_bc27764b99647999)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_bc27764b99647999)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_bc27764b99647999)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_bc27764b99647999)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_bc27764b99647999)]
    fn reference_bc27764b99647999(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_bc27764b99647999"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_147de2d4f90e78b8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_147DE2D4F90E78B8,
        GROUP_NAME,
        "count_rust_https_github_com_pull_147de2d4f90e78b8"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_147de2d4f90e78b8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_147de2d4f90e78b8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_147de2d4f90e78b8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_147de2d4f90e78b8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_147de2d4f90e78b8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_147de2d4f90e78b8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_147de2d4f90e78b8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_147de2d4f90e78b8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_147de2d4f90e78b8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_147de2d4f90e78b8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_147de2d4f90e78b8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_147de2d4f90e78b8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_147de2d4f90e78b8)]
    fn rust_147de2d4f90e78b8(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_147de2d4f90e78b8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_147de2d4f90e78b8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_147DE2D4F90E78B8,
        GROUP_NAME,
        "count_rust_https_github_com_pull_147de2d4f90e78b8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_147de2d4f90e78b8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_147de2d4f90e78b8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_147de2d4f90e78b8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_147de2d4f90e78b8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_147de2d4f90e78b8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_147de2d4f90e78b8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_147de2d4f90e78b8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_147de2d4f90e78b8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_147de2d4f90e78b8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_147de2d4f90e78b8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_147de2d4f90e78b8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_147de2d4f90e78b8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_147de2d4f90e78b8)]
    fn reference_147de2d4f90e78b8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_147de2d4f90e78b8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_75106c51daa28b14(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_75106C51DAA28B14,
        GROUP_NAME,
        "count_rust_https_github_com_commit_75106c51daa28b14"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_75106c51daa28b14)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_75106c51daa28b14)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_75106c51daa28b14)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_75106c51daa28b14)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_75106c51daa28b14)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_75106c51daa28b14)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_75106c51daa28b14)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_75106c51daa28b14)]
    #[bench::space_run(args = (8usize), setup = setup_rust_75106c51daa28b14)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_75106c51daa28b14)]
    #[bench::alternating(args = (10usize), setup = setup_rust_75106c51daa28b14)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_75106c51daa28b14)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_75106c51daa28b14)]
    fn rust_75106c51daa28b14(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_75106c51daa28b14"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_75106c51daa28b14(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_75106C51DAA28B14,
        GROUP_NAME,
        "count_rust_https_github_com_commit_75106c51daa28b14"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_75106c51daa28b14)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_75106c51daa28b14)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_75106c51daa28b14)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_75106c51daa28b14)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_75106c51daa28b14)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_75106c51daa28b14)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_75106c51daa28b14)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_75106c51daa28b14)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_75106c51daa28b14)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_75106c51daa28b14)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_75106c51daa28b14)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_75106c51daa28b14)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_75106c51daa28b14)]
    fn reference_75106c51daa28b14(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_75106c51daa28b14"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_81a238e3607f3665(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_81A238E3607F3665,
        GROUP_NAME,
        "count_rust_s_user_s_0_81a238e3607f3665"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_81a238e3607f3665)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_81a238e3607f3665)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_81a238e3607f3665)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_81a238e3607f3665)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_81a238e3607f3665)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_81a238e3607f3665)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_81a238e3607f3665)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_81a238e3607f3665)]
    #[bench::space_run(args = (8usize), setup = setup_rust_81a238e3607f3665)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_81a238e3607f3665)]
    #[bench::alternating(args = (10usize), setup = setup_rust_81a238e3607f3665)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_81a238e3607f3665)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_81a238e3607f3665)]
    fn rust_81a238e3607f3665(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_81a238e3607f3665"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_81a238e3607f3665(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_81A238E3607F3665,
        GROUP_NAME,
        "count_rust_s_user_s_0_81a238e3607f3665"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_81a238e3607f3665)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_81a238e3607f3665)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_81a238e3607f3665)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_81a238e3607f3665)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_81a238e3607f3665)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_81a238e3607f3665)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_81a238e3607f3665)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_81a238e3607f3665)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_81a238e3607f3665)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_81a238e3607f3665)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_81a238e3607f3665)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_81a238e3607f3665)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_81a238e3607f3665)]
    fn reference_81a238e3607f3665(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_81a238e3607f3665"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4c0f5882e116b468(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4C0F5882E116B468,
        GROUP_NAME,
        "count_rust_dl_devmate_com_s_4c0f5882e116b468"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4c0f5882e116b468)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4c0f5882e116b468)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4c0f5882e116b468)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4c0f5882e116b468)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4c0f5882e116b468)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4c0f5882e116b468)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4c0f5882e116b468)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4c0f5882e116b468)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4c0f5882e116b468)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4c0f5882e116b468)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4c0f5882e116b468)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4c0f5882e116b468)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4c0f5882e116b468)]
    fn rust_4c0f5882e116b468(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4c0f5882e116b468"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4c0f5882e116b468(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4C0F5882E116B468,
        GROUP_NAME,
        "count_rust_dl_devmate_com_s_4c0f5882e116b468"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4c0f5882e116b468)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4c0f5882e116b468)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4c0f5882e116b468)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4c0f5882e116b468)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4c0f5882e116b468)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4c0f5882e116b468)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4c0f5882e116b468)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4c0f5882e116b468)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4c0f5882e116b468)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4c0f5882e116b468)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4c0f5882e116b468)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4c0f5882e116b468)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4c0f5882e116b468)]
    fn reference_4c0f5882e116b468(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4c0f5882e116b468"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_567625e920eaceb2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_567625E920EACEB2,
        GROUP_NAME,
        "count_rust_rink_hockeyapp_net_s_567625e920eaceb2"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_567625e920eaceb2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_567625e920eaceb2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_567625e920eaceb2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_567625e920eaceb2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_567625e920eaceb2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_567625e920eaceb2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_567625e920eaceb2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_567625e920eaceb2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_567625e920eaceb2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_567625e920eaceb2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_567625e920eaceb2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_567625e920eaceb2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_567625e920eaceb2)]
    fn rust_567625e920eaceb2(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_567625e920eaceb2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_567625e920eaceb2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_567625E920EACEB2,
        GROUP_NAME,
        "count_rust_rink_hockeyapp_net_s_567625e920eaceb2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_567625e920eaceb2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_567625e920eaceb2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_567625e920eaceb2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_567625e920eaceb2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_567625e920eaceb2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_567625e920eaceb2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_567625e920eaceb2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_567625e920eaceb2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_567625e920eaceb2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_567625e920eaceb2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_567625e920eaceb2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_567625e920eaceb2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_567625e920eaceb2)]
    fn reference_567625e920eaceb2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_567625e920eaceb2"
        );
        std::hint::black_box(result)
    }
    fn setup_native_6ae698d5e65465ea(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_6AE698D5E65465EA,
        GROUP_NAME,
        "count_pcre_plus_google_com_d_6ae698d5e65465ea"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_6ae698d5e65465ea)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_6ae698d5e65465ea)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_6ae698d5e65465ea)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_6ae698d5e65465ea)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_6ae698d5e65465ea)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_6ae698d5e65465ea)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_6ae698d5e65465ea)]
    #[bench::zero_run(args = (7usize), setup = setup_native_6ae698d5e65465ea)]
    #[bench::space_run(args = (8usize), setup = setup_native_6ae698d5e65465ea)]
    #[bench::newline_run(args = (9usize), setup = setup_native_6ae698d5e65465ea)]
    #[bench::alternating(args = (10usize), setup = setup_native_6ae698d5e65465ea)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_6ae698d5e65465ea)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_6ae698d5e65465ea)]
    fn native_6ae698d5e65465ea(input: support::Input) -> usize {
        let result = native_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_6ae698d5e65465ea"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6ae698d5e65465ea(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6AE698D5E65465EA,
        GROUP_NAME,
        "count_rust_plus_google_com_d_6ae698d5e65465ea"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6ae698d5e65465ea)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6ae698d5e65465ea)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6ae698d5e65465ea)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6ae698d5e65465ea)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6ae698d5e65465ea)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6ae698d5e65465ea)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6ae698d5e65465ea)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6ae698d5e65465ea)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6ae698d5e65465ea)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6ae698d5e65465ea)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6ae698d5e65465ea)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6ae698d5e65465ea)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6ae698d5e65465ea)]
    fn rust_6ae698d5e65465ea(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6ae698d5e65465ea"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6ae698d5e65465ea(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6AE698D5E65465EA,
        GROUP_NAME,
        "count_rust_plus_google_com_d_6ae698d5e65465ea"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6ae698d5e65465ea)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6ae698d5e65465ea)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6ae698d5e65465ea)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6ae698d5e65465ea)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6ae698d5e65465ea)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6ae698d5e65465ea)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6ae698d5e65465ea)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6ae698d5e65465ea)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6ae698d5e65465ea)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6ae698d5e65465ea)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6ae698d5e65465ea)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6ae698d5e65465ea)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6ae698d5e65465ea)]
    fn reference_6ae698d5e65465ea(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6ae698d5e65465ea"
        );
        std::hint::black_box(result)
    }
    fn setup_native_714f6ee54c9a890e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_714F6EE54C9A890E,
        GROUP_NAME,
        "count_pcre_series60_d_d_lg_714f6ee54c9a890e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_714f6ee54c9a890e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_714f6ee54c9a890e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_714f6ee54c9a890e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_714f6ee54c9a890e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_714f6ee54c9a890e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_714f6ee54c9a890e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_714f6ee54c9a890e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_714f6ee54c9a890e)]
    #[bench::space_run(args = (8usize), setup = setup_native_714f6ee54c9a890e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_714f6ee54c9a890e)]
    #[bench::alternating(args = (10usize), setup = setup_native_714f6ee54c9a890e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_714f6ee54c9a890e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_714f6ee54c9a890e)]
    fn native_714f6ee54c9a890e(input: support::Input) -> usize {
        let result = native_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_714f6ee54c9a890e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_714f6ee54c9a890e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_714F6EE54C9A890E,
        GROUP_NAME,
        "count_rust_series60_d_d_lg_714f6ee54c9a890e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_714f6ee54c9a890e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_714f6ee54c9a890e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_714f6ee54c9a890e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_714f6ee54c9a890e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_714f6ee54c9a890e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_714f6ee54c9a890e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_714f6ee54c9a890e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_714f6ee54c9a890e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_714f6ee54c9a890e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_714f6ee54c9a890e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_714f6ee54c9a890e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_714f6ee54c9a890e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_714f6ee54c9a890e)]
    fn rust_714f6ee54c9a890e(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_714f6ee54c9a890e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_714f6ee54c9a890e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_714F6EE54C9A890E,
        GROUP_NAME,
        "count_rust_series60_d_d_lg_714f6ee54c9a890e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_714f6ee54c9a890e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_714f6ee54c9a890e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_714f6ee54c9a890e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_714f6ee54c9a890e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_714f6ee54c9a890e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_714f6ee54c9a890e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_714f6ee54c9a890e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_714f6ee54c9a890e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_714f6ee54c9a890e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_714f6ee54c9a890e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_714f6ee54c9a890e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_714f6ee54c9a890e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_714f6ee54c9a890e)]
    fn reference_714f6ee54c9a890e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_714f6ee54c9a890e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_525747baa0bef61b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_525747BAA0BEF61B,
        GROUP_NAME,
        "count_pcre_sdbg_x_sreturning_s_525747baa0bef61b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_525747baa0bef61b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_525747baa0bef61b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_525747baa0bef61b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_525747baa0bef61b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_525747baa0bef61b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_525747baa0bef61b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_525747baa0bef61b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_525747baa0bef61b)]
    #[bench::space_run(args = (8usize), setup = setup_native_525747baa0bef61b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_525747baa0bef61b)]
    #[bench::alternating(args = (10usize), setup = setup_native_525747baa0bef61b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_525747baa0bef61b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_525747baa0bef61b)]
    fn native_525747baa0bef61b(input: support::Input) -> usize {
        let result = native_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_525747baa0bef61b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_525747baa0bef61b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_525747BAA0BEF61B,
        GROUP_NAME,
        "count_rust_sdbg_x_sreturning_s_525747baa0bef61b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_525747baa0bef61b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_525747baa0bef61b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_525747baa0bef61b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_525747baa0bef61b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_525747baa0bef61b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_525747baa0bef61b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_525747baa0bef61b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_525747baa0bef61b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_525747baa0bef61b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_525747baa0bef61b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_525747baa0bef61b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_525747baa0bef61b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_525747baa0bef61b)]
    fn rust_525747baa0bef61b(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_525747baa0bef61b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_525747baa0bef61b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_525747BAA0BEF61B,
        GROUP_NAME,
        "count_rust_sdbg_x_sreturning_s_525747baa0bef61b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_525747baa0bef61b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_525747baa0bef61b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_525747baa0bef61b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_525747baa0bef61b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_525747baa0bef61b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_525747baa0bef61b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_525747baa0bef61b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_525747baa0bef61b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_525747baa0bef61b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_525747baa0bef61b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_525747baa0bef61b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_525747baa0bef61b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_525747baa0bef61b)]
    fn reference_525747baa0bef61b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_525747baa0bef61b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_de328e5b097dd143(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_DE328E5B097DD143,
        GROUP_NAME,
        "count_pcre_define_rcmail_version_s_de328e5b097dd143"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_de328e5b097dd143)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_de328e5b097dd143)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_de328e5b097dd143)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_de328e5b097dd143)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_de328e5b097dd143)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_de328e5b097dd143)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_de328e5b097dd143)]
    #[bench::zero_run(args = (7usize), setup = setup_native_de328e5b097dd143)]
    #[bench::space_run(args = (8usize), setup = setup_native_de328e5b097dd143)]
    #[bench::newline_run(args = (9usize), setup = setup_native_de328e5b097dd143)]
    #[bench::alternating(args = (10usize), setup = setup_native_de328e5b097dd143)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_de328e5b097dd143)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_de328e5b097dd143)]
    fn native_de328e5b097dd143(input: support::Input) -> usize {
        let result = native_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_de328e5b097dd143"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_de328e5b097dd143(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_DE328E5B097DD143,
        GROUP_NAME,
        "count_rust_define_rcmail_version_s_de328e5b097dd143"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_de328e5b097dd143)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_de328e5b097dd143)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_de328e5b097dd143)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_de328e5b097dd143)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_de328e5b097dd143)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_de328e5b097dd143)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_de328e5b097dd143)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_de328e5b097dd143)]
    #[bench::space_run(args = (8usize), setup = setup_rust_de328e5b097dd143)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_de328e5b097dd143)]
    #[bench::alternating(args = (10usize), setup = setup_rust_de328e5b097dd143)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_de328e5b097dd143)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_de328e5b097dd143)]
    fn rust_de328e5b097dd143(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_de328e5b097dd143"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_de328e5b097dd143(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DE328E5B097DD143,
        GROUP_NAME,
        "count_rust_define_rcmail_version_s_de328e5b097dd143"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_de328e5b097dd143)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_de328e5b097dd143)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_de328e5b097dd143)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_de328e5b097dd143)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_de328e5b097dd143)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_de328e5b097dd143)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_de328e5b097dd143)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_de328e5b097dd143)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_de328e5b097dd143)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_de328e5b097dd143)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_de328e5b097dd143)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_de328e5b097dd143)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_de328e5b097dd143)]
    fn reference_de328e5b097dd143(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_de328e5b097dd143"
        );
        std::hint::black_box(result)
    }
    fn setup_native_016597626fb7f528(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_016597626FB7F528,
        GROUP_NAME,
        "count_pcre_www_facebook_com_profile_016597626fb7f528"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_016597626fb7f528)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_016597626fb7f528)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_016597626fb7f528)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_016597626fb7f528)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_016597626fb7f528)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_016597626fb7f528)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_016597626fb7f528)]
    #[bench::zero_run(args = (7usize), setup = setup_native_016597626fb7f528)]
    #[bench::space_run(args = (8usize), setup = setup_native_016597626fb7f528)]
    #[bench::newline_run(args = (9usize), setup = setup_native_016597626fb7f528)]
    #[bench::alternating(args = (10usize), setup = setup_native_016597626fb7f528)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_016597626fb7f528)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_016597626fb7f528)]
    fn native_016597626fb7f528(input: support::Input) -> usize {
        let result = native_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_016597626fb7f528"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_016597626fb7f528(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_016597626FB7F528,
        GROUP_NAME,
        "count_rust_www_facebook_com_profile_016597626fb7f528"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_016597626fb7f528)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_016597626fb7f528)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_016597626fb7f528)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_016597626fb7f528)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_016597626fb7f528)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_016597626fb7f528)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_016597626fb7f528)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_016597626fb7f528)]
    #[bench::space_run(args = (8usize), setup = setup_rust_016597626fb7f528)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_016597626fb7f528)]
    #[bench::alternating(args = (10usize), setup = setup_rust_016597626fb7f528)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_016597626fb7f528)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_016597626fb7f528)]
    fn rust_016597626fb7f528(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_016597626fb7f528"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_016597626fb7f528(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_016597626FB7F528,
        GROUP_NAME,
        "count_rust_www_facebook_com_profile_016597626fb7f528"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_016597626fb7f528)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_016597626fb7f528)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_016597626fb7f528)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_016597626fb7f528)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_016597626fb7f528)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_016597626fb7f528)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_016597626fb7f528)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_016597626fb7f528)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_016597626fb7f528)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_016597626fb7f528)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_016597626fb7f528)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_016597626fb7f528)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_016597626fb7f528)]
    fn reference_016597626fb7f528(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_016597626fb7f528"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6bcc8cff737166fa(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6BCC8CFF737166FA,
        GROUP_NAME,
        "count_rust_xffsmb2_x00_x00_x00_6bcc8cff737166fa"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6bcc8cff737166fa)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6bcc8cff737166fa)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6bcc8cff737166fa)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6bcc8cff737166fa)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6bcc8cff737166fa)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6bcc8cff737166fa)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6bcc8cff737166fa)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6bcc8cff737166fa)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6bcc8cff737166fa)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6bcc8cff737166fa)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6bcc8cff737166fa)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6bcc8cff737166fa)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6bcc8cff737166fa)]
    fn rust_6bcc8cff737166fa(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6bcc8cff737166fa"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6bcc8cff737166fa(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6BCC8CFF737166FA,
        GROUP_NAME,
        "count_rust_xffsmb2_x00_x00_x00_6bcc8cff737166fa"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6bcc8cff737166fa)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6bcc8cff737166fa)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6bcc8cff737166fa)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6bcc8cff737166fa)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6bcc8cff737166fa)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6bcc8cff737166fa)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6bcc8cff737166fa)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6bcc8cff737166fa)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6bcc8cff737166fa)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6bcc8cff737166fa)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6bcc8cff737166fa)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6bcc8cff737166fa)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6bcc8cff737166fa)]
    fn reference_6bcc8cff737166fa(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6bcc8cff737166fa"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9daaf3588250c838(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9DAAF3588250C838,
        GROUP_NAME,
        "count_rust_x00_x21_xf9_x04_9daaf3588250c838"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9daaf3588250c838)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9daaf3588250c838)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9daaf3588250c838)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9daaf3588250c838)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9daaf3588250c838)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9daaf3588250c838)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9daaf3588250c838)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9daaf3588250c838)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9daaf3588250c838)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9daaf3588250c838)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9daaf3588250c838)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9daaf3588250c838)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9daaf3588250c838)]
    fn rust_9daaf3588250c838(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9daaf3588250c838"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9daaf3588250c838(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9DAAF3588250C838,
        GROUP_NAME,
        "count_rust_x00_x21_xf9_x04_9daaf3588250c838"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9daaf3588250c838)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9daaf3588250c838)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9daaf3588250c838)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9daaf3588250c838)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9daaf3588250c838)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9daaf3588250c838)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9daaf3588250c838)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9daaf3588250c838)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9daaf3588250c838)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9daaf3588250c838)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9daaf3588250c838)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9daaf3588250c838)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9daaf3588250c838)]
    fn reference_9daaf3588250c838(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9daaf3588250c838"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_298d914fa54a58e8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_298D914FA54A58E8,
        GROUP_NAME,
        "count_rust_xb9_3_x00_x81_298d914fa54a58e8"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_298d914fa54a58e8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_298d914fa54a58e8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_298d914fa54a58e8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_298d914fa54a58e8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_298d914fa54a58e8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_298d914fa54a58e8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_298d914fa54a58e8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_298d914fa54a58e8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_298d914fa54a58e8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_298d914fa54a58e8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_298d914fa54a58e8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_298d914fa54a58e8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_298d914fa54a58e8)]
    fn rust_298d914fa54a58e8(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_298d914fa54a58e8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_298d914fa54a58e8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_298D914FA54A58E8,
        GROUP_NAME,
        "count_rust_xb9_3_x00_x81_298d914fa54a58e8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_298d914fa54a58e8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_298d914fa54a58e8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_298d914fa54a58e8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_298d914fa54a58e8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_298d914fa54a58e8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_298d914fa54a58e8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_298d914fa54a58e8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_298d914fa54a58e8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_298d914fa54a58e8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_298d914fa54a58e8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_298d914fa54a58e8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_298d914fa54a58e8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_298d914fa54a58e8)]
    fn reference_298d914fa54a58e8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_298d914fa54a58e8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0538ce9e4b8f8984(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0538CE9E4B8F8984,
        GROUP_NAME,
        "count_rust_a_za_z0_9_0538ce9e4b8f8984"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0538ce9e4b8f8984)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0538ce9e4b8f8984)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0538ce9e4b8f8984)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0538ce9e4b8f8984)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0538ce9e4b8f8984)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0538ce9e4b8f8984)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0538ce9e4b8f8984)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0538ce9e4b8f8984)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0538ce9e4b8f8984)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0538ce9e4b8f8984)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0538ce9e4b8f8984)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0538ce9e4b8f8984)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0538ce9e4b8f8984)]
    fn rust_0538ce9e4b8f8984(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0538ce9e4b8f8984"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0538ce9e4b8f8984(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0538CE9E4B8F8984,
        GROUP_NAME,
        "count_rust_a_za_z0_9_0538ce9e4b8f8984"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0538ce9e4b8f8984)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0538ce9e4b8f8984)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0538ce9e4b8f8984)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0538ce9e4b8f8984)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0538ce9e4b8f8984)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0538ce9e4b8f8984)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0538ce9e4b8f8984)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0538ce9e4b8f8984)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0538ce9e4b8f8984)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0538ce9e4b8f8984)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0538ce9e4b8f8984)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0538ce9e4b8f8984)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0538ce9e4b8f8984)]
    fn reference_0538ce9e4b8f8984(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0538ce9e4b8f8984"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1978dc0296dbb2d9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1978DC0296DBB2D9,
        GROUP_NAME,
        "count_rust_x80_xff_1978dc0296dbb2d9"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1978dc0296dbb2d9)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1978dc0296dbb2d9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1978dc0296dbb2d9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1978dc0296dbb2d9)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1978dc0296dbb2d9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1978dc0296dbb2d9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1978dc0296dbb2d9)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1978dc0296dbb2d9)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1978dc0296dbb2d9)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1978dc0296dbb2d9)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1978dc0296dbb2d9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1978dc0296dbb2d9)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1978dc0296dbb2d9)]
    fn rust_1978dc0296dbb2d9(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1978dc0296dbb2d9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1978dc0296dbb2d9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1978DC0296DBB2D9,
        GROUP_NAME,
        "count_rust_x80_xff_1978dc0296dbb2d9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1978dc0296dbb2d9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1978dc0296dbb2d9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1978dc0296dbb2d9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1978dc0296dbb2d9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1978dc0296dbb2d9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1978dc0296dbb2d9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1978dc0296dbb2d9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1978dc0296dbb2d9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1978dc0296dbb2d9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1978dc0296dbb2d9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1978dc0296dbb2d9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1978dc0296dbb2d9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1978dc0296dbb2d9)]
    fn reference_1978dc0296dbb2d9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1978dc0296dbb2d9"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2145aa09aee59742(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2145AA09AEE59742,
        GROUP_NAME,
        "count_rust_a_z0_9_2145aa09aee59742"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2145aa09aee59742)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2145aa09aee59742)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2145aa09aee59742)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2145aa09aee59742)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2145aa09aee59742)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2145aa09aee59742)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2145aa09aee59742)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2145aa09aee59742)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2145aa09aee59742)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2145aa09aee59742)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2145aa09aee59742)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2145aa09aee59742)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2145aa09aee59742)]
    fn rust_2145aa09aee59742(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2145aa09aee59742"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2145aa09aee59742(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2145AA09AEE59742,
        GROUP_NAME,
        "count_rust_a_z0_9_2145aa09aee59742"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2145aa09aee59742)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2145aa09aee59742)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2145aa09aee59742)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2145aa09aee59742)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2145aa09aee59742)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2145aa09aee59742)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2145aa09aee59742)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2145aa09aee59742)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2145aa09aee59742)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2145aa09aee59742)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2145aa09aee59742)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2145aa09aee59742)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2145aa09aee59742)]
    fn reference_2145aa09aee59742(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2145aa09aee59742"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_35ada8d599fe0d87(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_35ADA8D599FE0D87,
        GROUP_NAME,
        "count_rust_a_za_z0_9_35ada8d599fe0d87"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_35ada8d599fe0d87)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_35ada8d599fe0d87)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_35ada8d599fe0d87)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_35ada8d599fe0d87)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_35ada8d599fe0d87)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_35ada8d599fe0d87)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_35ada8d599fe0d87)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_35ada8d599fe0d87)]
    #[bench::space_run(args = (8usize), setup = setup_rust_35ada8d599fe0d87)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_35ada8d599fe0d87)]
    #[bench::alternating(args = (10usize), setup = setup_rust_35ada8d599fe0d87)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_35ada8d599fe0d87)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_35ada8d599fe0d87)]
    fn rust_35ada8d599fe0d87(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_35ada8d599fe0d87"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_35ada8d599fe0d87(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_35ADA8D599FE0D87,
        GROUP_NAME,
        "count_rust_a_za_z0_9_35ada8d599fe0d87"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_35ada8d599fe0d87)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_35ada8d599fe0d87)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_35ada8d599fe0d87)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_35ada8d599fe0d87)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_35ada8d599fe0d87)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_35ada8d599fe0d87)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_35ada8d599fe0d87)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_35ada8d599fe0d87)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_35ada8d599fe0d87)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_35ada8d599fe0d87)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_35ada8d599fe0d87)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_35ada8d599fe0d87)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_35ada8d599fe0d87)]
    fn reference_35ada8d599fe0d87(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_35ada8d599fe0d87"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4062b1d5a0a307d2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4062B1D5A0A307D2,
        GROUP_NAME,
        "count_rust_a_za_z0_9_4062b1d5a0a307d2"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4062b1d5a0a307d2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4062b1d5a0a307d2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4062b1d5a0a307d2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4062b1d5a0a307d2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4062b1d5a0a307d2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4062b1d5a0a307d2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4062b1d5a0a307d2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4062b1d5a0a307d2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4062b1d5a0a307d2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4062b1d5a0a307d2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4062b1d5a0a307d2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4062b1d5a0a307d2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4062b1d5a0a307d2)]
    fn rust_4062b1d5a0a307d2(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4062b1d5a0a307d2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4062b1d5a0a307d2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4062B1D5A0A307D2,
        GROUP_NAME,
        "count_rust_a_za_z0_9_4062b1d5a0a307d2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4062b1d5a0a307d2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4062b1d5a0a307d2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4062b1d5a0a307d2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4062b1d5a0a307d2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4062b1d5a0a307d2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4062b1d5a0a307d2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4062b1d5a0a307d2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4062b1d5a0a307d2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4062b1d5a0a307d2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4062b1d5a0a307d2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4062b1d5a0a307d2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4062b1d5a0a307d2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4062b1d5a0a307d2)]
    fn reference_4062b1d5a0a307d2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4062b1d5a0a307d2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5058730d1f1beace(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5058730D1F1BEACE,
        GROUP_NAME,
        "count_rust_a_za_z0_9_5058730d1f1beace"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5058730d1f1beace)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5058730d1f1beace)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5058730d1f1beace)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5058730d1f1beace)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5058730d1f1beace)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5058730d1f1beace)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5058730d1f1beace)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5058730d1f1beace)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5058730d1f1beace)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5058730d1f1beace)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5058730d1f1beace)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5058730d1f1beace)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5058730d1f1beace)]
    fn rust_5058730d1f1beace(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5058730d1f1beace"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5058730d1f1beace(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5058730D1F1BEACE,
        GROUP_NAME,
        "count_rust_a_za_z0_9_5058730d1f1beace"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5058730d1f1beace)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5058730d1f1beace)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5058730d1f1beace)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5058730d1f1beace)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5058730d1f1beace)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5058730d1f1beace)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5058730d1f1beace)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5058730d1f1beace)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5058730d1f1beace)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5058730d1f1beace)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5058730d1f1beace)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5058730d1f1beace)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5058730d1f1beace)]
    fn reference_5058730d1f1beace(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5058730d1f1beace"
        );
        std::hint::black_box(result)
    }
    fn setup_native_64d74af551a41df0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_64D74AF551A41DF0,
        GROUP_NAME,
        "count_pcre_a_za_z0_9_64d74af551a41df0"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_64d74af551a41df0)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_64d74af551a41df0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_64d74af551a41df0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_64d74af551a41df0)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_64d74af551a41df0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_64d74af551a41df0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_64d74af551a41df0)]
    #[bench::zero_run(args = (7usize), setup = setup_native_64d74af551a41df0)]
    #[bench::space_run(args = (8usize), setup = setup_native_64d74af551a41df0)]
    #[bench::newline_run(args = (9usize), setup = setup_native_64d74af551a41df0)]
    #[bench::alternating(args = (10usize), setup = setup_native_64d74af551a41df0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_64d74af551a41df0)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_64d74af551a41df0)]
    fn native_64d74af551a41df0(input: support::Input) -> usize {
        let result = native_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_64d74af551a41df0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_64d74af551a41df0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_64D74AF551A41DF0,
        GROUP_NAME,
        "count_rust_a_za_z0_9_64d74af551a41df0"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_64d74af551a41df0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_64d74af551a41df0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_64d74af551a41df0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_64d74af551a41df0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_64d74af551a41df0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_64d74af551a41df0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_64d74af551a41df0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_64d74af551a41df0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_64d74af551a41df0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_64d74af551a41df0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_64d74af551a41df0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_64d74af551a41df0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_64d74af551a41df0)]
    fn rust_64d74af551a41df0(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_64d74af551a41df0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_64d74af551a41df0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_64D74AF551A41DF0,
        GROUP_NAME,
        "count_rust_a_za_z0_9_64d74af551a41df0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_64d74af551a41df0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_64d74af551a41df0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_64d74af551a41df0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_64d74af551a41df0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_64d74af551a41df0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_64d74af551a41df0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_64d74af551a41df0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_64d74af551a41df0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_64d74af551a41df0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_64d74af551a41df0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_64d74af551a41df0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_64d74af551a41df0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_64d74af551a41df0)]
    fn reference_64d74af551a41df0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_64d74af551a41df0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_674689832323085b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_674689832323085B,
        GROUP_NAME,
        "count_rust_a_za_z0_9_674689832323085b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_674689832323085b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_674689832323085b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_674689832323085b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_674689832323085b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_674689832323085b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_674689832323085b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_674689832323085b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_674689832323085b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_674689832323085b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_674689832323085b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_674689832323085b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_674689832323085b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_674689832323085b)]
    fn rust_674689832323085b(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_674689832323085b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_674689832323085b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_674689832323085B,
        GROUP_NAME,
        "count_rust_a_za_z0_9_674689832323085b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_674689832323085b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_674689832323085b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_674689832323085b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_674689832323085b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_674689832323085b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_674689832323085b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_674689832323085b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_674689832323085b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_674689832323085b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_674689832323085b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_674689832323085b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_674689832323085b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_674689832323085b)]
    fn reference_674689832323085b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_674689832323085b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_71520a0801a9a454(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_71520A0801A9A454, GROUP_NAME, "count_rust_s_71520a0801a9a454")]
    #[bench::empty(args = (0usize), setup = setup_rust_71520a0801a9a454)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_71520a0801a9a454)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_71520a0801a9a454)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_71520a0801a9a454)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_71520a0801a9a454)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_71520a0801a9a454)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_71520a0801a9a454)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_71520a0801a9a454)]
    #[bench::space_run(args = (8usize), setup = setup_rust_71520a0801a9a454)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_71520a0801a9a454)]
    #[bench::alternating(args = (10usize), setup = setup_rust_71520a0801a9a454)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_71520a0801a9a454)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_71520a0801a9a454)]
    fn rust_71520a0801a9a454(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_71520a0801a9a454"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_71520a0801a9a454(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_71520A0801A9A454,
        GROUP_NAME,
        "count_rust_s_71520a0801a9a454"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_71520a0801a9a454)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_71520a0801a9a454)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_71520a0801a9a454)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_71520a0801a9a454)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_71520a0801a9a454)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_71520a0801a9a454)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_71520a0801a9a454)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_71520a0801a9a454)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_71520a0801a9a454)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_71520a0801a9a454)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_71520a0801a9a454)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_71520a0801a9a454)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_71520a0801a9a454)]
    fn reference_71520a0801a9a454(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_71520a0801a9a454"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_762eeae2938c5fea(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_762EEAE2938C5FEA,
        GROUP_NAME,
        "count_rust_p_l_0_9_762eeae2938c5fea"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_762eeae2938c5fea)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_762eeae2938c5fea)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_762eeae2938c5fea)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_762eeae2938c5fea)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_762eeae2938c5fea)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_762eeae2938c5fea)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_762eeae2938c5fea)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_762eeae2938c5fea)]
    #[bench::space_run(args = (8usize), setup = setup_rust_762eeae2938c5fea)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_762eeae2938c5fea)]
    #[bench::alternating(args = (10usize), setup = setup_rust_762eeae2938c5fea)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_762eeae2938c5fea)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_762eeae2938c5fea)]
    fn rust_762eeae2938c5fea(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_762eeae2938c5fea"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_762eeae2938c5fea(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_762EEAE2938C5FEA,
        GROUP_NAME,
        "count_rust_p_l_0_9_762eeae2938c5fea"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_762eeae2938c5fea)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_762eeae2938c5fea)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_762eeae2938c5fea)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_762eeae2938c5fea)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_762eeae2938c5fea)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_762eeae2938c5fea)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_762eeae2938c5fea)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_762eeae2938c5fea)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_762eeae2938c5fea)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_762eeae2938c5fea)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_762eeae2938c5fea)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_762eeae2938c5fea)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_762eeae2938c5fea)]
    fn reference_762eeae2938c5fea(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_762eeae2938c5fea"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7b1fbbd7cc62999c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7B1FBBD7CC62999C,
        GROUP_NAME,
        "count_rust_a_za_z0_9_7b1fbbd7cc62999c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7b1fbbd7cc62999c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7b1fbbd7cc62999c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7b1fbbd7cc62999c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7b1fbbd7cc62999c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7b1fbbd7cc62999c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7b1fbbd7cc62999c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7b1fbbd7cc62999c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7b1fbbd7cc62999c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7b1fbbd7cc62999c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7b1fbbd7cc62999c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7b1fbbd7cc62999c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7b1fbbd7cc62999c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7b1fbbd7cc62999c)]
    fn rust_7b1fbbd7cc62999c(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7b1fbbd7cc62999c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7b1fbbd7cc62999c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7B1FBBD7CC62999C,
        GROUP_NAME,
        "count_rust_a_za_z0_9_7b1fbbd7cc62999c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7b1fbbd7cc62999c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7b1fbbd7cc62999c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7b1fbbd7cc62999c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7b1fbbd7cc62999c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7b1fbbd7cc62999c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7b1fbbd7cc62999c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7b1fbbd7cc62999c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7b1fbbd7cc62999c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7b1fbbd7cc62999c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7b1fbbd7cc62999c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7b1fbbd7cc62999c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7b1fbbd7cc62999c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7b1fbbd7cc62999c)]
    fn reference_7b1fbbd7cc62999c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7b1fbbd7cc62999c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_832c425fad32e3f1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_832C425FAD32E3F1,
        GROUP_NAME,
        "count_rust_p_m_p_l_832c425fad32e3f1"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_832c425fad32e3f1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_832c425fad32e3f1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_832c425fad32e3f1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_832c425fad32e3f1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_832c425fad32e3f1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_832c425fad32e3f1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_832c425fad32e3f1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_832c425fad32e3f1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_832c425fad32e3f1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_832c425fad32e3f1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_832c425fad32e3f1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_832c425fad32e3f1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_832c425fad32e3f1)]
    fn rust_832c425fad32e3f1(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_832c425fad32e3f1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_832c425fad32e3f1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_832C425FAD32E3F1,
        GROUP_NAME,
        "count_rust_p_m_p_l_832c425fad32e3f1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_832c425fad32e3f1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_832c425fad32e3f1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_832c425fad32e3f1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_832c425fad32e3f1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_832c425fad32e3f1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_832c425fad32e3f1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_832c425fad32e3f1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_832c425fad32e3f1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_832c425fad32e3f1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_832c425fad32e3f1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_832c425fad32e3f1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_832c425fad32e3f1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_832c425fad32e3f1)]
    fn reference_832c425fad32e3f1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_832c425fad32e3f1"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a60169835bdfb88b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A60169835BDFB88B,
        GROUP_NAME,
        "count_rust_p_ascii_a60169835bdfb88b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a60169835bdfb88b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a60169835bdfb88b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a60169835bdfb88b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a60169835bdfb88b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a60169835bdfb88b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a60169835bdfb88b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a60169835bdfb88b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a60169835bdfb88b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a60169835bdfb88b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a60169835bdfb88b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a60169835bdfb88b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a60169835bdfb88b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a60169835bdfb88b)]
    fn rust_a60169835bdfb88b(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a60169835bdfb88b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a60169835bdfb88b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A60169835BDFB88B,
        GROUP_NAME,
        "count_rust_p_ascii_a60169835bdfb88b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a60169835bdfb88b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a60169835bdfb88b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a60169835bdfb88b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a60169835bdfb88b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a60169835bdfb88b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a60169835bdfb88b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a60169835bdfb88b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a60169835bdfb88b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a60169835bdfb88b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a60169835bdfb88b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a60169835bdfb88b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a60169835bdfb88b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a60169835bdfb88b)]
    fn reference_a60169835bdfb88b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a60169835bdfb88b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c03fdf18eadd9962(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C03FDF18EADD9962,
        GROUP_NAME,
        "count_rust_p_m_p_l_c03fdf18eadd9962"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c03fdf18eadd9962)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c03fdf18eadd9962)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c03fdf18eadd9962)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c03fdf18eadd9962)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c03fdf18eadd9962)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c03fdf18eadd9962)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c03fdf18eadd9962)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c03fdf18eadd9962)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c03fdf18eadd9962)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c03fdf18eadd9962)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c03fdf18eadd9962)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c03fdf18eadd9962)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c03fdf18eadd9962)]
    fn rust_c03fdf18eadd9962(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c03fdf18eadd9962"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c03fdf18eadd9962(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C03FDF18EADD9962,
        GROUP_NAME,
        "count_rust_p_m_p_l_c03fdf18eadd9962"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c03fdf18eadd9962)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c03fdf18eadd9962)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c03fdf18eadd9962)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c03fdf18eadd9962)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c03fdf18eadd9962)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c03fdf18eadd9962)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c03fdf18eadd9962)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c03fdf18eadd9962)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c03fdf18eadd9962)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c03fdf18eadd9962)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c03fdf18eadd9962)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c03fdf18eadd9962)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c03fdf18eadd9962)]
    fn reference_c03fdf18eadd9962(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c03fdf18eadd9962"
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
                criterion::BenchmarkId::new(RUST_B5DC3F1EFD024356.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b5dc3f1efd024356(regime);
                    bencher.iter(|| rust_b5dc3f1efd024356(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B5DC3F1EFD024356.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b5dc3f1efd024356(regime);
                    bencher.iter(|| reference_b5dc3f1efd024356(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3F4D51CE649303D7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3f4d51ce649303d7(regime);
                    bencher.iter(|| rust_3f4d51ce649303d7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3F4D51CE649303D7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3f4d51ce649303d7(regime);
                    bencher.iter(|| reference_3f4d51ce649303d7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_19F7F3D988BF4DD8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_19f7f3d988bf4dd8(regime);
                    bencher.iter(|| rust_19f7f3d988bf4dd8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_19F7F3D988BF4DD8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_19f7f3d988bf4dd8(regime);
                    bencher.iter(|| reference_19f7f3d988bf4dd8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5B6D1957E13366B6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5b6d1957e13366b6(regime);
                    bencher.iter(|| rust_5b6d1957e13366b6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5B6D1957E13366B6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5b6d1957e13366b6(regime);
                    bencher.iter(|| reference_5b6d1957e13366b6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BC27764B99647999.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_bc27764b99647999(regime);
                    bencher.iter(|| rust_bc27764b99647999(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BC27764B99647999.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_bc27764b99647999(regime);
                    bencher.iter(|| reference_bc27764b99647999(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_147DE2D4F90E78B8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_147de2d4f90e78b8(regime);
                    bencher.iter(|| rust_147de2d4f90e78b8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_147DE2D4F90E78B8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_147de2d4f90e78b8(regime);
                    bencher.iter(|| reference_147de2d4f90e78b8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_75106C51DAA28B14.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_75106c51daa28b14(regime);
                    bencher.iter(|| rust_75106c51daa28b14(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_75106C51DAA28B14.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_75106c51daa28b14(regime);
                    bencher.iter(|| reference_75106c51daa28b14(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_81A238E3607F3665.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_81a238e3607f3665(regime);
                    bencher.iter(|| rust_81a238e3607f3665(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_81A238E3607F3665.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_81a238e3607f3665(regime);
                    bencher.iter(|| reference_81a238e3607f3665(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4C0F5882E116B468.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4c0f5882e116b468(regime);
                    bencher.iter(|| rust_4c0f5882e116b468(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4C0F5882E116B468.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4c0f5882e116b468(regime);
                    bencher.iter(|| reference_4c0f5882e116b468(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_567625E920EACEB2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_567625e920eaceb2(regime);
                    bencher.iter(|| rust_567625e920eaceb2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_567625E920EACEB2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_567625e920eaceb2(regime);
                    bencher.iter(|| reference_567625e920eaceb2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_6AE698D5E65465EA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_6ae698d5e65465ea(regime);
                    bencher.iter(|| native_6ae698d5e65465ea(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6AE698D5E65465EA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6ae698d5e65465ea(regime);
                    bencher.iter(|| rust_6ae698d5e65465ea(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6AE698D5E65465EA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6ae698d5e65465ea(regime);
                    bencher.iter(|| reference_6ae698d5e65465ea(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_714F6EE54C9A890E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_714f6ee54c9a890e(regime);
                    bencher.iter(|| native_714f6ee54c9a890e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_714F6EE54C9A890E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_714f6ee54c9a890e(regime);
                    bencher.iter(|| rust_714f6ee54c9a890e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_714F6EE54C9A890E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_714f6ee54c9a890e(regime);
                    bencher.iter(|| reference_714f6ee54c9a890e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_525747BAA0BEF61B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_525747baa0bef61b(regime);
                    bencher.iter(|| native_525747baa0bef61b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_525747BAA0BEF61B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_525747baa0bef61b(regime);
                    bencher.iter(|| rust_525747baa0bef61b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_525747BAA0BEF61B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_525747baa0bef61b(regime);
                    bencher.iter(|| reference_525747baa0bef61b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_DE328E5B097DD143.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_de328e5b097dd143(regime);
                    bencher.iter(|| native_de328e5b097dd143(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DE328E5B097DD143.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_de328e5b097dd143(regime);
                    bencher.iter(|| rust_de328e5b097dd143(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DE328E5B097DD143.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_de328e5b097dd143(regime);
                    bencher.iter(|| reference_de328e5b097dd143(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_016597626FB7F528.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_016597626fb7f528(regime);
                    bencher.iter(|| native_016597626fb7f528(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_016597626FB7F528.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_016597626fb7f528(regime);
                    bencher.iter(|| rust_016597626fb7f528(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_016597626FB7F528.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_016597626fb7f528(regime);
                    bencher.iter(|| reference_016597626fb7f528(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6BCC8CFF737166FA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6bcc8cff737166fa(regime);
                    bencher.iter(|| rust_6bcc8cff737166fa(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6BCC8CFF737166FA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6bcc8cff737166fa(regime);
                    bencher.iter(|| reference_6bcc8cff737166fa(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9DAAF3588250C838.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9daaf3588250c838(regime);
                    bencher.iter(|| rust_9daaf3588250c838(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9DAAF3588250C838.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9daaf3588250c838(regime);
                    bencher.iter(|| reference_9daaf3588250c838(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_298D914FA54A58E8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_298d914fa54a58e8(regime);
                    bencher.iter(|| rust_298d914fa54a58e8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_298D914FA54A58E8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_298d914fa54a58e8(regime);
                    bencher.iter(|| reference_298d914fa54a58e8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0538CE9E4B8F8984.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0538ce9e4b8f8984(regime);
                    bencher.iter(|| rust_0538ce9e4b8f8984(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0538CE9E4B8F8984.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0538ce9e4b8f8984(regime);
                    bencher.iter(|| reference_0538ce9e4b8f8984(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1978DC0296DBB2D9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1978dc0296dbb2d9(regime);
                    bencher.iter(|| rust_1978dc0296dbb2d9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1978DC0296DBB2D9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1978dc0296dbb2d9(regime);
                    bencher.iter(|| reference_1978dc0296dbb2d9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2145AA09AEE59742.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2145aa09aee59742(regime);
                    bencher.iter(|| rust_2145aa09aee59742(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2145AA09AEE59742.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2145aa09aee59742(regime);
                    bencher.iter(|| reference_2145aa09aee59742(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_35ADA8D599FE0D87.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_35ada8d599fe0d87(regime);
                    bencher.iter(|| rust_35ada8d599fe0d87(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_35ADA8D599FE0D87.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_35ada8d599fe0d87(regime);
                    bencher.iter(|| reference_35ada8d599fe0d87(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4062B1D5A0A307D2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4062b1d5a0a307d2(regime);
                    bencher.iter(|| rust_4062b1d5a0a307d2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4062B1D5A0A307D2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4062b1d5a0a307d2(regime);
                    bencher.iter(|| reference_4062b1d5a0a307d2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5058730D1F1BEACE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5058730d1f1beace(regime);
                    bencher.iter(|| rust_5058730d1f1beace(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5058730D1F1BEACE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5058730d1f1beace(regime);
                    bencher.iter(|| reference_5058730d1f1beace(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_64D74AF551A41DF0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_64d74af551a41df0(regime);
                    bencher.iter(|| native_64d74af551a41df0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_64D74AF551A41DF0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_64d74af551a41df0(regime);
                    bencher.iter(|| rust_64d74af551a41df0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_64D74AF551A41DF0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_64d74af551a41df0(regime);
                    bencher.iter(|| reference_64d74af551a41df0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_674689832323085B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_674689832323085b(regime);
                    bencher.iter(|| rust_674689832323085b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_674689832323085B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_674689832323085b(regime);
                    bencher.iter(|| reference_674689832323085b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_71520A0801A9A454.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_71520a0801a9a454(regime);
                    bencher.iter(|| rust_71520a0801a9a454(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_71520A0801A9A454.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_71520a0801a9a454(regime);
                    bencher.iter(|| reference_71520a0801a9a454(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_762EEAE2938C5FEA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_762eeae2938c5fea(regime);
                    bencher.iter(|| rust_762eeae2938c5fea(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_762EEAE2938C5FEA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_762eeae2938c5fea(regime);
                    bencher.iter(|| reference_762eeae2938c5fea(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7B1FBBD7CC62999C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7b1fbbd7cc62999c(regime);
                    bencher.iter(|| rust_7b1fbbd7cc62999c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7B1FBBD7CC62999C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7b1fbbd7cc62999c(regime);
                    bencher.iter(|| reference_7b1fbbd7cc62999c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_832C425FAD32E3F1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_832c425fad32e3f1(regime);
                    bencher.iter(|| rust_832c425fad32e3f1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_832C425FAD32E3F1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_832c425fad32e3f1(regime);
                    bencher.iter(|| reference_832c425fad32e3f1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A60169835BDFB88B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a60169835bdfb88b(regime);
                    bencher.iter(|| rust_a60169835bdfb88b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A60169835BDFB88B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a60169835bdfb88b(regime);
                    bencher.iter(|| reference_a60169835bdfb88b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C03FDF18EADD9962.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c03fdf18eadd9962(regime);
                    bencher.iter(|| rust_c03fdf18eadd9962(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C03FDF18EADD9962.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c03fdf18eadd9962(regime);
                    bencher.iter(|| reference_c03fdf18eadd9962(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [RUST_B5DC3F1EFD024356 , REFERENCE_B5DC3F1EFD024356 , RUST_3F4D51CE649303D7 , REFERENCE_3F4D51CE649303D7 , RUST_19F7F3D988BF4DD8 , REFERENCE_19F7F3D988BF4DD8 , RUST_5B6D1957E13366B6 , REFERENCE_5B6D1957E13366B6 , RUST_BC27764B99647999 , REFERENCE_BC27764B99647999 , RUST_147DE2D4F90E78B8 , REFERENCE_147DE2D4F90E78B8 , RUST_75106C51DAA28B14 , REFERENCE_75106C51DAA28B14 , RUST_81A238E3607F3665 , REFERENCE_81A238E3607F3665 , RUST_4C0F5882E116B468 , REFERENCE_4C0F5882E116B468 , RUST_567625E920EACEB2 , REFERENCE_567625E920EACEB2 , NATIVE_6AE698D5E65465EA , RUST_6AE698D5E65465EA , REFERENCE_6AE698D5E65465EA , NATIVE_714F6EE54C9A890E , RUST_714F6EE54C9A890E , REFERENCE_714F6EE54C9A890E , NATIVE_525747BAA0BEF61B , RUST_525747BAA0BEF61B , REFERENCE_525747BAA0BEF61B , NATIVE_DE328E5B097DD143 , RUST_DE328E5B097DD143 , REFERENCE_DE328E5B097DD143 , NATIVE_016597626FB7F528 , RUST_016597626FB7F528 , REFERENCE_016597626FB7F528 , RUST_6BCC8CFF737166FA , REFERENCE_6BCC8CFF737166FA , RUST_9DAAF3588250C838 , REFERENCE_9DAAF3588250C838 , RUST_298D914FA54A58E8 , REFERENCE_298D914FA54A58E8 , RUST_0538CE9E4B8F8984 , REFERENCE_0538CE9E4B8F8984 , RUST_1978DC0296DBB2D9 , REFERENCE_1978DC0296DBB2D9 , RUST_2145AA09AEE59742 , REFERENCE_2145AA09AEE59742 , RUST_35ADA8D599FE0D87 , REFERENCE_35ADA8D599FE0D87 , RUST_4062B1D5A0A307D2 , REFERENCE_4062B1D5A0A307D2 , RUST_5058730D1F1BEACE , REFERENCE_5058730D1F1BEACE , NATIVE_64D74AF551A41DF0 , RUST_64D74AF551A41DF0 , REFERENCE_64D74AF551A41DF0 , RUST_674689832323085B , REFERENCE_674689832323085B , RUST_71520A0801A9A454 , REFERENCE_71520A0801A9A454 , RUST_762EEAE2938C5FEA , REFERENCE_762EEAE2938C5FEA , RUST_7B1FBBD7CC62999C , REFERENCE_7B1FBBD7CC62999C , RUST_832C425FAD32E3F1 , REFERENCE_832C425FAD32E3F1 , RUST_A60169835BDFB88B , REFERENCE_A60169835BDFB88B , RUST_C03FDF18EADD9962 , REFERENCE_C03FDF18EADD9962] , } , } ,);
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
