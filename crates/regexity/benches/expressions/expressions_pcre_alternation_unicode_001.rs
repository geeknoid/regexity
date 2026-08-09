//! Count workloads for related pcre expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_pcre_alternation_unicode_001";
regexity::regex!(Native0, "([\\d,]+)(?:M| month)", dialect = Pcre);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "([\\d,]+)(?:M| month)", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(Native1, "([\\d,]+)(?:s| second)", dialect = Pcre);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "([\\d,]+)(?:s| second)", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(Native2, "([\\d,]+)(?:W| week)", dialect = Pcre);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, "([\\d,]+)(?:W| week)", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(Native3, "([\\d,]+)(?:h| hour)", dialect = Pcre);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Rust3, "([\\d,]+)(?:h| hour)", dialect = Rust);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(
    Native4,
    "([0-9]{2})-([0-9]{2})-([0-9]{2}) +([0-9]{2}):([0-9]{2})(AM|PM) +([0-9]+|<DIR>) +(.+)",
    dialect = Pcre
);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(
    Rust4,
    "([0-9]{2})-([0-9]{2})-([0-9]{2}) +([0-9]{2}):([0-9]{2})(AM|PM) +([0-9]+|<DIR>) +(.+)",
    dialect = Rust
);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(
    Native5,
    "(.*)([[:space:]](LIMIT (.*)|PROCEDURE (.*)|FOR UPDATE|LOCK IN SHARE MODE))",
    dialect = Pcre
);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(
    Rust5,
    "(.*)([[:space:]](LIMIT (.*)|PROCEDURE (.*)|FOR UPDATE|LOCK IN SHARE MODE))",
    dialect = Rust
);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(
    Native6,
    "(.*)(Debug|Info|Notice|Warning|Error|Critical|Alert|Emergency)(.*)",
    dialect = Pcre
);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(
    Rust6,
    "(.*)(Debug|Info|Notice|Warning|Error|Critical|Alert|Emergency)(.*)",
    dialect = Rust
);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(
    Native7,
    "([\\s>])((www|ftp)\\.[\\w\\x80-\\xff\\#$%&~/.\\-;:=,?@\\[\\]+]+)",
    dialect = Pcre
);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(
    Rust7,
    "([\\s>])((www|ftp)\\.[\\w\\x80-\\xff\\#$%&~/.\\-;:=,?@\\[\\]+]+)",
    dialect = Rust
);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(Native8, "(?i)(\\s)(EQ|NE|GT|LT|GE|LE)(\\s)", dialect = Pcre);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Rust8, "(?i)(\\s)(EQ|NE|GT|LT|GE|LE)(\\s)", dialect = Rust);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(
    Native9,
    "(watchOS)[/ ](\\d+)\\.(\\d+)(?:\\.(\\d+)|)",
    dialect = Pcre
);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(
    Rust9,
    "(watchOS)[/ ](\\d+)\\.(\\d+)(?:\\.(\\d+)|)",
    dialect = Rust
);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(
    Native10,
    "(tvOS)[/ ](\\d+)\\.(\\d+)(?:\\.(\\d+)|)",
    dialect = Pcre
);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(
    Rust10,
    "(tvOS)[/ ](\\d+)\\.(\\d+)(?:\\.(\\d+)|)",
    dialect = Rust
);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(
    Native11,
    "(Linux)[ /](\\d+)\\.(\\d+)(?:\\.(\\d+)|).{0,100}gentoo",
    dialect = Pcre
);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(
    Rust11,
    "(Linux)[ /](\\d+)\\.(\\d+)(?:\\.(\\d+)|).{0,100}gentoo",
    dialect = Rust
);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(
    Native12,
    "(Android)[ \\-/](\\d+)(?:\\.(\\d+)|)(?:[.\\-]([a-z0-9]+)|)",
    dialect = Pcre
);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(
    Rust12,
    "(Android)[ \\-/](\\d+)(?:\\.(\\d+)|)(?:[.\\-]([a-z0-9]+)|)",
    dialect = Rust
);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(
    Native13,
    "(HarmonyOS)[\\s;]+(\\d+|)\\.?(\\d+|)\\.?(\\d+|)",
    dialect = Pcre
);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(
    Rust13,
    "(HarmonyOS)[\\s;]+(\\d+|)\\.?(\\d+|)\\.?(\\d+|)",
    dialect = Rust
);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(
    Native14,
    "(Java)[/ ]?\\d{1}\\.(\\d+)\\.(\\d+)[_-]*([a-zA-Z0-9]+|)",
    dialect = Pcre
);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(
    Rust14,
    "(Java)[/ ]?\\d{1}\\.(\\d+)\\.(\\d+)[_-]*([a-zA-Z0-9]+|)",
    dialect = Rust
);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(
    Native15,
    "(Opera Tablet).{0,200}Version/(\\d+)\\.(\\d+)(?:\\.(\\d+)|)",
    dialect = Pcre
);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(
    Rust15,
    "(Opera Tablet).{0,200}Version/(\\d+)\\.(\\d+)(?:\\.(\\d+)|)",
    dialect = Rust
);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(Native16, "(HipChat)/?(\\d+|)", dialect = Pcre);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(Rust16, "(HipChat)/?(\\d+|)", dialect = Rust);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(
    Native17,
    "(OpenVAS)(?:-VT)?(?:[ \\/](\\d+)(?:\\.(\\d+)|)(?:\\.(\\d+)|)|)",
    dialect = Pcre
);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(
    Rust17,
    "(OpenVAS)(?:-VT)?(?:[ \\/](\\d+)(?:\\.(\\d+)|)(?:\\.(\\d+)|)|)",
    dialect = Rust
);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(
    Native18,
    "(baidubrowser)[/\\s](\\d+)(?:\\.(\\d+)|)(?:\\.(\\d+)|)",
    dialect = Pcre
);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(
    Rust18,
    "(baidubrowser)[/\\s](\\d+)(?:\\.(\\d+)|)(?:\\.(\\d+)|)",
    dialect = Rust
);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(
    Native19,
    "(android)\\s(?:mobile\\/)(\\d+)(?:\\.(\\d+)(?:\\.(\\d+)|)|)",
    dialect = Pcre
);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(
    Rust19,
    "(android)\\s(?:mobile\\/)(\\d+)(?:\\.(\\d+)(?:\\.(\\d+)|)|)",
    dialect = Rust
);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(
    Native20,
    "(MozillaDeveloperPreview)/(\\d+)\\.(\\d+)([ab]\\d+[a-z]*|)",
    dialect = Pcre
);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(
    Rust20,
    "(MozillaDeveloperPreview)/(\\d+)\\.(\\d+)([ab]\\d+[a-z]*|)",
    dialect = Rust
);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(
    Native21,
    "(Firefox)/(\\d+)\\.(\\d+)([ab]\\d+[a-z]*|) \\(Swiftfox\\)",
    dialect = Pcre
);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(
    Rust21,
    "(Firefox)/(\\d+)\\.(\\d+)([ab]\\d+[a-z]*|) \\(Swiftfox\\)",
    dialect = Rust
);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(
    Native22,
    "(MSIE) (\\d+)\\.(\\d+)([a-z]\\d|[a-z]|);.{0,200} MSIECrawler",
    dialect = Pcre
);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(
    Rust22,
    "(MSIE) (\\d+)\\.(\\d+)([a-z]\\d|[a-z]|);.{0,200} MSIECrawler",
    dialect = Rust
);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(
    Native23,
    "(FxiOS)/(\\d+)\\.(\\d+)(\\.(\\d+)|)(\\.(\\d+)|)",
    dialect = Pcre
);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(
    Rust23,
    "(FxiOS)/(\\d+)\\.(\\d+)(\\.(\\d+)|)(\\.(\\d+)|)",
    dialect = Rust
);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(
    Native24,
    "(Firefox)/(\\d+)\\.(\\d+)(pre|[ab]\\d+[a-z]*|)",
    dialect = Pcre
);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(
    Rust24,
    "(Firefox)/(\\d+)\\.(\\d+)(pre|[ab]\\d+[a-z]*|)",
    dialect = Rust
);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(
    Native25,
    "(Netscape6)/(\\d+)\\.(\\d+)\\.?([ab]?\\d+|)",
    dialect = Pcre
);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(
    Rust25,
    "(Netscape6)/(\\d+)\\.(\\d+)\\.?([ab]?\\d+|)",
    dialect = Rust
);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(
    Native26,
    "(BonEcho)/(\\d+)\\.(\\d+)\\.?([ab]?\\d+|)",
    dialect = Pcre
);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(
    Rust26,
    "(BonEcho)/(\\d+)\\.(\\d+)\\.?([ab]?\\d+|)",
    dialect = Rust
);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(
    Native27,
    "(philpodder)/(\\d+)\\.(\\d+)\\.?([^.\\s]+|)\\.?([^.\\s]+|)",
    dialect = Pcre
);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(
    Rust27,
    "(philpodder)/(\\d+)\\.(\\d+)\\.?([^.\\s]+|)\\.?([^.\\s]+|)",
    dialect = Rust
);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(
    Native28,
    "(Tygron Platform) \\((\\d+)\\.(\\d+)\\.(\\d+(?:\\.\\d+| RC \\d+\\.\\d+))",
    dialect = Pcre
);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(
    Rust28,
    "(Tygron Platform) \\((\\d+)\\.(\\d+)\\.(\\d+(?:\\.\\d+| RC \\d+\\.\\d+))",
    dialect = Rust
);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(
    Native29,
    "(RCM CardDAV plugin)/(\\d+)\\.(\\d+)\\.(\\d+(?:-dev|))",
    dialect = Pcre
);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(
    Rust29,
    "(RCM CardDAV plugin)/(\\d+)\\.(\\d+)\\.(\\d+(?:-dev|))",
    dialect = Rust
);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(
    Native30,
    "(Firefox)/(\\d+)\\.(\\d+)\\.(\\d+(?:pre|)) \\(Swiftfox\\)",
    dialect = Pcre
);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(
    Rust30,
    "(Firefox)/(\\d+)\\.(\\d+)\\.(\\d+(?:pre|)) \\(Swiftfox\\)",
    dialect = Rust
);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(
    Native31,
    "(VivoBrowser)\\/(\\d+)\\.(\\d+)\\.(\\d+)(?:\\.(\\d+)|)",
    dialect = Pcre
);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(
    Rust31,
    "(VivoBrowser)\\/(\\d+)\\.(\\d+)\\.(\\d+)(?:\\.(\\d+)|)",
    dialect = Rust
);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 2410usize,
        id: "65362ef5eb4f542e",
        pattern: "([\\d,]+)(?:M| month)",
        engine: "Perl Regexp",
        url: "https://github.com/bestpractical/rt/blob/9bfed949a4e5cff52260fac4493723c74819ee74/lib/RT/Report/Entry.pm",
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
        index: 2416usize,
        id: "8eb1a6e78cd2d7c8",
        pattern: "([\\d,]+)(?:s| second)",
        engine: "Perl Regexp",
        url: "https://github.com/bestpractical/rt/blob/9bfed949a4e5cff52260fac4493723c74819ee74/lib/RT/Report/Entry.pm",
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
        index: 2411usize,
        id: "b70cbf40eb60916c",
        pattern: "([\\d,]+)(?:W| week)",
        engine: "Perl Regexp",
        url: "https://github.com/bestpractical/rt/blob/9bfed949a4e5cff52260fac4493723c74819ee74/lib/RT/Report/Entry.pm",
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
        index: 2414usize,
        id: "db5563f3f765bb2d",
        pattern: "([\\d,]+)(?:h| hour)",
        engine: "Perl Regexp",
        url: "https://github.com/bestpractical/rt/blob/9bfed949a4e5cff52260fac4493723c74819ee74/lib/RT/Report/Entry.pm",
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
        index: 2336usize,
        id: "06c0ae9057897030",
        pattern: "([0-9]{2})-([0-9]{2})-([0-9]{2}) +([0-9]{2}):([0-9]{2})(AM|PM) +([0-9]+|<DIR>) +(.+)",
        engine: "PHP PCRE2",
        url: "https://github.com/WordPress/wordpress-develop/blob/3f5fdc537810c3b11f8084f3d35398edad5f8f35/src/wp-admin/includes/class-ftp.php",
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
        index: 642usize,
        id: "5d7dc2dcb2bd161c",
        pattern: "(.*)([[:space:]](LIMIT (.*)|PROCEDURE (.*)|FOR UPDATE|LOCK IN SHARE MODE))",
        engine: "PHP PCRE2",
        url: "https://github.com/phpmyadmin/phpmyadmin/blob/3d9563c5ea5f1b1b8cedc3a5e4dbb5baaa0efde1/src/Display/Results.php",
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
        index: 641usize,
        id: "9ca3ecadc9a69fe9",
        pattern: "(.*)(Debug|Info|Notice|Warning|Error|Critical|Alert|Emergency)(.*)",
        engine: "PHP PCRE2",
        url: "https://github.com/Seldaek/monolog/blob/2a50ae6f387a6da963bf2e2662803a01517a58ca/src/Monolog/Handler/TestHandler.php",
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
        index: 2428usize,
        id: "b72ecb50574ec703",
        pattern: "([\\s>])((www|ftp)\\.[\\w\\x80-\\xff\\#$%&~/.\\-;:=,?@\\[\\]+]+)",
        engine: "PHP PCRE2",
        url: "https://github.com/WordPress/wordpress-develop/blob/3f5fdc537810c3b11f8084f3d35398edad5f8f35/src/wp-includes/formatting.php",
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
        index: 1458usize,
        id: "df441e15b0e7f482",
        pattern: "(?i)(\\s)(EQ|NE|GT|LT|GE|LE)(\\s)",
        engine: "Oniguruma (TextMate grammar)",
        url: "https://github.com/mvextensions/mvbasic/blob/eabc68942a32b6420b832145f2defdff4ed6dff9/Syntaxes/QM.tmLanguage.json",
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
        index: 3240usize,
        id: "9df80277de1bdeda",
        pattern: "(watchOS)[/ ](\\d+)\\.(\\d+)(?:\\.(\\d+)|)",
        engine: "UAParser regex (PCRE-compatible)",
        url: "https://github.com/ua-parser/uap-core/blob/73e7340c3ed8055051607b296bf46ead7aa5f19e/regexes.yaml",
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
        index: 3222usize,
        id: "f68c7d6a6fc68693",
        pattern: "(tvOS)[/ ](\\d+)\\.(\\d+)(?:\\.(\\d+)|)",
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
        index: 2015usize,
        id: "8daec62e122a9098",
        pattern: "(Linux)[ /](\\d+)\\.(\\d+)(?:\\.(\\d+)|).{0,100}gentoo",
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
        index: 1827usize,
        id: "812abdde39b167a4",
        pattern: "(Android)[ \\-/](\\d+)(?:\\.(\\d+)|)(?:[.\\-]([a-z0-9]+)|)",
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
        index: 1966usize,
        id: "77506459ac6b3c9d",
        pattern: "(HarmonyOS)[\\s;]+(\\d+|)\\.?(\\d+|)\\.?(\\d+|)",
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
        index: 1995usize,
        id: "d22f5fc8d00bdc4b",
        pattern: "(Java)[/ ]?\\d{1}\\.(\\d+)\\.(\\d+)[_-]*([a-zA-Z0-9]+|)",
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
        index: 2075usize,
        id: "9b244b0efac6647a",
        pattern: "(Opera Tablet).{0,200}Version/(\\d+)\\.(\\d+)(?:\\.(\\d+)|)",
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
        index: 1977usize,
        id: "e8db106b9b6b74d9",
        pattern: "(HipChat)/?(\\d+|)",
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
        index: 2072usize,
        id: "1a4e04a0ff0efc05",
        pattern: "(OpenVAS)(?:-VT)?(?:[ \\/](\\d+)(?:\\.(\\d+)|)(?:\\.(\\d+)|)|)",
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
        index: 3013usize,
        id: "17c74978458ebf83",
        pattern: "(baidubrowser)[/\\s](\\d+)(?:\\.(\\d+)|)(?:\\.(\\d+)|)",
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
        index: 2998usize,
        id: "831ff4f169b2141f",
        pattern: "(android)\\s(?:mobile\\/)(\\d+)(?:\\.(\\d+)(?:\\.(\\d+)|)|)",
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
        index: 2030usize,
        id: "d552d5c3ed166004",
        pattern: "(MozillaDeveloperPreview)/(\\d+)\\.(\\d+)([ab]\\d+[a-z]*|)",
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
        index: 1950usize,
        id: "c592367ae9e835ca",
        pattern: "(Firefox)/(\\d+)\\.(\\d+)([ab]\\d+[a-z]*|) \\(Swiftfox\\)",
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
        index: 2022usize,
        id: "fd3fe85e8fe56f12",
        pattern: "(MSIE) (\\d+)\\.(\\d+)([a-z]\\d|[a-z]|);.{0,200} MSIECrawler",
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
        index: 1958usize,
        id: "ed4835c894735eec",
        pattern: "(FxiOS)/(\\d+)\\.(\\d+)(\\.(\\d+)|)(\\.(\\d+)|)",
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
        index: 1953usize,
        id: "e2baf9a0e714b0d2",
        pattern: "(Firefox)/(\\d+)\\.(\\d+)(pre|[ab]\\d+[a-z]*|)",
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
        index: 2044usize,
        id: "1ad9822511168b49",
        pattern: "(Netscape6)/(\\d+)\\.(\\d+)\\.?([ab]?\\d+|)",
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
        index: 1854usize,
        id: "717ea61545c79128",
        pattern: "(BonEcho)/(\\d+)\\.(\\d+)\\.?([ab]?\\d+|)",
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
        index: 3167usize,
        id: "5d73fc99e6d86c42",
        pattern: "(philpodder)/(\\d+)\\.(\\d+)\\.?([^.\\s]+|)\\.?([^.\\s]+|)",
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
        index: 2204usize,
        id: "30bb00b625c6f47e",
        pattern: "(Tygron Platform) \\((\\d+)\\.(\\d+)\\.(\\d+(?:\\.\\d+| RC \\d+\\.\\d+))",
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
        index: 2124usize,
        id: "53f5b49cb4859a2b",
        pattern: "(RCM CardDAV plugin)/(\\d+)\\.(\\d+)\\.(\\d+(?:-dev|))",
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
        index: 1954usize,
        id: "9e5b735d67ad953e",
        pattern: "(Firefox)/(\\d+)\\.(\\d+)\\.(\\d+(?:pre|)) \\(Swiftfox\\)",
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
        index: 2231usize,
        id: "2855dfa721b69d83",
        pattern: "(VivoBrowser)\\/(\\d+)\\.(\\d+)\\.(\\d+)(?:\\.(\\d+)|)",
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
    fn setup_native_65362ef5eb4f542e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_65362EF5EB4F542E,
        GROUP_NAME,
        "count_pcre_d_m_month_65362ef5eb4f542e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_65362ef5eb4f542e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_65362ef5eb4f542e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_65362ef5eb4f542e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_65362ef5eb4f542e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_65362ef5eb4f542e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_65362ef5eb4f542e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_65362ef5eb4f542e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_65362ef5eb4f542e)]
    #[bench::space_run(args = (8usize), setup = setup_native_65362ef5eb4f542e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_65362ef5eb4f542e)]
    #[bench::alternating(args = (10usize), setup = setup_native_65362ef5eb4f542e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_65362ef5eb4f542e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_65362ef5eb4f542e)]
    fn native_65362ef5eb4f542e(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_65362ef5eb4f542e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_65362ef5eb4f542e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_65362EF5EB4F542E,
        GROUP_NAME,
        "count_rust_d_m_month_65362ef5eb4f542e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_65362ef5eb4f542e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_65362ef5eb4f542e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_65362ef5eb4f542e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_65362ef5eb4f542e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_65362ef5eb4f542e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_65362ef5eb4f542e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_65362ef5eb4f542e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_65362ef5eb4f542e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_65362ef5eb4f542e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_65362ef5eb4f542e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_65362ef5eb4f542e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_65362ef5eb4f542e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_65362ef5eb4f542e)]
    fn rust_65362ef5eb4f542e(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_65362ef5eb4f542e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_65362ef5eb4f542e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_65362EF5EB4F542E,
        GROUP_NAME,
        "count_rust_d_m_month_65362ef5eb4f542e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_65362ef5eb4f542e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_65362ef5eb4f542e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_65362ef5eb4f542e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_65362ef5eb4f542e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_65362ef5eb4f542e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_65362ef5eb4f542e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_65362ef5eb4f542e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_65362ef5eb4f542e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_65362ef5eb4f542e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_65362ef5eb4f542e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_65362ef5eb4f542e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_65362ef5eb4f542e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_65362ef5eb4f542e)]
    fn reference_65362ef5eb4f542e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_65362ef5eb4f542e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_8eb1a6e78cd2d7c8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_8EB1A6E78CD2D7C8,
        GROUP_NAME,
        "count_pcre_d_s_second_8eb1a6e78cd2d7c8"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_8eb1a6e78cd2d7c8)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_8eb1a6e78cd2d7c8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_8eb1a6e78cd2d7c8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_8eb1a6e78cd2d7c8)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_8eb1a6e78cd2d7c8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_8eb1a6e78cd2d7c8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_8eb1a6e78cd2d7c8)]
    #[bench::zero_run(args = (7usize), setup = setup_native_8eb1a6e78cd2d7c8)]
    #[bench::space_run(args = (8usize), setup = setup_native_8eb1a6e78cd2d7c8)]
    #[bench::newline_run(args = (9usize), setup = setup_native_8eb1a6e78cd2d7c8)]
    #[bench::alternating(args = (10usize), setup = setup_native_8eb1a6e78cd2d7c8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_8eb1a6e78cd2d7c8)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_8eb1a6e78cd2d7c8)]
    fn native_8eb1a6e78cd2d7c8(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_8eb1a6e78cd2d7c8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8eb1a6e78cd2d7c8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8EB1A6E78CD2D7C8,
        GROUP_NAME,
        "count_rust_d_s_second_8eb1a6e78cd2d7c8"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8eb1a6e78cd2d7c8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8eb1a6e78cd2d7c8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8eb1a6e78cd2d7c8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8eb1a6e78cd2d7c8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8eb1a6e78cd2d7c8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8eb1a6e78cd2d7c8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8eb1a6e78cd2d7c8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8eb1a6e78cd2d7c8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8eb1a6e78cd2d7c8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8eb1a6e78cd2d7c8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8eb1a6e78cd2d7c8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8eb1a6e78cd2d7c8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8eb1a6e78cd2d7c8)]
    fn rust_8eb1a6e78cd2d7c8(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8eb1a6e78cd2d7c8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8eb1a6e78cd2d7c8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8EB1A6E78CD2D7C8,
        GROUP_NAME,
        "count_rust_d_s_second_8eb1a6e78cd2d7c8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8eb1a6e78cd2d7c8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8eb1a6e78cd2d7c8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8eb1a6e78cd2d7c8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8eb1a6e78cd2d7c8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8eb1a6e78cd2d7c8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8eb1a6e78cd2d7c8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8eb1a6e78cd2d7c8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8eb1a6e78cd2d7c8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8eb1a6e78cd2d7c8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8eb1a6e78cd2d7c8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8eb1a6e78cd2d7c8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8eb1a6e78cd2d7c8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8eb1a6e78cd2d7c8)]
    fn reference_8eb1a6e78cd2d7c8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8eb1a6e78cd2d7c8"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b70cbf40eb60916c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B70CBF40EB60916C,
        GROUP_NAME,
        "count_pcre_d_w_week_b70cbf40eb60916c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b70cbf40eb60916c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b70cbf40eb60916c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b70cbf40eb60916c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b70cbf40eb60916c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b70cbf40eb60916c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b70cbf40eb60916c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b70cbf40eb60916c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b70cbf40eb60916c)]
    #[bench::space_run(args = (8usize), setup = setup_native_b70cbf40eb60916c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b70cbf40eb60916c)]
    #[bench::alternating(args = (10usize), setup = setup_native_b70cbf40eb60916c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b70cbf40eb60916c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b70cbf40eb60916c)]
    fn native_b70cbf40eb60916c(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b70cbf40eb60916c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b70cbf40eb60916c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B70CBF40EB60916C,
        GROUP_NAME,
        "count_rust_d_w_week_b70cbf40eb60916c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b70cbf40eb60916c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b70cbf40eb60916c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b70cbf40eb60916c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b70cbf40eb60916c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b70cbf40eb60916c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b70cbf40eb60916c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b70cbf40eb60916c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b70cbf40eb60916c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b70cbf40eb60916c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b70cbf40eb60916c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b70cbf40eb60916c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b70cbf40eb60916c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b70cbf40eb60916c)]
    fn rust_b70cbf40eb60916c(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b70cbf40eb60916c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b70cbf40eb60916c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B70CBF40EB60916C,
        GROUP_NAME,
        "count_rust_d_w_week_b70cbf40eb60916c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b70cbf40eb60916c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b70cbf40eb60916c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b70cbf40eb60916c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b70cbf40eb60916c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b70cbf40eb60916c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b70cbf40eb60916c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b70cbf40eb60916c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b70cbf40eb60916c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b70cbf40eb60916c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b70cbf40eb60916c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b70cbf40eb60916c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b70cbf40eb60916c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b70cbf40eb60916c)]
    fn reference_b70cbf40eb60916c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b70cbf40eb60916c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_db5563f3f765bb2d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_DB5563F3F765BB2D,
        GROUP_NAME,
        "count_pcre_d_h_hour_db5563f3f765bb2d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_db5563f3f765bb2d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_db5563f3f765bb2d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_db5563f3f765bb2d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_db5563f3f765bb2d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_db5563f3f765bb2d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_db5563f3f765bb2d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_db5563f3f765bb2d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_db5563f3f765bb2d)]
    #[bench::space_run(args = (8usize), setup = setup_native_db5563f3f765bb2d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_db5563f3f765bb2d)]
    #[bench::alternating(args = (10usize), setup = setup_native_db5563f3f765bb2d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_db5563f3f765bb2d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_db5563f3f765bb2d)]
    fn native_db5563f3f765bb2d(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_db5563f3f765bb2d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_db5563f3f765bb2d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_DB5563F3F765BB2D,
        GROUP_NAME,
        "count_rust_d_h_hour_db5563f3f765bb2d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_db5563f3f765bb2d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_db5563f3f765bb2d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_db5563f3f765bb2d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_db5563f3f765bb2d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_db5563f3f765bb2d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_db5563f3f765bb2d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_db5563f3f765bb2d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_db5563f3f765bb2d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_db5563f3f765bb2d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_db5563f3f765bb2d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_db5563f3f765bb2d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_db5563f3f765bb2d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_db5563f3f765bb2d)]
    fn rust_db5563f3f765bb2d(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_db5563f3f765bb2d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_db5563f3f765bb2d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DB5563F3F765BB2D,
        GROUP_NAME,
        "count_rust_d_h_hour_db5563f3f765bb2d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_db5563f3f765bb2d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_db5563f3f765bb2d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_db5563f3f765bb2d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_db5563f3f765bb2d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_db5563f3f765bb2d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_db5563f3f765bb2d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_db5563f3f765bb2d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_db5563f3f765bb2d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_db5563f3f765bb2d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_db5563f3f765bb2d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_db5563f3f765bb2d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_db5563f3f765bb2d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_db5563f3f765bb2d)]
    fn reference_db5563f3f765bb2d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_db5563f3f765bb2d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_06c0ae9057897030(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_06C0AE9057897030,
        GROUP_NAME,
        "count_pcre_0_9_2_0_06c0ae9057897030"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_06c0ae9057897030)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_06c0ae9057897030)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_06c0ae9057897030)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_06c0ae9057897030)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_06c0ae9057897030)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_06c0ae9057897030)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_06c0ae9057897030)]
    #[bench::zero_run(args = (7usize), setup = setup_native_06c0ae9057897030)]
    #[bench::space_run(args = (8usize), setup = setup_native_06c0ae9057897030)]
    #[bench::newline_run(args = (9usize), setup = setup_native_06c0ae9057897030)]
    #[bench::alternating(args = (10usize), setup = setup_native_06c0ae9057897030)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_06c0ae9057897030)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_06c0ae9057897030)]
    fn native_06c0ae9057897030(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_06c0ae9057897030"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_06c0ae9057897030(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_06C0AE9057897030,
        GROUP_NAME,
        "count_rust_0_9_2_0_06c0ae9057897030"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_06c0ae9057897030)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_06c0ae9057897030)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_06c0ae9057897030)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_06c0ae9057897030)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_06c0ae9057897030)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_06c0ae9057897030)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_06c0ae9057897030)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_06c0ae9057897030)]
    #[bench::space_run(args = (8usize), setup = setup_rust_06c0ae9057897030)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_06c0ae9057897030)]
    #[bench::alternating(args = (10usize), setup = setup_rust_06c0ae9057897030)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_06c0ae9057897030)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_06c0ae9057897030)]
    fn rust_06c0ae9057897030(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_06c0ae9057897030"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_06c0ae9057897030(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_06C0AE9057897030,
        GROUP_NAME,
        "count_rust_0_9_2_0_06c0ae9057897030"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_06c0ae9057897030)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_06c0ae9057897030)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_06c0ae9057897030)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_06c0ae9057897030)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_06c0ae9057897030)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_06c0ae9057897030)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_06c0ae9057897030)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_06c0ae9057897030)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_06c0ae9057897030)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_06c0ae9057897030)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_06c0ae9057897030)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_06c0ae9057897030)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_06c0ae9057897030)]
    fn reference_06c0ae9057897030(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_06c0ae9057897030"
        );
        std::hint::black_box(result)
    }
    fn setup_native_5d7dc2dcb2bd161c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_5D7DC2DCB2BD161C,
        GROUP_NAME,
        "count_pcre_space_limit_procedure_for_5d7dc2dcb2bd161c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_5d7dc2dcb2bd161c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_5d7dc2dcb2bd161c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_5d7dc2dcb2bd161c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_5d7dc2dcb2bd161c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_5d7dc2dcb2bd161c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_5d7dc2dcb2bd161c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_5d7dc2dcb2bd161c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_5d7dc2dcb2bd161c)]
    #[bench::space_run(args = (8usize), setup = setup_native_5d7dc2dcb2bd161c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_5d7dc2dcb2bd161c)]
    #[bench::alternating(args = (10usize), setup = setup_native_5d7dc2dcb2bd161c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_5d7dc2dcb2bd161c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_5d7dc2dcb2bd161c)]
    fn native_5d7dc2dcb2bd161c(input: support::Input) -> usize {
        let result = native_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_5d7dc2dcb2bd161c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5d7dc2dcb2bd161c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5D7DC2DCB2BD161C,
        GROUP_NAME,
        "count_rust_space_limit_procedure_for_5d7dc2dcb2bd161c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5d7dc2dcb2bd161c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5d7dc2dcb2bd161c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5d7dc2dcb2bd161c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5d7dc2dcb2bd161c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5d7dc2dcb2bd161c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5d7dc2dcb2bd161c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5d7dc2dcb2bd161c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5d7dc2dcb2bd161c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5d7dc2dcb2bd161c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5d7dc2dcb2bd161c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5d7dc2dcb2bd161c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5d7dc2dcb2bd161c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5d7dc2dcb2bd161c)]
    fn rust_5d7dc2dcb2bd161c(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5d7dc2dcb2bd161c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5d7dc2dcb2bd161c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5D7DC2DCB2BD161C,
        GROUP_NAME,
        "count_rust_space_limit_procedure_for_5d7dc2dcb2bd161c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5d7dc2dcb2bd161c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5d7dc2dcb2bd161c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5d7dc2dcb2bd161c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5d7dc2dcb2bd161c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5d7dc2dcb2bd161c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5d7dc2dcb2bd161c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5d7dc2dcb2bd161c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5d7dc2dcb2bd161c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5d7dc2dcb2bd161c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5d7dc2dcb2bd161c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5d7dc2dcb2bd161c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5d7dc2dcb2bd161c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5d7dc2dcb2bd161c)]
    fn reference_5d7dc2dcb2bd161c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5d7dc2dcb2bd161c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_9ca3ecadc9a69fe9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_9CA3ECADC9A69FE9,
        GROUP_NAME,
        "count_pcre_debug_info_notice_warning_9ca3ecadc9a69fe9"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_9ca3ecadc9a69fe9)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_9ca3ecadc9a69fe9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_9ca3ecadc9a69fe9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_9ca3ecadc9a69fe9)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_9ca3ecadc9a69fe9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_9ca3ecadc9a69fe9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_9ca3ecadc9a69fe9)]
    #[bench::zero_run(args = (7usize), setup = setup_native_9ca3ecadc9a69fe9)]
    #[bench::space_run(args = (8usize), setup = setup_native_9ca3ecadc9a69fe9)]
    #[bench::newline_run(args = (9usize), setup = setup_native_9ca3ecadc9a69fe9)]
    #[bench::alternating(args = (10usize), setup = setup_native_9ca3ecadc9a69fe9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_9ca3ecadc9a69fe9)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_9ca3ecadc9a69fe9)]
    fn native_9ca3ecadc9a69fe9(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_9ca3ecadc9a69fe9"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9ca3ecadc9a69fe9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9CA3ECADC9A69FE9,
        GROUP_NAME,
        "count_rust_debug_info_notice_warning_9ca3ecadc9a69fe9"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9ca3ecadc9a69fe9)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9ca3ecadc9a69fe9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9ca3ecadc9a69fe9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9ca3ecadc9a69fe9)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9ca3ecadc9a69fe9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9ca3ecadc9a69fe9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9ca3ecadc9a69fe9)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9ca3ecadc9a69fe9)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9ca3ecadc9a69fe9)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9ca3ecadc9a69fe9)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9ca3ecadc9a69fe9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9ca3ecadc9a69fe9)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9ca3ecadc9a69fe9)]
    fn rust_9ca3ecadc9a69fe9(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9ca3ecadc9a69fe9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9ca3ecadc9a69fe9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9CA3ECADC9A69FE9,
        GROUP_NAME,
        "count_rust_debug_info_notice_warning_9ca3ecadc9a69fe9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9ca3ecadc9a69fe9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9ca3ecadc9a69fe9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9ca3ecadc9a69fe9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9ca3ecadc9a69fe9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9ca3ecadc9a69fe9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9ca3ecadc9a69fe9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9ca3ecadc9a69fe9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9ca3ecadc9a69fe9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9ca3ecadc9a69fe9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9ca3ecadc9a69fe9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9ca3ecadc9a69fe9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9ca3ecadc9a69fe9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9ca3ecadc9a69fe9)]
    fn reference_9ca3ecadc9a69fe9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9ca3ecadc9a69fe9"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b72ecb50574ec703(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B72ECB50574EC703,
        GROUP_NAME,
        "count_pcre_s_www_ftp_w_b72ecb50574ec703"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b72ecb50574ec703)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b72ecb50574ec703)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b72ecb50574ec703)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b72ecb50574ec703)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b72ecb50574ec703)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b72ecb50574ec703)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b72ecb50574ec703)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b72ecb50574ec703)]
    #[bench::space_run(args = (8usize), setup = setup_native_b72ecb50574ec703)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b72ecb50574ec703)]
    #[bench::alternating(args = (10usize), setup = setup_native_b72ecb50574ec703)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b72ecb50574ec703)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b72ecb50574ec703)]
    fn native_b72ecb50574ec703(input: support::Input) -> usize {
        let result = native_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b72ecb50574ec703"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b72ecb50574ec703(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B72ECB50574EC703,
        GROUP_NAME,
        "count_rust_s_www_ftp_w_b72ecb50574ec703"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b72ecb50574ec703)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b72ecb50574ec703)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b72ecb50574ec703)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b72ecb50574ec703)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b72ecb50574ec703)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b72ecb50574ec703)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b72ecb50574ec703)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b72ecb50574ec703)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b72ecb50574ec703)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b72ecb50574ec703)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b72ecb50574ec703)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b72ecb50574ec703)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b72ecb50574ec703)]
    fn rust_b72ecb50574ec703(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b72ecb50574ec703"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b72ecb50574ec703(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B72ECB50574EC703,
        GROUP_NAME,
        "count_rust_s_www_ftp_w_b72ecb50574ec703"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b72ecb50574ec703)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b72ecb50574ec703)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b72ecb50574ec703)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b72ecb50574ec703)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b72ecb50574ec703)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b72ecb50574ec703)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b72ecb50574ec703)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b72ecb50574ec703)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b72ecb50574ec703)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b72ecb50574ec703)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b72ecb50574ec703)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b72ecb50574ec703)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b72ecb50574ec703)]
    fn reference_b72ecb50574ec703(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b72ecb50574ec703"
        );
        std::hint::black_box(result)
    }
    fn setup_native_df441e15b0e7f482(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_DF441E15B0E7F482,
        GROUP_NAME,
        "count_pcre_i_s_eq_ne_df441e15b0e7f482"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_df441e15b0e7f482)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_df441e15b0e7f482)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_df441e15b0e7f482)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_df441e15b0e7f482)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_df441e15b0e7f482)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_df441e15b0e7f482)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_df441e15b0e7f482)]
    #[bench::zero_run(args = (7usize), setup = setup_native_df441e15b0e7f482)]
    #[bench::space_run(args = (8usize), setup = setup_native_df441e15b0e7f482)]
    #[bench::newline_run(args = (9usize), setup = setup_native_df441e15b0e7f482)]
    #[bench::alternating(args = (10usize), setup = setup_native_df441e15b0e7f482)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_df441e15b0e7f482)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_df441e15b0e7f482)]
    fn native_df441e15b0e7f482(input: support::Input) -> usize {
        let result = native_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_df441e15b0e7f482"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_df441e15b0e7f482(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_DF441E15B0E7F482,
        GROUP_NAME,
        "count_rust_i_s_eq_ne_df441e15b0e7f482"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_df441e15b0e7f482)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_df441e15b0e7f482)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_df441e15b0e7f482)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_df441e15b0e7f482)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_df441e15b0e7f482)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_df441e15b0e7f482)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_df441e15b0e7f482)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_df441e15b0e7f482)]
    #[bench::space_run(args = (8usize), setup = setup_rust_df441e15b0e7f482)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_df441e15b0e7f482)]
    #[bench::alternating(args = (10usize), setup = setup_rust_df441e15b0e7f482)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_df441e15b0e7f482)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_df441e15b0e7f482)]
    fn rust_df441e15b0e7f482(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_df441e15b0e7f482"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_df441e15b0e7f482(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DF441E15B0E7F482,
        GROUP_NAME,
        "count_rust_i_s_eq_ne_df441e15b0e7f482"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_df441e15b0e7f482)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_df441e15b0e7f482)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_df441e15b0e7f482)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_df441e15b0e7f482)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_df441e15b0e7f482)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_df441e15b0e7f482)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_df441e15b0e7f482)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_df441e15b0e7f482)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_df441e15b0e7f482)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_df441e15b0e7f482)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_df441e15b0e7f482)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_df441e15b0e7f482)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_df441e15b0e7f482)]
    fn reference_df441e15b0e7f482(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_df441e15b0e7f482"
        );
        std::hint::black_box(result)
    }
    fn setup_native_9df80277de1bdeda(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_9DF80277DE1BDEDA,
        GROUP_NAME,
        "count_pcre_watchos_d_d_d_9df80277de1bdeda"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_9df80277de1bdeda)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_9df80277de1bdeda)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_9df80277de1bdeda)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_9df80277de1bdeda)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_9df80277de1bdeda)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_9df80277de1bdeda)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_9df80277de1bdeda)]
    #[bench::zero_run(args = (7usize), setup = setup_native_9df80277de1bdeda)]
    #[bench::space_run(args = (8usize), setup = setup_native_9df80277de1bdeda)]
    #[bench::newline_run(args = (9usize), setup = setup_native_9df80277de1bdeda)]
    #[bench::alternating(args = (10usize), setup = setup_native_9df80277de1bdeda)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_9df80277de1bdeda)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_9df80277de1bdeda)]
    fn native_9df80277de1bdeda(input: support::Input) -> usize {
        let result = native_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_9df80277de1bdeda"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9df80277de1bdeda(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9DF80277DE1BDEDA,
        GROUP_NAME,
        "count_rust_watchos_d_d_d_9df80277de1bdeda"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9df80277de1bdeda)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9df80277de1bdeda)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9df80277de1bdeda)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9df80277de1bdeda)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9df80277de1bdeda)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9df80277de1bdeda)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9df80277de1bdeda)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9df80277de1bdeda)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9df80277de1bdeda)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9df80277de1bdeda)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9df80277de1bdeda)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9df80277de1bdeda)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9df80277de1bdeda)]
    fn rust_9df80277de1bdeda(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9df80277de1bdeda"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9df80277de1bdeda(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9DF80277DE1BDEDA,
        GROUP_NAME,
        "count_rust_watchos_d_d_d_9df80277de1bdeda"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9df80277de1bdeda)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9df80277de1bdeda)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9df80277de1bdeda)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9df80277de1bdeda)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9df80277de1bdeda)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9df80277de1bdeda)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9df80277de1bdeda)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9df80277de1bdeda)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9df80277de1bdeda)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9df80277de1bdeda)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9df80277de1bdeda)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9df80277de1bdeda)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9df80277de1bdeda)]
    fn reference_9df80277de1bdeda(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9df80277de1bdeda"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f68c7d6a6fc68693(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F68C7D6A6FC68693,
        GROUP_NAME,
        "count_pcre_tvos_d_d_d_f68c7d6a6fc68693"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f68c7d6a6fc68693)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f68c7d6a6fc68693)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f68c7d6a6fc68693)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f68c7d6a6fc68693)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f68c7d6a6fc68693)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f68c7d6a6fc68693)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f68c7d6a6fc68693)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f68c7d6a6fc68693)]
    #[bench::space_run(args = (8usize), setup = setup_native_f68c7d6a6fc68693)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f68c7d6a6fc68693)]
    #[bench::alternating(args = (10usize), setup = setup_native_f68c7d6a6fc68693)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f68c7d6a6fc68693)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f68c7d6a6fc68693)]
    fn native_f68c7d6a6fc68693(input: support::Input) -> usize {
        let result = native_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f68c7d6a6fc68693"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f68c7d6a6fc68693(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F68C7D6A6FC68693,
        GROUP_NAME,
        "count_rust_tvos_d_d_d_f68c7d6a6fc68693"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f68c7d6a6fc68693)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f68c7d6a6fc68693)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f68c7d6a6fc68693)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f68c7d6a6fc68693)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f68c7d6a6fc68693)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f68c7d6a6fc68693)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f68c7d6a6fc68693)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f68c7d6a6fc68693)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f68c7d6a6fc68693)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f68c7d6a6fc68693)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f68c7d6a6fc68693)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f68c7d6a6fc68693)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f68c7d6a6fc68693)]
    fn rust_f68c7d6a6fc68693(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f68c7d6a6fc68693"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f68c7d6a6fc68693(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F68C7D6A6FC68693,
        GROUP_NAME,
        "count_rust_tvos_d_d_d_f68c7d6a6fc68693"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f68c7d6a6fc68693)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f68c7d6a6fc68693)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f68c7d6a6fc68693)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f68c7d6a6fc68693)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f68c7d6a6fc68693)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f68c7d6a6fc68693)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f68c7d6a6fc68693)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f68c7d6a6fc68693)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f68c7d6a6fc68693)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f68c7d6a6fc68693)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f68c7d6a6fc68693)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f68c7d6a6fc68693)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f68c7d6a6fc68693)]
    fn reference_f68c7d6a6fc68693(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f68c7d6a6fc68693"
        );
        std::hint::black_box(result)
    }
    fn setup_native_8daec62e122a9098(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_8DAEC62E122A9098,
        GROUP_NAME,
        "count_pcre_linux_d_d_d_8daec62e122a9098"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_8daec62e122a9098)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_8daec62e122a9098)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_8daec62e122a9098)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_8daec62e122a9098)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_8daec62e122a9098)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_8daec62e122a9098)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_8daec62e122a9098)]
    #[bench::zero_run(args = (7usize), setup = setup_native_8daec62e122a9098)]
    #[bench::space_run(args = (8usize), setup = setup_native_8daec62e122a9098)]
    #[bench::newline_run(args = (9usize), setup = setup_native_8daec62e122a9098)]
    #[bench::alternating(args = (10usize), setup = setup_native_8daec62e122a9098)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_8daec62e122a9098)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_8daec62e122a9098)]
    fn native_8daec62e122a9098(input: support::Input) -> usize {
        let result = native_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_8daec62e122a9098"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8daec62e122a9098(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8DAEC62E122A9098,
        GROUP_NAME,
        "count_rust_linux_d_d_d_8daec62e122a9098"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8daec62e122a9098)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8daec62e122a9098)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8daec62e122a9098)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8daec62e122a9098)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8daec62e122a9098)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8daec62e122a9098)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8daec62e122a9098)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8daec62e122a9098)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8daec62e122a9098)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8daec62e122a9098)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8daec62e122a9098)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8daec62e122a9098)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8daec62e122a9098)]
    fn rust_8daec62e122a9098(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8daec62e122a9098"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8daec62e122a9098(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8DAEC62E122A9098,
        GROUP_NAME,
        "count_rust_linux_d_d_d_8daec62e122a9098"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8daec62e122a9098)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8daec62e122a9098)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8daec62e122a9098)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8daec62e122a9098)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8daec62e122a9098)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8daec62e122a9098)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8daec62e122a9098)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8daec62e122a9098)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8daec62e122a9098)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8daec62e122a9098)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8daec62e122a9098)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8daec62e122a9098)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8daec62e122a9098)]
    fn reference_8daec62e122a9098(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8daec62e122a9098"
        );
        std::hint::black_box(result)
    }
    fn setup_native_812abdde39b167a4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_812ABDDE39B167A4,
        GROUP_NAME,
        "count_pcre_android_d_d_a_812abdde39b167a4"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_812abdde39b167a4)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_812abdde39b167a4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_812abdde39b167a4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_812abdde39b167a4)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_812abdde39b167a4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_812abdde39b167a4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_812abdde39b167a4)]
    #[bench::zero_run(args = (7usize), setup = setup_native_812abdde39b167a4)]
    #[bench::space_run(args = (8usize), setup = setup_native_812abdde39b167a4)]
    #[bench::newline_run(args = (9usize), setup = setup_native_812abdde39b167a4)]
    #[bench::alternating(args = (10usize), setup = setup_native_812abdde39b167a4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_812abdde39b167a4)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_812abdde39b167a4)]
    fn native_812abdde39b167a4(input: support::Input) -> usize {
        let result = native_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_812abdde39b167a4"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_812abdde39b167a4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_812ABDDE39B167A4,
        GROUP_NAME,
        "count_rust_android_d_d_a_812abdde39b167a4"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_812abdde39b167a4)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_812abdde39b167a4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_812abdde39b167a4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_812abdde39b167a4)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_812abdde39b167a4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_812abdde39b167a4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_812abdde39b167a4)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_812abdde39b167a4)]
    #[bench::space_run(args = (8usize), setup = setup_rust_812abdde39b167a4)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_812abdde39b167a4)]
    #[bench::alternating(args = (10usize), setup = setup_rust_812abdde39b167a4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_812abdde39b167a4)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_812abdde39b167a4)]
    fn rust_812abdde39b167a4(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_812abdde39b167a4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_812abdde39b167a4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_812ABDDE39B167A4,
        GROUP_NAME,
        "count_rust_android_d_d_a_812abdde39b167a4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_812abdde39b167a4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_812abdde39b167a4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_812abdde39b167a4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_812abdde39b167a4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_812abdde39b167a4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_812abdde39b167a4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_812abdde39b167a4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_812abdde39b167a4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_812abdde39b167a4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_812abdde39b167a4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_812abdde39b167a4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_812abdde39b167a4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_812abdde39b167a4)]
    fn reference_812abdde39b167a4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_812abdde39b167a4"
        );
        std::hint::black_box(result)
    }
    fn setup_native_77506459ac6b3c9d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_77506459AC6B3C9D,
        GROUP_NAME,
        "count_pcre_harmonyos_s_d_d_77506459ac6b3c9d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_77506459ac6b3c9d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_77506459ac6b3c9d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_77506459ac6b3c9d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_77506459ac6b3c9d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_77506459ac6b3c9d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_77506459ac6b3c9d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_77506459ac6b3c9d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_77506459ac6b3c9d)]
    #[bench::space_run(args = (8usize), setup = setup_native_77506459ac6b3c9d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_77506459ac6b3c9d)]
    #[bench::alternating(args = (10usize), setup = setup_native_77506459ac6b3c9d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_77506459ac6b3c9d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_77506459ac6b3c9d)]
    fn native_77506459ac6b3c9d(input: support::Input) -> usize {
        let result = native_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_77506459ac6b3c9d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_77506459ac6b3c9d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_77506459AC6B3C9D,
        GROUP_NAME,
        "count_rust_harmonyos_s_d_d_77506459ac6b3c9d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_77506459ac6b3c9d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_77506459ac6b3c9d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_77506459ac6b3c9d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_77506459ac6b3c9d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_77506459ac6b3c9d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_77506459ac6b3c9d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_77506459ac6b3c9d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_77506459ac6b3c9d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_77506459ac6b3c9d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_77506459ac6b3c9d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_77506459ac6b3c9d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_77506459ac6b3c9d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_77506459ac6b3c9d)]
    fn rust_77506459ac6b3c9d(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_77506459ac6b3c9d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_77506459ac6b3c9d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_77506459AC6B3C9D,
        GROUP_NAME,
        "count_rust_harmonyos_s_d_d_77506459ac6b3c9d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_77506459ac6b3c9d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_77506459ac6b3c9d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_77506459ac6b3c9d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_77506459ac6b3c9d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_77506459ac6b3c9d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_77506459ac6b3c9d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_77506459ac6b3c9d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_77506459ac6b3c9d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_77506459ac6b3c9d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_77506459ac6b3c9d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_77506459ac6b3c9d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_77506459ac6b3c9d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_77506459ac6b3c9d)]
    fn reference_77506459ac6b3c9d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_77506459ac6b3c9d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d22f5fc8d00bdc4b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D22F5FC8D00BDC4B,
        GROUP_NAME,
        "count_pcre_java_d_1_d_d22f5fc8d00bdc4b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d22f5fc8d00bdc4b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d22f5fc8d00bdc4b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d22f5fc8d00bdc4b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d22f5fc8d00bdc4b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d22f5fc8d00bdc4b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d22f5fc8d00bdc4b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d22f5fc8d00bdc4b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d22f5fc8d00bdc4b)]
    #[bench::space_run(args = (8usize), setup = setup_native_d22f5fc8d00bdc4b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d22f5fc8d00bdc4b)]
    #[bench::alternating(args = (10usize), setup = setup_native_d22f5fc8d00bdc4b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d22f5fc8d00bdc4b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d22f5fc8d00bdc4b)]
    fn native_d22f5fc8d00bdc4b(input: support::Input) -> usize {
        let result = native_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d22f5fc8d00bdc4b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d22f5fc8d00bdc4b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D22F5FC8D00BDC4B,
        GROUP_NAME,
        "count_rust_java_d_1_d_d22f5fc8d00bdc4b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d22f5fc8d00bdc4b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d22f5fc8d00bdc4b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d22f5fc8d00bdc4b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d22f5fc8d00bdc4b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d22f5fc8d00bdc4b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d22f5fc8d00bdc4b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d22f5fc8d00bdc4b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d22f5fc8d00bdc4b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d22f5fc8d00bdc4b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d22f5fc8d00bdc4b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d22f5fc8d00bdc4b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d22f5fc8d00bdc4b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d22f5fc8d00bdc4b)]
    fn rust_d22f5fc8d00bdc4b(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d22f5fc8d00bdc4b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d22f5fc8d00bdc4b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D22F5FC8D00BDC4B,
        GROUP_NAME,
        "count_rust_java_d_1_d_d22f5fc8d00bdc4b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d22f5fc8d00bdc4b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d22f5fc8d00bdc4b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d22f5fc8d00bdc4b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d22f5fc8d00bdc4b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d22f5fc8d00bdc4b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d22f5fc8d00bdc4b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d22f5fc8d00bdc4b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d22f5fc8d00bdc4b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d22f5fc8d00bdc4b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d22f5fc8d00bdc4b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d22f5fc8d00bdc4b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d22f5fc8d00bdc4b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d22f5fc8d00bdc4b)]
    fn reference_d22f5fc8d00bdc4b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d22f5fc8d00bdc4b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_9b244b0efac6647a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_9B244B0EFAC6647A,
        GROUP_NAME,
        "count_pcre_opera_tablet_0_200_9b244b0efac6647a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_9b244b0efac6647a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_9b244b0efac6647a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_9b244b0efac6647a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_9b244b0efac6647a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_9b244b0efac6647a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_9b244b0efac6647a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_9b244b0efac6647a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_9b244b0efac6647a)]
    #[bench::space_run(args = (8usize), setup = setup_native_9b244b0efac6647a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_9b244b0efac6647a)]
    #[bench::alternating(args = (10usize), setup = setup_native_9b244b0efac6647a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_9b244b0efac6647a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_9b244b0efac6647a)]
    fn native_9b244b0efac6647a(input: support::Input) -> usize {
        let result = native_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_9b244b0efac6647a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9b244b0efac6647a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9B244B0EFAC6647A,
        GROUP_NAME,
        "count_rust_opera_tablet_0_200_9b244b0efac6647a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9b244b0efac6647a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9b244b0efac6647a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9b244b0efac6647a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9b244b0efac6647a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9b244b0efac6647a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9b244b0efac6647a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9b244b0efac6647a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9b244b0efac6647a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9b244b0efac6647a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9b244b0efac6647a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9b244b0efac6647a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9b244b0efac6647a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9b244b0efac6647a)]
    fn rust_9b244b0efac6647a(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9b244b0efac6647a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9b244b0efac6647a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9B244B0EFAC6647A,
        GROUP_NAME,
        "count_rust_opera_tablet_0_200_9b244b0efac6647a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9b244b0efac6647a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9b244b0efac6647a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9b244b0efac6647a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9b244b0efac6647a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9b244b0efac6647a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9b244b0efac6647a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9b244b0efac6647a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9b244b0efac6647a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9b244b0efac6647a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9b244b0efac6647a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9b244b0efac6647a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9b244b0efac6647a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9b244b0efac6647a)]
    fn reference_9b244b0efac6647a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9b244b0efac6647a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e8db106b9b6b74d9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E8DB106B9B6B74D9,
        GROUP_NAME,
        "count_pcre_hipchat_d_e8db106b9b6b74d9"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e8db106b9b6b74d9)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e8db106b9b6b74d9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e8db106b9b6b74d9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e8db106b9b6b74d9)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e8db106b9b6b74d9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e8db106b9b6b74d9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e8db106b9b6b74d9)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e8db106b9b6b74d9)]
    #[bench::space_run(args = (8usize), setup = setup_native_e8db106b9b6b74d9)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e8db106b9b6b74d9)]
    #[bench::alternating(args = (10usize), setup = setup_native_e8db106b9b6b74d9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e8db106b9b6b74d9)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e8db106b9b6b74d9)]
    fn native_e8db106b9b6b74d9(input: support::Input) -> usize {
        let result = native_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e8db106b9b6b74d9"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e8db106b9b6b74d9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E8DB106B9B6B74D9,
        GROUP_NAME,
        "count_rust_hipchat_d_e8db106b9b6b74d9"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e8db106b9b6b74d9)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e8db106b9b6b74d9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e8db106b9b6b74d9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e8db106b9b6b74d9)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e8db106b9b6b74d9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e8db106b9b6b74d9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e8db106b9b6b74d9)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e8db106b9b6b74d9)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e8db106b9b6b74d9)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e8db106b9b6b74d9)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e8db106b9b6b74d9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e8db106b9b6b74d9)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e8db106b9b6b74d9)]
    fn rust_e8db106b9b6b74d9(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e8db106b9b6b74d9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e8db106b9b6b74d9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E8DB106B9B6B74D9,
        GROUP_NAME,
        "count_rust_hipchat_d_e8db106b9b6b74d9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e8db106b9b6b74d9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e8db106b9b6b74d9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e8db106b9b6b74d9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e8db106b9b6b74d9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e8db106b9b6b74d9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e8db106b9b6b74d9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e8db106b9b6b74d9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e8db106b9b6b74d9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e8db106b9b6b74d9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e8db106b9b6b74d9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e8db106b9b6b74d9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e8db106b9b6b74d9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e8db106b9b6b74d9)]
    fn reference_e8db106b9b6b74d9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e8db106b9b6b74d9"
        );
        std::hint::black_box(result)
    }
    fn setup_native_1a4e04a0ff0efc05(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_1A4E04A0FF0EFC05,
        GROUP_NAME,
        "count_pcre_openvas_vt_d_d_1a4e04a0ff0efc05"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_1a4e04a0ff0efc05)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_1a4e04a0ff0efc05)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_1a4e04a0ff0efc05)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_1a4e04a0ff0efc05)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_1a4e04a0ff0efc05)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_1a4e04a0ff0efc05)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_1a4e04a0ff0efc05)]
    #[bench::zero_run(args = (7usize), setup = setup_native_1a4e04a0ff0efc05)]
    #[bench::space_run(args = (8usize), setup = setup_native_1a4e04a0ff0efc05)]
    #[bench::newline_run(args = (9usize), setup = setup_native_1a4e04a0ff0efc05)]
    #[bench::alternating(args = (10usize), setup = setup_native_1a4e04a0ff0efc05)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_1a4e04a0ff0efc05)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_1a4e04a0ff0efc05)]
    fn native_1a4e04a0ff0efc05(input: support::Input) -> usize {
        let result = native_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_1a4e04a0ff0efc05"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1a4e04a0ff0efc05(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1A4E04A0FF0EFC05,
        GROUP_NAME,
        "count_rust_openvas_vt_d_d_1a4e04a0ff0efc05"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1a4e04a0ff0efc05)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1a4e04a0ff0efc05)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1a4e04a0ff0efc05)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1a4e04a0ff0efc05)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1a4e04a0ff0efc05)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1a4e04a0ff0efc05)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1a4e04a0ff0efc05)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1a4e04a0ff0efc05)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1a4e04a0ff0efc05)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1a4e04a0ff0efc05)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1a4e04a0ff0efc05)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1a4e04a0ff0efc05)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1a4e04a0ff0efc05)]
    fn rust_1a4e04a0ff0efc05(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1a4e04a0ff0efc05"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1a4e04a0ff0efc05(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1A4E04A0FF0EFC05,
        GROUP_NAME,
        "count_rust_openvas_vt_d_d_1a4e04a0ff0efc05"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1a4e04a0ff0efc05)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1a4e04a0ff0efc05)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1a4e04a0ff0efc05)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1a4e04a0ff0efc05)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1a4e04a0ff0efc05)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1a4e04a0ff0efc05)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1a4e04a0ff0efc05)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1a4e04a0ff0efc05)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1a4e04a0ff0efc05)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1a4e04a0ff0efc05)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1a4e04a0ff0efc05)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1a4e04a0ff0efc05)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1a4e04a0ff0efc05)]
    fn reference_1a4e04a0ff0efc05(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1a4e04a0ff0efc05"
        );
        std::hint::black_box(result)
    }
    fn setup_native_17c74978458ebf83(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_17C74978458EBF83,
        GROUP_NAME,
        "count_pcre_baidubrowser_s_d_d_17c74978458ebf83"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_17c74978458ebf83)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_17c74978458ebf83)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_17c74978458ebf83)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_17c74978458ebf83)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_17c74978458ebf83)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_17c74978458ebf83)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_17c74978458ebf83)]
    #[bench::zero_run(args = (7usize), setup = setup_native_17c74978458ebf83)]
    #[bench::space_run(args = (8usize), setup = setup_native_17c74978458ebf83)]
    #[bench::newline_run(args = (9usize), setup = setup_native_17c74978458ebf83)]
    #[bench::alternating(args = (10usize), setup = setup_native_17c74978458ebf83)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_17c74978458ebf83)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_17c74978458ebf83)]
    fn native_17c74978458ebf83(input: support::Input) -> usize {
        let result = native_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_17c74978458ebf83"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_17c74978458ebf83(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_17C74978458EBF83,
        GROUP_NAME,
        "count_rust_baidubrowser_s_d_d_17c74978458ebf83"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_17c74978458ebf83)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_17c74978458ebf83)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_17c74978458ebf83)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_17c74978458ebf83)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_17c74978458ebf83)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_17c74978458ebf83)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_17c74978458ebf83)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_17c74978458ebf83)]
    #[bench::space_run(args = (8usize), setup = setup_rust_17c74978458ebf83)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_17c74978458ebf83)]
    #[bench::alternating(args = (10usize), setup = setup_rust_17c74978458ebf83)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_17c74978458ebf83)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_17c74978458ebf83)]
    fn rust_17c74978458ebf83(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_17c74978458ebf83"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_17c74978458ebf83(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_17C74978458EBF83,
        GROUP_NAME,
        "count_rust_baidubrowser_s_d_d_17c74978458ebf83"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_17c74978458ebf83)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_17c74978458ebf83)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_17c74978458ebf83)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_17c74978458ebf83)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_17c74978458ebf83)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_17c74978458ebf83)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_17c74978458ebf83)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_17c74978458ebf83)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_17c74978458ebf83)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_17c74978458ebf83)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_17c74978458ebf83)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_17c74978458ebf83)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_17c74978458ebf83)]
    fn reference_17c74978458ebf83(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_17c74978458ebf83"
        );
        std::hint::black_box(result)
    }
    fn setup_native_831ff4f169b2141f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_831FF4F169B2141F,
        GROUP_NAME,
        "count_pcre_android_s_mobile_d_831ff4f169b2141f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_831ff4f169b2141f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_831ff4f169b2141f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_831ff4f169b2141f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_831ff4f169b2141f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_831ff4f169b2141f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_831ff4f169b2141f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_831ff4f169b2141f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_831ff4f169b2141f)]
    #[bench::space_run(args = (8usize), setup = setup_native_831ff4f169b2141f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_831ff4f169b2141f)]
    #[bench::alternating(args = (10usize), setup = setup_native_831ff4f169b2141f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_831ff4f169b2141f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_831ff4f169b2141f)]
    fn native_831ff4f169b2141f(input: support::Input) -> usize {
        let result = native_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_831ff4f169b2141f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_831ff4f169b2141f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_831FF4F169B2141F,
        GROUP_NAME,
        "count_rust_android_s_mobile_d_831ff4f169b2141f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_831ff4f169b2141f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_831ff4f169b2141f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_831ff4f169b2141f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_831ff4f169b2141f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_831ff4f169b2141f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_831ff4f169b2141f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_831ff4f169b2141f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_831ff4f169b2141f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_831ff4f169b2141f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_831ff4f169b2141f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_831ff4f169b2141f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_831ff4f169b2141f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_831ff4f169b2141f)]
    fn rust_831ff4f169b2141f(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_831ff4f169b2141f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_831ff4f169b2141f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_831FF4F169B2141F,
        GROUP_NAME,
        "count_rust_android_s_mobile_d_831ff4f169b2141f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_831ff4f169b2141f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_831ff4f169b2141f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_831ff4f169b2141f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_831ff4f169b2141f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_831ff4f169b2141f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_831ff4f169b2141f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_831ff4f169b2141f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_831ff4f169b2141f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_831ff4f169b2141f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_831ff4f169b2141f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_831ff4f169b2141f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_831ff4f169b2141f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_831ff4f169b2141f)]
    fn reference_831ff4f169b2141f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_831ff4f169b2141f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d552d5c3ed166004(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D552D5C3ED166004,
        GROUP_NAME,
        "count_pcre_mozilladeveloperpreview_d_d_d552d5c3ed166004"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d552d5c3ed166004)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d552d5c3ed166004)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d552d5c3ed166004)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d552d5c3ed166004)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d552d5c3ed166004)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d552d5c3ed166004)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d552d5c3ed166004)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d552d5c3ed166004)]
    #[bench::space_run(args = (8usize), setup = setup_native_d552d5c3ed166004)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d552d5c3ed166004)]
    #[bench::alternating(args = (10usize), setup = setup_native_d552d5c3ed166004)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d552d5c3ed166004)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d552d5c3ed166004)]
    fn native_d552d5c3ed166004(input: support::Input) -> usize {
        let result = native_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d552d5c3ed166004"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d552d5c3ed166004(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D552D5C3ED166004,
        GROUP_NAME,
        "count_rust_mozilladeveloperpreview_d_d_d552d5c3ed166004"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d552d5c3ed166004)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d552d5c3ed166004)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d552d5c3ed166004)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d552d5c3ed166004)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d552d5c3ed166004)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d552d5c3ed166004)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d552d5c3ed166004)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d552d5c3ed166004)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d552d5c3ed166004)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d552d5c3ed166004)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d552d5c3ed166004)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d552d5c3ed166004)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d552d5c3ed166004)]
    fn rust_d552d5c3ed166004(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d552d5c3ed166004"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d552d5c3ed166004(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D552D5C3ED166004,
        GROUP_NAME,
        "count_rust_mozilladeveloperpreview_d_d_d552d5c3ed166004"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d552d5c3ed166004)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d552d5c3ed166004)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d552d5c3ed166004)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d552d5c3ed166004)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d552d5c3ed166004)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d552d5c3ed166004)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d552d5c3ed166004)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d552d5c3ed166004)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d552d5c3ed166004)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d552d5c3ed166004)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d552d5c3ed166004)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d552d5c3ed166004)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d552d5c3ed166004)]
    fn reference_d552d5c3ed166004(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d552d5c3ed166004"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c592367ae9e835ca(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_C592367AE9E835CA,
        GROUP_NAME,
        "count_pcre_firefox_d_d_ab_c592367ae9e835ca"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_c592367ae9e835ca)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c592367ae9e835ca)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c592367ae9e835ca)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c592367ae9e835ca)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c592367ae9e835ca)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c592367ae9e835ca)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c592367ae9e835ca)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c592367ae9e835ca)]
    #[bench::space_run(args = (8usize), setup = setup_native_c592367ae9e835ca)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c592367ae9e835ca)]
    #[bench::alternating(args = (10usize), setup = setup_native_c592367ae9e835ca)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c592367ae9e835ca)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c592367ae9e835ca)]
    fn native_c592367ae9e835ca(input: support::Input) -> usize {
        let result = native_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c592367ae9e835ca"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c592367ae9e835ca(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C592367AE9E835CA,
        GROUP_NAME,
        "count_rust_firefox_d_d_ab_c592367ae9e835ca"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c592367ae9e835ca)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c592367ae9e835ca)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c592367ae9e835ca)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c592367ae9e835ca)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c592367ae9e835ca)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c592367ae9e835ca)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c592367ae9e835ca)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c592367ae9e835ca)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c592367ae9e835ca)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c592367ae9e835ca)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c592367ae9e835ca)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c592367ae9e835ca)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c592367ae9e835ca)]
    fn rust_c592367ae9e835ca(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c592367ae9e835ca"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c592367ae9e835ca(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C592367AE9E835CA,
        GROUP_NAME,
        "count_rust_firefox_d_d_ab_c592367ae9e835ca"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c592367ae9e835ca)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c592367ae9e835ca)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c592367ae9e835ca)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c592367ae9e835ca)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c592367ae9e835ca)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c592367ae9e835ca)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c592367ae9e835ca)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c592367ae9e835ca)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c592367ae9e835ca)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c592367ae9e835ca)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c592367ae9e835ca)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c592367ae9e835ca)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c592367ae9e835ca)]
    fn reference_c592367ae9e835ca(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c592367ae9e835ca"
        );
        std::hint::black_box(result)
    }
    fn setup_native_fd3fe85e8fe56f12(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_FD3FE85E8FE56F12,
        GROUP_NAME,
        "count_pcre_msie_d_d_a_fd3fe85e8fe56f12"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_fd3fe85e8fe56f12)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_fd3fe85e8fe56f12)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_fd3fe85e8fe56f12)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_fd3fe85e8fe56f12)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_fd3fe85e8fe56f12)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_fd3fe85e8fe56f12)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_fd3fe85e8fe56f12)]
    #[bench::zero_run(args = (7usize), setup = setup_native_fd3fe85e8fe56f12)]
    #[bench::space_run(args = (8usize), setup = setup_native_fd3fe85e8fe56f12)]
    #[bench::newline_run(args = (9usize), setup = setup_native_fd3fe85e8fe56f12)]
    #[bench::alternating(args = (10usize), setup = setup_native_fd3fe85e8fe56f12)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_fd3fe85e8fe56f12)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_fd3fe85e8fe56f12)]
    fn native_fd3fe85e8fe56f12(input: support::Input) -> usize {
        let result = native_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_fd3fe85e8fe56f12"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_fd3fe85e8fe56f12(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_FD3FE85E8FE56F12,
        GROUP_NAME,
        "count_rust_msie_d_d_a_fd3fe85e8fe56f12"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_fd3fe85e8fe56f12)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_fd3fe85e8fe56f12)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_fd3fe85e8fe56f12)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_fd3fe85e8fe56f12)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_fd3fe85e8fe56f12)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_fd3fe85e8fe56f12)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_fd3fe85e8fe56f12)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_fd3fe85e8fe56f12)]
    #[bench::space_run(args = (8usize), setup = setup_rust_fd3fe85e8fe56f12)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_fd3fe85e8fe56f12)]
    #[bench::alternating(args = (10usize), setup = setup_rust_fd3fe85e8fe56f12)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_fd3fe85e8fe56f12)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_fd3fe85e8fe56f12)]
    fn rust_fd3fe85e8fe56f12(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_fd3fe85e8fe56f12"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_fd3fe85e8fe56f12(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FD3FE85E8FE56F12,
        GROUP_NAME,
        "count_rust_msie_d_d_a_fd3fe85e8fe56f12"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_fd3fe85e8fe56f12)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_fd3fe85e8fe56f12)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_fd3fe85e8fe56f12)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_fd3fe85e8fe56f12)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_fd3fe85e8fe56f12)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_fd3fe85e8fe56f12)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_fd3fe85e8fe56f12)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_fd3fe85e8fe56f12)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_fd3fe85e8fe56f12)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_fd3fe85e8fe56f12)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_fd3fe85e8fe56f12)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_fd3fe85e8fe56f12)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_fd3fe85e8fe56f12)]
    fn reference_fd3fe85e8fe56f12(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_fd3fe85e8fe56f12"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ed4835c894735eec(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_ED4835C894735EEC,
        GROUP_NAME,
        "count_pcre_fxios_d_d_d_ed4835c894735eec"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ed4835c894735eec)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ed4835c894735eec)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ed4835c894735eec)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ed4835c894735eec)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ed4835c894735eec)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ed4835c894735eec)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ed4835c894735eec)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ed4835c894735eec)]
    #[bench::space_run(args = (8usize), setup = setup_native_ed4835c894735eec)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ed4835c894735eec)]
    #[bench::alternating(args = (10usize), setup = setup_native_ed4835c894735eec)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ed4835c894735eec)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ed4835c894735eec)]
    fn native_ed4835c894735eec(input: support::Input) -> usize {
        let result = native_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ed4835c894735eec"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ed4835c894735eec(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_ED4835C894735EEC,
        GROUP_NAME,
        "count_rust_fxios_d_d_d_ed4835c894735eec"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ed4835c894735eec)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ed4835c894735eec)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ed4835c894735eec)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ed4835c894735eec)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ed4835c894735eec)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ed4835c894735eec)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ed4835c894735eec)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ed4835c894735eec)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ed4835c894735eec)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ed4835c894735eec)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ed4835c894735eec)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ed4835c894735eec)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ed4835c894735eec)]
    fn rust_ed4835c894735eec(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ed4835c894735eec"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ed4835c894735eec(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_ED4835C894735EEC,
        GROUP_NAME,
        "count_rust_fxios_d_d_d_ed4835c894735eec"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ed4835c894735eec)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ed4835c894735eec)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ed4835c894735eec)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ed4835c894735eec)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ed4835c894735eec)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ed4835c894735eec)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ed4835c894735eec)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ed4835c894735eec)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ed4835c894735eec)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ed4835c894735eec)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ed4835c894735eec)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ed4835c894735eec)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ed4835c894735eec)]
    fn reference_ed4835c894735eec(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ed4835c894735eec"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e2baf9a0e714b0d2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E2BAF9A0E714B0D2,
        GROUP_NAME,
        "count_pcre_firefox_d_d_pre_e2baf9a0e714b0d2"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e2baf9a0e714b0d2)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e2baf9a0e714b0d2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e2baf9a0e714b0d2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e2baf9a0e714b0d2)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e2baf9a0e714b0d2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e2baf9a0e714b0d2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e2baf9a0e714b0d2)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e2baf9a0e714b0d2)]
    #[bench::space_run(args = (8usize), setup = setup_native_e2baf9a0e714b0d2)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e2baf9a0e714b0d2)]
    #[bench::alternating(args = (10usize), setup = setup_native_e2baf9a0e714b0d2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e2baf9a0e714b0d2)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e2baf9a0e714b0d2)]
    fn native_e2baf9a0e714b0d2(input: support::Input) -> usize {
        let result = native_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e2baf9a0e714b0d2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e2baf9a0e714b0d2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E2BAF9A0E714B0D2,
        GROUP_NAME,
        "count_rust_firefox_d_d_pre_e2baf9a0e714b0d2"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e2baf9a0e714b0d2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e2baf9a0e714b0d2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e2baf9a0e714b0d2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e2baf9a0e714b0d2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e2baf9a0e714b0d2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e2baf9a0e714b0d2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e2baf9a0e714b0d2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e2baf9a0e714b0d2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e2baf9a0e714b0d2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e2baf9a0e714b0d2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e2baf9a0e714b0d2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e2baf9a0e714b0d2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e2baf9a0e714b0d2)]
    fn rust_e2baf9a0e714b0d2(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e2baf9a0e714b0d2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e2baf9a0e714b0d2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E2BAF9A0E714B0D2,
        GROUP_NAME,
        "count_rust_firefox_d_d_pre_e2baf9a0e714b0d2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e2baf9a0e714b0d2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e2baf9a0e714b0d2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e2baf9a0e714b0d2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e2baf9a0e714b0d2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e2baf9a0e714b0d2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e2baf9a0e714b0d2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e2baf9a0e714b0d2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e2baf9a0e714b0d2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e2baf9a0e714b0d2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e2baf9a0e714b0d2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e2baf9a0e714b0d2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e2baf9a0e714b0d2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e2baf9a0e714b0d2)]
    fn reference_e2baf9a0e714b0d2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e2baf9a0e714b0d2"
        );
        std::hint::black_box(result)
    }
    fn setup_native_1ad9822511168b49(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_1AD9822511168B49,
        GROUP_NAME,
        "count_pcre_netscape6_d_d_ab_1ad9822511168b49"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_1ad9822511168b49)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_1ad9822511168b49)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_1ad9822511168b49)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_1ad9822511168b49)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_1ad9822511168b49)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_1ad9822511168b49)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_1ad9822511168b49)]
    #[bench::zero_run(args = (7usize), setup = setup_native_1ad9822511168b49)]
    #[bench::space_run(args = (8usize), setup = setup_native_1ad9822511168b49)]
    #[bench::newline_run(args = (9usize), setup = setup_native_1ad9822511168b49)]
    #[bench::alternating(args = (10usize), setup = setup_native_1ad9822511168b49)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_1ad9822511168b49)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_1ad9822511168b49)]
    fn native_1ad9822511168b49(input: support::Input) -> usize {
        let result = native_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_1ad9822511168b49"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1ad9822511168b49(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1AD9822511168B49,
        GROUP_NAME,
        "count_rust_netscape6_d_d_ab_1ad9822511168b49"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1ad9822511168b49)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1ad9822511168b49)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1ad9822511168b49)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1ad9822511168b49)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1ad9822511168b49)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1ad9822511168b49)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1ad9822511168b49)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1ad9822511168b49)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1ad9822511168b49)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1ad9822511168b49)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1ad9822511168b49)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1ad9822511168b49)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1ad9822511168b49)]
    fn rust_1ad9822511168b49(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1ad9822511168b49"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1ad9822511168b49(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1AD9822511168B49,
        GROUP_NAME,
        "count_rust_netscape6_d_d_ab_1ad9822511168b49"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1ad9822511168b49)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1ad9822511168b49)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1ad9822511168b49)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1ad9822511168b49)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1ad9822511168b49)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1ad9822511168b49)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1ad9822511168b49)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1ad9822511168b49)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1ad9822511168b49)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1ad9822511168b49)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1ad9822511168b49)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1ad9822511168b49)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1ad9822511168b49)]
    fn reference_1ad9822511168b49(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1ad9822511168b49"
        );
        std::hint::black_box(result)
    }
    fn setup_native_717ea61545c79128(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_717EA61545C79128,
        GROUP_NAME,
        "count_pcre_bonecho_d_d_ab_717ea61545c79128"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_717ea61545c79128)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_717ea61545c79128)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_717ea61545c79128)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_717ea61545c79128)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_717ea61545c79128)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_717ea61545c79128)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_717ea61545c79128)]
    #[bench::zero_run(args = (7usize), setup = setup_native_717ea61545c79128)]
    #[bench::space_run(args = (8usize), setup = setup_native_717ea61545c79128)]
    #[bench::newline_run(args = (9usize), setup = setup_native_717ea61545c79128)]
    #[bench::alternating(args = (10usize), setup = setup_native_717ea61545c79128)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_717ea61545c79128)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_717ea61545c79128)]
    fn native_717ea61545c79128(input: support::Input) -> usize {
        let result = native_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_717ea61545c79128"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_717ea61545c79128(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_717EA61545C79128,
        GROUP_NAME,
        "count_rust_bonecho_d_d_ab_717ea61545c79128"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_717ea61545c79128)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_717ea61545c79128)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_717ea61545c79128)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_717ea61545c79128)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_717ea61545c79128)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_717ea61545c79128)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_717ea61545c79128)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_717ea61545c79128)]
    #[bench::space_run(args = (8usize), setup = setup_rust_717ea61545c79128)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_717ea61545c79128)]
    #[bench::alternating(args = (10usize), setup = setup_rust_717ea61545c79128)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_717ea61545c79128)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_717ea61545c79128)]
    fn rust_717ea61545c79128(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_717ea61545c79128"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_717ea61545c79128(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_717EA61545C79128,
        GROUP_NAME,
        "count_rust_bonecho_d_d_ab_717ea61545c79128"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_717ea61545c79128)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_717ea61545c79128)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_717ea61545c79128)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_717ea61545c79128)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_717ea61545c79128)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_717ea61545c79128)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_717ea61545c79128)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_717ea61545c79128)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_717ea61545c79128)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_717ea61545c79128)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_717ea61545c79128)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_717ea61545c79128)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_717ea61545c79128)]
    fn reference_717ea61545c79128(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_717ea61545c79128"
        );
        std::hint::black_box(result)
    }
    fn setup_native_5d73fc99e6d86c42(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_5D73FC99E6D86C42,
        GROUP_NAME,
        "count_pcre_philpodder_d_d_s_5d73fc99e6d86c42"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_5d73fc99e6d86c42)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_5d73fc99e6d86c42)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_5d73fc99e6d86c42)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_5d73fc99e6d86c42)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_5d73fc99e6d86c42)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_5d73fc99e6d86c42)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_5d73fc99e6d86c42)]
    #[bench::zero_run(args = (7usize), setup = setup_native_5d73fc99e6d86c42)]
    #[bench::space_run(args = (8usize), setup = setup_native_5d73fc99e6d86c42)]
    #[bench::newline_run(args = (9usize), setup = setup_native_5d73fc99e6d86c42)]
    #[bench::alternating(args = (10usize), setup = setup_native_5d73fc99e6d86c42)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_5d73fc99e6d86c42)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_5d73fc99e6d86c42)]
    fn native_5d73fc99e6d86c42(input: support::Input) -> usize {
        let result = native_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_5d73fc99e6d86c42"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5d73fc99e6d86c42(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5D73FC99E6D86C42,
        GROUP_NAME,
        "count_rust_philpodder_d_d_s_5d73fc99e6d86c42"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5d73fc99e6d86c42)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5d73fc99e6d86c42)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5d73fc99e6d86c42)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5d73fc99e6d86c42)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5d73fc99e6d86c42)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5d73fc99e6d86c42)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5d73fc99e6d86c42)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5d73fc99e6d86c42)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5d73fc99e6d86c42)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5d73fc99e6d86c42)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5d73fc99e6d86c42)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5d73fc99e6d86c42)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5d73fc99e6d86c42)]
    fn rust_5d73fc99e6d86c42(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5d73fc99e6d86c42"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5d73fc99e6d86c42(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5D73FC99E6D86C42,
        GROUP_NAME,
        "count_rust_philpodder_d_d_s_5d73fc99e6d86c42"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5d73fc99e6d86c42)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5d73fc99e6d86c42)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5d73fc99e6d86c42)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5d73fc99e6d86c42)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5d73fc99e6d86c42)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5d73fc99e6d86c42)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5d73fc99e6d86c42)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5d73fc99e6d86c42)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5d73fc99e6d86c42)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5d73fc99e6d86c42)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5d73fc99e6d86c42)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5d73fc99e6d86c42)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5d73fc99e6d86c42)]
    fn reference_5d73fc99e6d86c42(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5d73fc99e6d86c42"
        );
        std::hint::black_box(result)
    }
    fn setup_native_30bb00b625c6f47e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_30BB00B625C6F47E,
        GROUP_NAME,
        "count_pcre_tygron_platform_d_d_30bb00b625c6f47e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_30bb00b625c6f47e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_30bb00b625c6f47e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_30bb00b625c6f47e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_30bb00b625c6f47e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_30bb00b625c6f47e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_30bb00b625c6f47e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_30bb00b625c6f47e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_30bb00b625c6f47e)]
    #[bench::space_run(args = (8usize), setup = setup_native_30bb00b625c6f47e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_30bb00b625c6f47e)]
    #[bench::alternating(args = (10usize), setup = setup_native_30bb00b625c6f47e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_30bb00b625c6f47e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_30bb00b625c6f47e)]
    fn native_30bb00b625c6f47e(input: support::Input) -> usize {
        let result = native_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_30bb00b625c6f47e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_30bb00b625c6f47e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_30BB00B625C6F47E,
        GROUP_NAME,
        "count_rust_tygron_platform_d_d_30bb00b625c6f47e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_30bb00b625c6f47e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_30bb00b625c6f47e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_30bb00b625c6f47e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_30bb00b625c6f47e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_30bb00b625c6f47e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_30bb00b625c6f47e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_30bb00b625c6f47e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_30bb00b625c6f47e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_30bb00b625c6f47e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_30bb00b625c6f47e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_30bb00b625c6f47e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_30bb00b625c6f47e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_30bb00b625c6f47e)]
    fn rust_30bb00b625c6f47e(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_30bb00b625c6f47e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_30bb00b625c6f47e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_30BB00B625C6F47E,
        GROUP_NAME,
        "count_rust_tygron_platform_d_d_30bb00b625c6f47e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_30bb00b625c6f47e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_30bb00b625c6f47e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_30bb00b625c6f47e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_30bb00b625c6f47e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_30bb00b625c6f47e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_30bb00b625c6f47e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_30bb00b625c6f47e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_30bb00b625c6f47e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_30bb00b625c6f47e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_30bb00b625c6f47e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_30bb00b625c6f47e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_30bb00b625c6f47e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_30bb00b625c6f47e)]
    fn reference_30bb00b625c6f47e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_30bb00b625c6f47e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_53f5b49cb4859a2b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_53F5B49CB4859A2B,
        GROUP_NAME,
        "count_pcre_rcm_carddav_plugin_d_53f5b49cb4859a2b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_53f5b49cb4859a2b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_53f5b49cb4859a2b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_53f5b49cb4859a2b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_53f5b49cb4859a2b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_53f5b49cb4859a2b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_53f5b49cb4859a2b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_53f5b49cb4859a2b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_53f5b49cb4859a2b)]
    #[bench::space_run(args = (8usize), setup = setup_native_53f5b49cb4859a2b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_53f5b49cb4859a2b)]
    #[bench::alternating(args = (10usize), setup = setup_native_53f5b49cb4859a2b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_53f5b49cb4859a2b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_53f5b49cb4859a2b)]
    fn native_53f5b49cb4859a2b(input: support::Input) -> usize {
        let result = native_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_53f5b49cb4859a2b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_53f5b49cb4859a2b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_53F5B49CB4859A2B,
        GROUP_NAME,
        "count_rust_rcm_carddav_plugin_d_53f5b49cb4859a2b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_53f5b49cb4859a2b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_53f5b49cb4859a2b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_53f5b49cb4859a2b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_53f5b49cb4859a2b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_53f5b49cb4859a2b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_53f5b49cb4859a2b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_53f5b49cb4859a2b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_53f5b49cb4859a2b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_53f5b49cb4859a2b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_53f5b49cb4859a2b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_53f5b49cb4859a2b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_53f5b49cb4859a2b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_53f5b49cb4859a2b)]
    fn rust_53f5b49cb4859a2b(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_53f5b49cb4859a2b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_53f5b49cb4859a2b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_53F5B49CB4859A2B,
        GROUP_NAME,
        "count_rust_rcm_carddav_plugin_d_53f5b49cb4859a2b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_53f5b49cb4859a2b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_53f5b49cb4859a2b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_53f5b49cb4859a2b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_53f5b49cb4859a2b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_53f5b49cb4859a2b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_53f5b49cb4859a2b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_53f5b49cb4859a2b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_53f5b49cb4859a2b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_53f5b49cb4859a2b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_53f5b49cb4859a2b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_53f5b49cb4859a2b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_53f5b49cb4859a2b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_53f5b49cb4859a2b)]
    fn reference_53f5b49cb4859a2b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_53f5b49cb4859a2b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_9e5b735d67ad953e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_9E5B735D67AD953E,
        GROUP_NAME,
        "count_pcre_firefox_d_d_d_9e5b735d67ad953e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_9e5b735d67ad953e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_9e5b735d67ad953e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_9e5b735d67ad953e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_9e5b735d67ad953e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_9e5b735d67ad953e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_9e5b735d67ad953e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_9e5b735d67ad953e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_9e5b735d67ad953e)]
    #[bench::space_run(args = (8usize), setup = setup_native_9e5b735d67ad953e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_9e5b735d67ad953e)]
    #[bench::alternating(args = (10usize), setup = setup_native_9e5b735d67ad953e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_9e5b735d67ad953e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_9e5b735d67ad953e)]
    fn native_9e5b735d67ad953e(input: support::Input) -> usize {
        let result = native_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_9e5b735d67ad953e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9e5b735d67ad953e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9E5B735D67AD953E,
        GROUP_NAME,
        "count_rust_firefox_d_d_d_9e5b735d67ad953e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9e5b735d67ad953e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9e5b735d67ad953e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9e5b735d67ad953e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9e5b735d67ad953e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9e5b735d67ad953e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9e5b735d67ad953e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9e5b735d67ad953e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9e5b735d67ad953e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9e5b735d67ad953e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9e5b735d67ad953e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9e5b735d67ad953e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9e5b735d67ad953e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9e5b735d67ad953e)]
    fn rust_9e5b735d67ad953e(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9e5b735d67ad953e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9e5b735d67ad953e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9E5B735D67AD953E,
        GROUP_NAME,
        "count_rust_firefox_d_d_d_9e5b735d67ad953e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9e5b735d67ad953e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9e5b735d67ad953e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9e5b735d67ad953e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9e5b735d67ad953e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9e5b735d67ad953e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9e5b735d67ad953e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9e5b735d67ad953e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9e5b735d67ad953e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9e5b735d67ad953e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9e5b735d67ad953e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9e5b735d67ad953e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9e5b735d67ad953e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9e5b735d67ad953e)]
    fn reference_9e5b735d67ad953e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9e5b735d67ad953e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_2855dfa721b69d83(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_2855DFA721B69D83,
        GROUP_NAME,
        "count_pcre_vivobrowser_d_d_d_2855dfa721b69d83"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_2855dfa721b69d83)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_2855dfa721b69d83)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_2855dfa721b69d83)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_2855dfa721b69d83)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_2855dfa721b69d83)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_2855dfa721b69d83)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_2855dfa721b69d83)]
    #[bench::zero_run(args = (7usize), setup = setup_native_2855dfa721b69d83)]
    #[bench::space_run(args = (8usize), setup = setup_native_2855dfa721b69d83)]
    #[bench::newline_run(args = (9usize), setup = setup_native_2855dfa721b69d83)]
    #[bench::alternating(args = (10usize), setup = setup_native_2855dfa721b69d83)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_2855dfa721b69d83)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_2855dfa721b69d83)]
    fn native_2855dfa721b69d83(input: support::Input) -> usize {
        let result = native_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_2855dfa721b69d83"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2855dfa721b69d83(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2855DFA721B69D83,
        GROUP_NAME,
        "count_rust_vivobrowser_d_d_d_2855dfa721b69d83"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2855dfa721b69d83)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2855dfa721b69d83)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2855dfa721b69d83)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2855dfa721b69d83)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2855dfa721b69d83)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2855dfa721b69d83)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2855dfa721b69d83)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2855dfa721b69d83)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2855dfa721b69d83)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2855dfa721b69d83)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2855dfa721b69d83)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2855dfa721b69d83)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2855dfa721b69d83)]
    fn rust_2855dfa721b69d83(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2855dfa721b69d83"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2855dfa721b69d83(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2855DFA721B69D83,
        GROUP_NAME,
        "count_rust_vivobrowser_d_d_d_2855dfa721b69d83"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2855dfa721b69d83)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2855dfa721b69d83)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2855dfa721b69d83)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2855dfa721b69d83)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2855dfa721b69d83)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2855dfa721b69d83)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2855dfa721b69d83)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2855dfa721b69d83)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2855dfa721b69d83)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2855dfa721b69d83)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2855dfa721b69d83)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2855dfa721b69d83)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2855dfa721b69d83)]
    fn reference_2855dfa721b69d83(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2855dfa721b69d83"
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
                criterion::BenchmarkId::new(NATIVE_65362EF5EB4F542E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_65362ef5eb4f542e(regime);
                    bencher.iter(|| native_65362ef5eb4f542e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_65362EF5EB4F542E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_65362ef5eb4f542e(regime);
                    bencher.iter(|| rust_65362ef5eb4f542e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_65362EF5EB4F542E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_65362ef5eb4f542e(regime);
                    bencher.iter(|| reference_65362ef5eb4f542e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_8EB1A6E78CD2D7C8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_8eb1a6e78cd2d7c8(regime);
                    bencher.iter(|| native_8eb1a6e78cd2d7c8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8EB1A6E78CD2D7C8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8eb1a6e78cd2d7c8(regime);
                    bencher.iter(|| rust_8eb1a6e78cd2d7c8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8EB1A6E78CD2D7C8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8eb1a6e78cd2d7c8(regime);
                    bencher.iter(|| reference_8eb1a6e78cd2d7c8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B70CBF40EB60916C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b70cbf40eb60916c(regime);
                    bencher.iter(|| native_b70cbf40eb60916c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B70CBF40EB60916C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b70cbf40eb60916c(regime);
                    bencher.iter(|| rust_b70cbf40eb60916c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B70CBF40EB60916C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b70cbf40eb60916c(regime);
                    bencher.iter(|| reference_b70cbf40eb60916c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_DB5563F3F765BB2D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_db5563f3f765bb2d(regime);
                    bencher.iter(|| native_db5563f3f765bb2d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DB5563F3F765BB2D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_db5563f3f765bb2d(regime);
                    bencher.iter(|| rust_db5563f3f765bb2d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DB5563F3F765BB2D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_db5563f3f765bb2d(regime);
                    bencher.iter(|| reference_db5563f3f765bb2d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_06C0AE9057897030.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_06c0ae9057897030(regime);
                    bencher.iter(|| native_06c0ae9057897030(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_06C0AE9057897030.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_06c0ae9057897030(regime);
                    bencher.iter(|| rust_06c0ae9057897030(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_06C0AE9057897030.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_06c0ae9057897030(regime);
                    bencher.iter(|| reference_06c0ae9057897030(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_5D7DC2DCB2BD161C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_5d7dc2dcb2bd161c(regime);
                    bencher.iter(|| native_5d7dc2dcb2bd161c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5D7DC2DCB2BD161C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5d7dc2dcb2bd161c(regime);
                    bencher.iter(|| rust_5d7dc2dcb2bd161c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5D7DC2DCB2BD161C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5d7dc2dcb2bd161c(regime);
                    bencher.iter(|| reference_5d7dc2dcb2bd161c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_9CA3ECADC9A69FE9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_9ca3ecadc9a69fe9(regime);
                    bencher.iter(|| native_9ca3ecadc9a69fe9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9CA3ECADC9A69FE9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9ca3ecadc9a69fe9(regime);
                    bencher.iter(|| rust_9ca3ecadc9a69fe9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9CA3ECADC9A69FE9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9ca3ecadc9a69fe9(regime);
                    bencher.iter(|| reference_9ca3ecadc9a69fe9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B72ECB50574EC703.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b72ecb50574ec703(regime);
                    bencher.iter(|| native_b72ecb50574ec703(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B72ECB50574EC703.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b72ecb50574ec703(regime);
                    bencher.iter(|| rust_b72ecb50574ec703(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B72ECB50574EC703.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b72ecb50574ec703(regime);
                    bencher.iter(|| reference_b72ecb50574ec703(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_DF441E15B0E7F482.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_df441e15b0e7f482(regime);
                    bencher.iter(|| native_df441e15b0e7f482(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DF441E15B0E7F482.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_df441e15b0e7f482(regime);
                    bencher.iter(|| rust_df441e15b0e7f482(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DF441E15B0E7F482.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_df441e15b0e7f482(regime);
                    bencher.iter(|| reference_df441e15b0e7f482(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_9DF80277DE1BDEDA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_9df80277de1bdeda(regime);
                    bencher.iter(|| native_9df80277de1bdeda(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9DF80277DE1BDEDA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9df80277de1bdeda(regime);
                    bencher.iter(|| rust_9df80277de1bdeda(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9DF80277DE1BDEDA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9df80277de1bdeda(regime);
                    bencher.iter(|| reference_9df80277de1bdeda(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F68C7D6A6FC68693.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f68c7d6a6fc68693(regime);
                    bencher.iter(|| native_f68c7d6a6fc68693(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F68C7D6A6FC68693.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f68c7d6a6fc68693(regime);
                    bencher.iter(|| rust_f68c7d6a6fc68693(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F68C7D6A6FC68693.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f68c7d6a6fc68693(regime);
                    bencher.iter(|| reference_f68c7d6a6fc68693(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_8DAEC62E122A9098.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_8daec62e122a9098(regime);
                    bencher.iter(|| native_8daec62e122a9098(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8DAEC62E122A9098.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8daec62e122a9098(regime);
                    bencher.iter(|| rust_8daec62e122a9098(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8DAEC62E122A9098.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8daec62e122a9098(regime);
                    bencher.iter(|| reference_8daec62e122a9098(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_812ABDDE39B167A4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_812abdde39b167a4(regime);
                    bencher.iter(|| native_812abdde39b167a4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_812ABDDE39B167A4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_812abdde39b167a4(regime);
                    bencher.iter(|| rust_812abdde39b167a4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_812ABDDE39B167A4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_812abdde39b167a4(regime);
                    bencher.iter(|| reference_812abdde39b167a4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_77506459AC6B3C9D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_77506459ac6b3c9d(regime);
                    bencher.iter(|| native_77506459ac6b3c9d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_77506459AC6B3C9D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_77506459ac6b3c9d(regime);
                    bencher.iter(|| rust_77506459ac6b3c9d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_77506459AC6B3C9D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_77506459ac6b3c9d(regime);
                    bencher.iter(|| reference_77506459ac6b3c9d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D22F5FC8D00BDC4B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d22f5fc8d00bdc4b(regime);
                    bencher.iter(|| native_d22f5fc8d00bdc4b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D22F5FC8D00BDC4B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d22f5fc8d00bdc4b(regime);
                    bencher.iter(|| rust_d22f5fc8d00bdc4b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D22F5FC8D00BDC4B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d22f5fc8d00bdc4b(regime);
                    bencher.iter(|| reference_d22f5fc8d00bdc4b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_9B244B0EFAC6647A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_9b244b0efac6647a(regime);
                    bencher.iter(|| native_9b244b0efac6647a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9B244B0EFAC6647A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9b244b0efac6647a(regime);
                    bencher.iter(|| rust_9b244b0efac6647a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9B244B0EFAC6647A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9b244b0efac6647a(regime);
                    bencher.iter(|| reference_9b244b0efac6647a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E8DB106B9B6B74D9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e8db106b9b6b74d9(regime);
                    bencher.iter(|| native_e8db106b9b6b74d9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E8DB106B9B6B74D9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e8db106b9b6b74d9(regime);
                    bencher.iter(|| rust_e8db106b9b6b74d9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E8DB106B9B6B74D9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e8db106b9b6b74d9(regime);
                    bencher.iter(|| reference_e8db106b9b6b74d9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_1A4E04A0FF0EFC05.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_1a4e04a0ff0efc05(regime);
                    bencher.iter(|| native_1a4e04a0ff0efc05(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1A4E04A0FF0EFC05.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1a4e04a0ff0efc05(regime);
                    bencher.iter(|| rust_1a4e04a0ff0efc05(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1A4E04A0FF0EFC05.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1a4e04a0ff0efc05(regime);
                    bencher.iter(|| reference_1a4e04a0ff0efc05(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_17C74978458EBF83.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_17c74978458ebf83(regime);
                    bencher.iter(|| native_17c74978458ebf83(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_17C74978458EBF83.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_17c74978458ebf83(regime);
                    bencher.iter(|| rust_17c74978458ebf83(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_17C74978458EBF83.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_17c74978458ebf83(regime);
                    bencher.iter(|| reference_17c74978458ebf83(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_831FF4F169B2141F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_831ff4f169b2141f(regime);
                    bencher.iter(|| native_831ff4f169b2141f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_831FF4F169B2141F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_831ff4f169b2141f(regime);
                    bencher.iter(|| rust_831ff4f169b2141f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_831FF4F169B2141F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_831ff4f169b2141f(regime);
                    bencher.iter(|| reference_831ff4f169b2141f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D552D5C3ED166004.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d552d5c3ed166004(regime);
                    bencher.iter(|| native_d552d5c3ed166004(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D552D5C3ED166004.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d552d5c3ed166004(regime);
                    bencher.iter(|| rust_d552d5c3ed166004(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D552D5C3ED166004.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d552d5c3ed166004(regime);
                    bencher.iter(|| reference_d552d5c3ed166004(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C592367AE9E835CA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c592367ae9e835ca(regime);
                    bencher.iter(|| native_c592367ae9e835ca(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C592367AE9E835CA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c592367ae9e835ca(regime);
                    bencher.iter(|| rust_c592367ae9e835ca(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C592367AE9E835CA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c592367ae9e835ca(regime);
                    bencher.iter(|| reference_c592367ae9e835ca(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_FD3FE85E8FE56F12.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_fd3fe85e8fe56f12(regime);
                    bencher.iter(|| native_fd3fe85e8fe56f12(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FD3FE85E8FE56F12.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_fd3fe85e8fe56f12(regime);
                    bencher.iter(|| rust_fd3fe85e8fe56f12(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FD3FE85E8FE56F12.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_fd3fe85e8fe56f12(regime);
                    bencher.iter(|| reference_fd3fe85e8fe56f12(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_ED4835C894735EEC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ed4835c894735eec(regime);
                    bencher.iter(|| native_ed4835c894735eec(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_ED4835C894735EEC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ed4835c894735eec(regime);
                    bencher.iter(|| rust_ed4835c894735eec(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_ED4835C894735EEC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ed4835c894735eec(regime);
                    bencher.iter(|| reference_ed4835c894735eec(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E2BAF9A0E714B0D2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e2baf9a0e714b0d2(regime);
                    bencher.iter(|| native_e2baf9a0e714b0d2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E2BAF9A0E714B0D2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e2baf9a0e714b0d2(regime);
                    bencher.iter(|| rust_e2baf9a0e714b0d2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E2BAF9A0E714B0D2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e2baf9a0e714b0d2(regime);
                    bencher.iter(|| reference_e2baf9a0e714b0d2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_1AD9822511168B49.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_1ad9822511168b49(regime);
                    bencher.iter(|| native_1ad9822511168b49(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1AD9822511168B49.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1ad9822511168b49(regime);
                    bencher.iter(|| rust_1ad9822511168b49(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1AD9822511168B49.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1ad9822511168b49(regime);
                    bencher.iter(|| reference_1ad9822511168b49(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_717EA61545C79128.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_717ea61545c79128(regime);
                    bencher.iter(|| native_717ea61545c79128(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_717EA61545C79128.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_717ea61545c79128(regime);
                    bencher.iter(|| rust_717ea61545c79128(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_717EA61545C79128.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_717ea61545c79128(regime);
                    bencher.iter(|| reference_717ea61545c79128(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_5D73FC99E6D86C42.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_5d73fc99e6d86c42(regime);
                    bencher.iter(|| native_5d73fc99e6d86c42(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5D73FC99E6D86C42.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5d73fc99e6d86c42(regime);
                    bencher.iter(|| rust_5d73fc99e6d86c42(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5D73FC99E6D86C42.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5d73fc99e6d86c42(regime);
                    bencher.iter(|| reference_5d73fc99e6d86c42(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_30BB00B625C6F47E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_30bb00b625c6f47e(regime);
                    bencher.iter(|| native_30bb00b625c6f47e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_30BB00B625C6F47E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_30bb00b625c6f47e(regime);
                    bencher.iter(|| rust_30bb00b625c6f47e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_30BB00B625C6F47E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_30bb00b625c6f47e(regime);
                    bencher.iter(|| reference_30bb00b625c6f47e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_53F5B49CB4859A2B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_53f5b49cb4859a2b(regime);
                    bencher.iter(|| native_53f5b49cb4859a2b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_53F5B49CB4859A2B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_53f5b49cb4859a2b(regime);
                    bencher.iter(|| rust_53f5b49cb4859a2b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_53F5B49CB4859A2B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_53f5b49cb4859a2b(regime);
                    bencher.iter(|| reference_53f5b49cb4859a2b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_9E5B735D67AD953E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_9e5b735d67ad953e(regime);
                    bencher.iter(|| native_9e5b735d67ad953e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9E5B735D67AD953E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9e5b735d67ad953e(regime);
                    bencher.iter(|| rust_9e5b735d67ad953e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9E5B735D67AD953E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9e5b735d67ad953e(regime);
                    bencher.iter(|| reference_9e5b735d67ad953e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_2855DFA721B69D83.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_2855dfa721b69d83(regime);
                    bencher.iter(|| native_2855dfa721b69d83(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2855DFA721B69D83.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2855dfa721b69d83(regime);
                    bencher.iter(|| rust_2855dfa721b69d83(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2855DFA721B69D83.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2855dfa721b69d83(regime);
                    bencher.iter(|| reference_2855dfa721b69d83(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_65362EF5EB4F542E , RUST_65362EF5EB4F542E , REFERENCE_65362EF5EB4F542E , NATIVE_8EB1A6E78CD2D7C8 , RUST_8EB1A6E78CD2D7C8 , REFERENCE_8EB1A6E78CD2D7C8 , NATIVE_B70CBF40EB60916C , RUST_B70CBF40EB60916C , REFERENCE_B70CBF40EB60916C , NATIVE_DB5563F3F765BB2D , RUST_DB5563F3F765BB2D , REFERENCE_DB5563F3F765BB2D , NATIVE_06C0AE9057897030 , RUST_06C0AE9057897030 , REFERENCE_06C0AE9057897030 , NATIVE_5D7DC2DCB2BD161C , RUST_5D7DC2DCB2BD161C , REFERENCE_5D7DC2DCB2BD161C , NATIVE_9CA3ECADC9A69FE9 , RUST_9CA3ECADC9A69FE9 , REFERENCE_9CA3ECADC9A69FE9 , NATIVE_B72ECB50574EC703 , RUST_B72ECB50574EC703 , REFERENCE_B72ECB50574EC703 , NATIVE_DF441E15B0E7F482 , RUST_DF441E15B0E7F482 , REFERENCE_DF441E15B0E7F482 , NATIVE_9DF80277DE1BDEDA , RUST_9DF80277DE1BDEDA , REFERENCE_9DF80277DE1BDEDA , NATIVE_F68C7D6A6FC68693 , RUST_F68C7D6A6FC68693 , REFERENCE_F68C7D6A6FC68693 , NATIVE_8DAEC62E122A9098 , RUST_8DAEC62E122A9098 , REFERENCE_8DAEC62E122A9098 , NATIVE_812ABDDE39B167A4 , RUST_812ABDDE39B167A4 , REFERENCE_812ABDDE39B167A4 , NATIVE_77506459AC6B3C9D , RUST_77506459AC6B3C9D , REFERENCE_77506459AC6B3C9D , NATIVE_D22F5FC8D00BDC4B , RUST_D22F5FC8D00BDC4B , REFERENCE_D22F5FC8D00BDC4B , NATIVE_9B244B0EFAC6647A , RUST_9B244B0EFAC6647A , REFERENCE_9B244B0EFAC6647A , NATIVE_E8DB106B9B6B74D9 , RUST_E8DB106B9B6B74D9 , REFERENCE_E8DB106B9B6B74D9 , NATIVE_1A4E04A0FF0EFC05 , RUST_1A4E04A0FF0EFC05 , REFERENCE_1A4E04A0FF0EFC05 , NATIVE_17C74978458EBF83 , RUST_17C74978458EBF83 , REFERENCE_17C74978458EBF83 , NATIVE_831FF4F169B2141F , RUST_831FF4F169B2141F , REFERENCE_831FF4F169B2141F , NATIVE_D552D5C3ED166004 , RUST_D552D5C3ED166004 , REFERENCE_D552D5C3ED166004 , NATIVE_C592367AE9E835CA , RUST_C592367AE9E835CA , REFERENCE_C592367AE9E835CA , NATIVE_FD3FE85E8FE56F12 , RUST_FD3FE85E8FE56F12 , REFERENCE_FD3FE85E8FE56F12 , NATIVE_ED4835C894735EEC , RUST_ED4835C894735EEC , REFERENCE_ED4835C894735EEC , NATIVE_E2BAF9A0E714B0D2 , RUST_E2BAF9A0E714B0D2 , REFERENCE_E2BAF9A0E714B0D2 , NATIVE_1AD9822511168B49 , RUST_1AD9822511168B49 , REFERENCE_1AD9822511168B49 , NATIVE_717EA61545C79128 , RUST_717EA61545C79128 , REFERENCE_717EA61545C79128 , NATIVE_5D73FC99E6D86C42 , RUST_5D73FC99E6D86C42 , REFERENCE_5D73FC99E6D86C42 , NATIVE_30BB00B625C6F47E , RUST_30BB00B625C6F47E , REFERENCE_30BB00B625C6F47E , NATIVE_53F5B49CB4859A2B , RUST_53F5B49CB4859A2B , REFERENCE_53F5B49CB4859A2B , NATIVE_9E5B735D67AD953E , RUST_9E5B735D67AD953E , REFERENCE_9E5B735D67AD953E , NATIVE_2855DFA721B69D83 , RUST_2855DFA721B69D83 , REFERENCE_2855DFA721B69D83] , } , } ,);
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
