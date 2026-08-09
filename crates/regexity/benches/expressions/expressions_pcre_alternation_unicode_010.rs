//! Count workloads for related pcre expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_pcre_alternation_unicode_010";
regexity::regex!(
    Native0,
    "Windows Phone [^;]{1,30}; .{0,100}?IEMobile/[^;\\)]+[;\\)] ?(?:ARM; ?Touch; ?|Touch; ?|)(?:DELL|Dell)[^;]{0,200}; {0,2}([^;,\\)]+)",
    dialect = Pcre
);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(
    Rust0,
    "Windows Phone [^;]{1,30}; .{0,100}?IEMobile/[^;\\)]+[;\\)] ?(?:ARM; ?Touch; ?|Touch; ?|)(?:DELL|Dell)[^;]{0,200}; {0,2}([^;,\\)]+)",
    dialect = Rust
);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(
    Native1,
    "Windows Phone [^;]{1,30}; .{0,100}?IEMobile/[^;\\)]+[;\\)] ?(?:ARM; ?Touch; ?|Touch; ?|)(?:LG|Lg)[^;]{0,200}; {0,2}(?:LG[ \\-]|)([^;,\\)]+)",
    dialect = Pcre
);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(
    Rust1,
    "Windows Phone [^;]{1,30}; .{0,100}?IEMobile/[^;\\)]+[;\\)] ?(?:ARM; ?Touch; ?|Touch; ?|)(?:LG|Lg)[^;]{0,200}; {0,2}(?:LG[ \\-]|)([^;,\\)]+)",
    dialect = Rust
);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(
    Native2,
    "Android Application[^\\-]{1,300} - (?:HTC|HUAWEI|LGE|LENOVO|MEDION|TCT) (HTC|HUAWEI|LG|LENOVO|MEDION|ALCATEL)[ _\\-](.{1,200}) \\w{1,20} - ",
    dialect = Pcre
);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(
    Rust2,
    "Android Application[^\\-]{1,300} - (?:HTC|HUAWEI|LGE|LENOVO|MEDION|TCT) (HTC|HUAWEI|LG|LENOVO|MEDION|ALCATEL)[ _\\-](.{1,200}) \\w{1,20} - ",
    dialect = Rust
);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(
    Native3,
    "TABLE.*?`(.*?)`.*? (REFERENCES|constraint).*?`(.*?)`",
    dialect = Pcre
);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(
    Rust3,
    "TABLE.*?`(.*?)`.*? (REFERENCES|constraint).*?`(.*?)`",
    dialect = Rust
);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(
    Native4,
    "href=.*?(?:(?:alert|prompt|confirm)(?:\\(|&\\#40;|`|&\\#96;)|javascript:|livescript:|mocha:|charset=|window\\.|\\(?document\\)?\\.|\\.cookie|<script|<xss|d\\s*a\\s*t\\s*a\\s*:)",
    dialect = Pcre
);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(
    Rust4,
    "href=.*?(?:(?:alert|prompt|confirm)(?:\\(|&\\#40;|`|&\\#96;)|javascript:|livescript:|mocha:|charset=|window\\.|\\(?document\\)?\\.|\\.cookie|<script|<xss|d\\s*a\\s*t\\s*a\\s*:)",
    dialect = Rust
);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(
    Native5,
    "src=.*?(?:(?:alert|prompt|confirm|eval)(?:\\(|&\\#40;|`|&\\#96;)|javascript:|livescript:|mocha:|charset=|window\\.|\\(?document\\)?\\.|\\.cookie|<script|<xss|base64\\s*,)",
    dialect = Pcre
);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(
    Rust5,
    "src=.*?(?:(?:alert|prompt|confirm|eval)(?:\\(|&\\#40;|`|&\\#96;)|javascript:|livescript:|mocha:|charset=|window\\.|\\(?document\\)?\\.|\\.cookie|<script|<xss|base64\\s*,)",
    dialect = Rust
);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(Native6, "\\(([^()]|(?R))*\\)", dialect = Pcre);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Rust6, "\\(([^()]|(?R))*\\)", dialect = Rust);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(
    Native7,
    "Linux.*(CrKey)(?:[/](\\d+)\\.(\\d+)(?:\\.(\\d+)|)|)",
    dialect = Pcre
);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(
    Rust7,
    "Linux.*(CrKey)(?:[/](\\d+)\\.(\\d+)(?:\\.(\\d+)|)|)",
    dialect = Rust
);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(
    Native8,
    "Fuchsia.*(CrKey)(?:[/](\\d+)\\.(\\d+)(?:\\.(\\d+)|)|)",
    dialect = Pcre
);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(
    Rust8,
    "Fuchsia.*(CrKey)(?:[/](\\d+)\\.(\\d+)(?:\\.(\\d+)|)|)",
    dialect = Rust
);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(
    Native9,
    "Linux.*(CrKey)(?:[/](\\d+)\\.(\\d+)(?:\\.(\\d+)|)|).*DeviceType/SmartSpeaker",
    dialect = Pcre
);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(
    Rust9,
    "Linux.*(CrKey)(?:[/](\\d+)\\.(\\d+)(?:\\.(\\d+)|)|).*DeviceType/SmartSpeaker",
    dialect = Rust
);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(
    Native10,
    "<[\\s]*(i?frame|form|input|embed|object)",
    dialect = Pcre
);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(
    Rust10,
    "<[\\s]*(i?frame|form|input|embed|object)",
    dialect = Rust
);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(Native11, "\\{\\{<\\s*(yes|no)\\s*>\\}\\}", dialect = Pcre);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Rust11, "\\{\\{<\\s*(yes|no)\\s*>\\}\\}", dialect = Rust);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(Native12, "\\(.*(SunOS|Solaris).*\\)", dialect = Pcre);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Rust12, "\\(.*(SunOS|Solaris).*\\)", dialect = Rust);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(
    Native13,
    "<\\s*(p|div|h[1-6]|ul|ol|li|blockquote|pre|table|section|figure)[\\s>]",
    dialect = Pcre
);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(
    Rust13,
    "<\\s*(p|div|h[1-6]|ul|ol|li|blockquote|pre|table|section|figure)[\\s>]",
    dialect = Rust
);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(
    Native14,
    "\\(.*[ix0-9]86 (?:on |\\()x86_64.*\\)",
    dialect = Pcre
);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(
    Rust14,
    "\\(.*[ix0-9]86 (?:on |\\()x86_64.*\\)",
    dialect = Rust
);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(
    Native15,
    "`\\s*\\{?\\$(_POST\\[|_GET\\[|_REQUEST\\[|_SERVER\\['HTTP_)",
    dialect = Pcre
);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(
    Rust15,
    "`\\s*\\{?\\$(_POST\\[|_GET\\[|_REQUEST\\[|_SERVER\\['HTTP_)",
    dialect = Rust
);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(Native16, "fmgpon_loid\\s*=\\s*(\\x7c|%7c)", dialect = Pcre);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(Rust16, "fmgpon_loid\\s*=\\s*(\\x7c|%7c)", dialect = Rust);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(
    Native17,
    "apis\\s*=\\s*[^&]*(?:(?:%2e|\\.)(?:%2e|\\.)(?:%5c|%2f|\\/|\\\\))",
    dialect = Pcre
);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(
    Rust17,
    "apis\\s*=\\s*[^&]*(?:(?:%2e|\\.)(?:%2e|\\.)(?:%5c|%2f|\\/|\\\\))",
    dialect = Rust
);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(
    Native18,
    "<\\s*script\\s*>.*?@(Grab|ASTTest)",
    dialect = Pcre
);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(Rust18, "<\\s*script\\s*>.*?@(Grab|ASTTest)", dialect = Rust);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(
    Native19,
    "https://.*github.*/(?:tar|zip)ball/",
    dialect = Pcre
);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(
    Rust19,
    "https://.*github.*/(?:tar|zip)ball/",
    dialect = Rust
);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(Native20, "\\(.*Win(?:dows[ -]|)NT.*\\)", dialect = Pcre);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(Rust20, "\\(.*Win(?:dows[ -]|)NT.*\\)", dialect = Rust);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(
    Native21,
    "\\(.*Mac OS X (?:|Mach-O |\\()10.3.*\\)",
    dialect = Pcre
);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(
    Rust21,
    "\\(.*Mac OS X (?:|Mach-O |\\()10.3.*\\)",
    dialect = Rust
);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(
    Native22,
    "\\(.*Mac OS X (?:|Mach-O |\\()10.4.*\\)",
    dialect = Pcre
);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(
    Rust22,
    "\\(.*Mac OS X (?:|Mach-O |\\()10.4.*\\)",
    dialect = Rust
);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(
    Native23,
    "\\(.*Mac OS X (?:|Mach-O |\\()10.2.*\\)",
    dialect = Pcre
);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(
    Rust23,
    "\\(.*Mac OS X (?:|Mach-O |\\()10.2.*\\)",
    dialect = Rust
);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(
    Native24,
    "\\(.*Mac OS X (?:|Mach-O |\\()10.1.*\\)",
    dialect = Pcre
);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(
    Rust24,
    "\\(.*Mac OS X (?:|Mach-O |\\()10.1.*\\)",
    dialect = Rust
);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(
    Native25,
    "\\(.*Mac OS X (?:|Mach-O |\\()10.8.*\\)",
    dialect = Pcre
);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(
    Rust25,
    "\\(.*Mac OS X (?:|Mach-O |\\()10.8.*\\)",
    dialect = Rust
);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(
    Native26,
    "\\(.*Mac OS X (?:|Mach-O |\\()10.7.*\\)",
    dialect = Pcre
);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(
    Rust26,
    "\\(.*Mac OS X (?:|Mach-O |\\()10.7.*\\)",
    dialect = Rust
);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(
    Native27,
    "\\(.*Mac OS X (?:|Mach-O |\\()10.5.*\\)",
    dialect = Pcre
);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(
    Rust27,
    "\\(.*Mac OS X (?:|Mach-O |\\()10.5.*\\)",
    dialect = Rust
);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(
    Native28,
    "\\(.*Mac OS X (?:|Mach-O |\\()10.6.*\\)",
    dialect = Pcre
);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(
    Rust28,
    "\\(.*Mac OS X (?:|Mach-O |\\()10.6.*\\)",
    dialect = Rust
);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(Native29, "\\(.*Win(?:dows |)[39M].*\\)", dialect = Pcre);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(Rust29, "\\(.*Win(?:dows |)[39M].*\\)", dialect = Rust);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(Native30, "\\(.*Win(?:dows |)M[Ee].*\\)", dialect = Pcre);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(Rust30, "\\(.*Win(?:dows |)M[Ee].*\\)", dialect = Rust);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(Native31, "\\(.*Win(?:dows |)16.*\\)", dialect = Pcre);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(Rust31, "\\(.*Win(?:dows |)16.*\\)", dialect = Rust);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 5248usize,
        id: "05537795daae2f11",
        pattern: "Windows Phone [^;]{1,30}; .{0,100}?IEMobile/[^;\\)]+[;\\)] ?(?:ARM; ?Touch; ?|Touch; ?|)(?:DELL|Dell)[^;]{0,200}; {0,2}([^;,\\)]+)",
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
        index: 5250usize,
        id: "1010d3bcb4341ced",
        pattern: "Windows Phone [^;]{1,30}; .{0,100}?IEMobile/[^;\\)]+[;\\)] ?(?:ARM; ?Touch; ?|Touch; ?|)(?:LG|Lg)[^;]{0,200}; {0,2}(?:LG[ \\-]|)([^;,\\)]+)",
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
        index: 4606usize,
        id: "900df09f43b4d14c",
        pattern: "Android Application[^\\-]{1,300} - (?:HTC|HUAWEI|LGE|LENOVO|MEDION|TCT) (HTC|HUAWEI|LG|LENOVO|MEDION|ALCATEL)[ _\\-](.{1,200}) \\w{1,20} - ",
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
        index: 5184usize,
        id: "ee6d5723444a1f72",
        pattern: "TABLE.*?`(.*?)`.*? (REFERENCES|constraint).*?`(.*?)`",
        engine: "PHP PCRE2",
        url: "https://github.com/shopware/shopware/blob/2b5e54f0824ca8225a609e68529712bdcbb696e5/src/Core/Framework/Migration/MigrationRuntime.php",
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
        index: 13364usize,
        id: "fe593ad261d79d99",
        pattern: "href=.*?(?:(?:alert|prompt|confirm)(?:\\(|&\\#40;|`|&\\#96;)|javascript:|livescript:|mocha:|charset=|window\\.|\\(?document\\)?\\.|\\.cookie|<script|<xss|d\\s*a\\s*t\\s*a\\s*:)",
        engine: "PHP PCRE2",
        url: "https://github.com/bcit-ci/CodeIgniter/blob/3658d731eaabe6117298a105ffb5b9dd59e190ce/system/core/Security.php",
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
        index: 13764usize,
        id: "980ac8a5966ad734",
        pattern: "src=.*?(?:(?:alert|prompt|confirm|eval)(?:\\(|&\\#40;|`|&\\#96;)|javascript:|livescript:|mocha:|charset=|window\\.|\\(?document\\)?\\.|\\.cookie|<script|<xss|base64\\s*,)",
        engine: "PHP PCRE2",
        url: "https://github.com/bcit-ci/CodeIgniter/blob/3658d731eaabe6117298a105ffb5b9dd59e190ce/system/core/Security.php",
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
        index: 6390usize,
        id: "c67f87e65982a844",
        pattern: "\\(([^()]|(?R))*\\)",
        engine: "PHP PCRE2",
        url: "https://github.com/symfony/symfony/blob/93fcc92c8bf9b9e444da19e2e24d801d39634bde/src/Symfony/Component/Mailer/Transport.php",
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
        index: 4938usize,
        id: "cfbef7c7cde9140d",
        pattern: "Linux.*(CrKey)(?:[/](\\d+)\\.(\\d+)(?:\\.(\\d+)|)|)",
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
        index: 4848usize,
        id: "d05be15d5de5d650",
        pattern: "Fuchsia.*(CrKey)(?:[/](\\d+)\\.(\\d+)(?:\\.(\\d+)|)|)",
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
        index: 4939usize,
        id: "c20a558543ac2626",
        pattern: "Linux.*(CrKey)(?:[/](\\d+)\\.(\\d+)(?:\\.(\\d+)|)|).*DeviceType/SmartSpeaker",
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
        index: 4302usize,
        id: "18045effc4dae470",
        pattern: "<[\\s]*(i?frame|form|input|embed|object)",
        engine: "PHP PCRE2",
        url: "https://github.com/PrestaShop/PrestaShop/blob/240824bcc7d68af4651202816394296651ab013d/classes/Validate.php",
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
        index: 8513usize,
        id: "095e1e21f51bd7fc",
        pattern: "\\{\\{<\\s*(yes|no)\\s*>\\}\\}",
        engine: "Ruby Onigmo",
        url: "https://github.com/gitlabhq/gitlabhq/blob/97b62765a0f7057825987fa10b274a48b677b047/lib/gitlab/help/hugo_transformer.rb",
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
        index: 6409usize,
        id: "b1e8f6d380592200",
        pattern: "\\(.*(SunOS|Solaris).*\\)",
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
        index: 4338usize,
        id: "bccf7a937a8a7c2d",
        pattern: "<\\s*(p|div|h[1-6]|ul|ol|li|blockquote|pre|table|section|figure)[\\s>]",
        engine: "Ruby Onigmo",
        url: "https://github.com/forem/forem/blob/e42bbe20603b18de948f38532650e7a11694af92/app/services/feeds/assemble_article_markdown.rb",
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
        index: 6490usize,
        id: "aca3349b84c20cd5",
        pattern: "\\(.*[ix0-9]86 (?:on |\\()x86_64.*\\)",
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
        index: 13035usize,
        id: "8eabf2fc34cb8bdf",
        pattern: "`\\s*\\{?\\$(_POST\\[|_GET\\[|_REQUEST\\[|_SERVER\\['HTTP_)",
        engine: "YARA regex",
        url: "https://github.com/Neo23x0/signature-base/blob/e737ebd96c27a52ee99485d4d3e02e9c256d1d3a/yara/gen_webshells.yar",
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
        index: 13295usize,
        id: "876cddd97ee19a12",
        pattern: "fmgpon_loid\\s*=\\s*(\\x7c|%7c)",
        engine: "Suricata PCRE",
        url: "https://github.com/ptresearch/AttackDetection/blob/c97fab325bba4baaf7a80d1c2e398ffe7161a163/raisecom_gpon_rce/raisecom_gpon_rce.rules",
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
        index: 13066usize,
        id: "9a0d0d84c115c704",
        pattern: "apis\\s*=\\s*[^&]*(?:(?:%2e|\\.)(?:%2e|\\.)(?:%5c|%2f|\\/|\\\\))",
        engine: "Suricata PCRE",
        url: "https://github.com/ptresearch/AttackDetection/blob/c97fab325bba4baaf7a80d1c2e398ffe7161a163/CVE-2018-17245/cve-2018-17245.rules",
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
        index: 4339usize,
        id: "de1ec844c78d1e20",
        pattern: "<\\s*script\\s*>.*?@(Grab|ASTTest)",
        engine: "Suricata PCRE",
        url: "https://github.com/ptresearch/AttackDetection/blob/c97fab325bba4baaf7a80d1c2e398ffe7161a163/CVE-2019-1003001/cve-2019-1003001.rules",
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
        index: 13383usize,
        id: "1cb5d22f6f3615c6",
        pattern: "https://.*github.*/(?:tar|zip)ball/",
        engine: "Ruby Onigmo",
        url: "https://github.com/Homebrew/brew/blob/129222b69eba9db6099742c4d1fd3ff49866b452/Library/Homebrew/rubocops/shared/url_helper.rb",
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
        index: 6471usize,
        id: "1531dbb965766832",
        pattern: "\\(.*Win(?:dows[ -]|)NT.*\\)",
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
        index: 6436usize,
        id: "365a7bfea82b2b06",
        pattern: "\\(.*Mac OS X (?:|Mach-O |\\()10.3.*\\)",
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
        index: 6437usize,
        id: "49ce46fd27c9d65b",
        pattern: "\\(.*Mac OS X (?:|Mach-O |\\()10.4.*\\)",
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
        index: 6435usize,
        id: "60b3a9ec46bdc9fd",
        pattern: "\\(.*Mac OS X (?:|Mach-O |\\()10.2.*\\)",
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
        index: 6434usize,
        id: "7a8ab902dd8b00f0",
        pattern: "\\(.*Mac OS X (?:|Mach-O |\\()10.1.*\\)",
        engine: "Perl Regexp",
        url: "https://github.com/bugzilla/bugzilla/blob/5756ec67b506c20ff4b2c32d80e6fcf35e536b76/Bugzilla/UserAgent.pm",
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
        index: 6441usize,
        id: "89ff0f2b33aa6a77",
        pattern: "\\(.*Mac OS X (?:|Mach-O |\\()10.8.*\\)",
        engine: "Perl Regexp",
        url: "https://github.com/bugzilla/bugzilla/blob/5756ec67b506c20ff4b2c32d80e6fcf35e536b76/Bugzilla/UserAgent.pm",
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
        index: 6440usize,
        id: "944637e1c2a41d92",
        pattern: "\\(.*Mac OS X (?:|Mach-O |\\()10.7.*\\)",
        engine: "Perl Regexp",
        url: "https://github.com/bugzilla/bugzilla/blob/5756ec67b506c20ff4b2c32d80e6fcf35e536b76/Bugzilla/UserAgent.pm",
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
        index: 6438usize,
        id: "adcb7805139d005c",
        pattern: "\\(.*Mac OS X (?:|Mach-O |\\()10.5.*\\)",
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
        index: 6439usize,
        id: "df0ca6d765cbc529",
        pattern: "\\(.*Mac OS X (?:|Mach-O |\\()10.6.*\\)",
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
        index: 6469usize,
        id: "7055bdb21f17a258",
        pattern: "\\(.*Win(?:dows |)[39M].*\\)",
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
        index: 6468usize,
        id: "388b1986c652cb6e",
        pattern: "\\(.*Win(?:dows |)M[Ee].*\\)",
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
        index: 6465usize,
        id: "b2ad305ba7a22880",
        pattern: "\\(.*Win(?:dows |)16.*\\)",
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
    fn setup_native_05537795daae2f11(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_05537795DAAE2F11,
        GROUP_NAME,
        "count_pcre_windows_phone_1_30_05537795daae2f11"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_05537795daae2f11)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_05537795daae2f11)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_05537795daae2f11)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_05537795daae2f11)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_05537795daae2f11)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_05537795daae2f11)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_05537795daae2f11)]
    #[bench::zero_run(args = (7usize), setup = setup_native_05537795daae2f11)]
    #[bench::space_run(args = (8usize), setup = setup_native_05537795daae2f11)]
    #[bench::newline_run(args = (9usize), setup = setup_native_05537795daae2f11)]
    #[bench::alternating(args = (10usize), setup = setup_native_05537795daae2f11)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_05537795daae2f11)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_05537795daae2f11)]
    fn native_05537795daae2f11(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_05537795daae2f11"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_05537795daae2f11(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_05537795DAAE2F11,
        GROUP_NAME,
        "count_rust_windows_phone_1_30_05537795daae2f11"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_05537795daae2f11)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_05537795daae2f11)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_05537795daae2f11)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_05537795daae2f11)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_05537795daae2f11)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_05537795daae2f11)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_05537795daae2f11)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_05537795daae2f11)]
    #[bench::space_run(args = (8usize), setup = setup_rust_05537795daae2f11)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_05537795daae2f11)]
    #[bench::alternating(args = (10usize), setup = setup_rust_05537795daae2f11)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_05537795daae2f11)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_05537795daae2f11)]
    fn rust_05537795daae2f11(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_05537795daae2f11"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_05537795daae2f11(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_05537795DAAE2F11,
        GROUP_NAME,
        "count_rust_windows_phone_1_30_05537795daae2f11"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_05537795daae2f11)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_05537795daae2f11)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_05537795daae2f11)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_05537795daae2f11)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_05537795daae2f11)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_05537795daae2f11)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_05537795daae2f11)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_05537795daae2f11)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_05537795daae2f11)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_05537795daae2f11)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_05537795daae2f11)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_05537795daae2f11)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_05537795daae2f11)]
    fn reference_05537795daae2f11(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_05537795daae2f11"
        );
        std::hint::black_box(result)
    }
    fn setup_native_1010d3bcb4341ced(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_1010D3BCB4341CED,
        GROUP_NAME,
        "count_pcre_windows_phone_1_30_1010d3bcb4341ced"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_1010d3bcb4341ced)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_1010d3bcb4341ced)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_1010d3bcb4341ced)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_1010d3bcb4341ced)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_1010d3bcb4341ced)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_1010d3bcb4341ced)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_1010d3bcb4341ced)]
    #[bench::zero_run(args = (7usize), setup = setup_native_1010d3bcb4341ced)]
    #[bench::space_run(args = (8usize), setup = setup_native_1010d3bcb4341ced)]
    #[bench::newline_run(args = (9usize), setup = setup_native_1010d3bcb4341ced)]
    #[bench::alternating(args = (10usize), setup = setup_native_1010d3bcb4341ced)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_1010d3bcb4341ced)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_1010d3bcb4341ced)]
    fn native_1010d3bcb4341ced(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_1010d3bcb4341ced"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1010d3bcb4341ced(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1010D3BCB4341CED,
        GROUP_NAME,
        "count_rust_windows_phone_1_30_1010d3bcb4341ced"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1010d3bcb4341ced)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1010d3bcb4341ced)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1010d3bcb4341ced)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1010d3bcb4341ced)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1010d3bcb4341ced)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1010d3bcb4341ced)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1010d3bcb4341ced)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1010d3bcb4341ced)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1010d3bcb4341ced)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1010d3bcb4341ced)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1010d3bcb4341ced)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1010d3bcb4341ced)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1010d3bcb4341ced)]
    fn rust_1010d3bcb4341ced(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1010d3bcb4341ced"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1010d3bcb4341ced(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1010D3BCB4341CED,
        GROUP_NAME,
        "count_rust_windows_phone_1_30_1010d3bcb4341ced"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1010d3bcb4341ced)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1010d3bcb4341ced)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1010d3bcb4341ced)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1010d3bcb4341ced)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1010d3bcb4341ced)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1010d3bcb4341ced)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1010d3bcb4341ced)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1010d3bcb4341ced)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1010d3bcb4341ced)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1010d3bcb4341ced)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1010d3bcb4341ced)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1010d3bcb4341ced)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1010d3bcb4341ced)]
    fn reference_1010d3bcb4341ced(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1010d3bcb4341ced"
        );
        std::hint::black_box(result)
    }
    fn setup_native_900df09f43b4d14c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_900DF09F43B4D14C,
        GROUP_NAME,
        "count_pcre_android_application_1_300_900df09f43b4d14c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_900df09f43b4d14c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_900df09f43b4d14c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_900df09f43b4d14c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_900df09f43b4d14c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_900df09f43b4d14c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_900df09f43b4d14c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_900df09f43b4d14c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_900df09f43b4d14c)]
    #[bench::space_run(args = (8usize), setup = setup_native_900df09f43b4d14c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_900df09f43b4d14c)]
    #[bench::alternating(args = (10usize), setup = setup_native_900df09f43b4d14c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_900df09f43b4d14c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_900df09f43b4d14c)]
    fn native_900df09f43b4d14c(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_900df09f43b4d14c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_900df09f43b4d14c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_900DF09F43B4D14C,
        GROUP_NAME,
        "count_rust_android_application_1_300_900df09f43b4d14c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_900df09f43b4d14c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_900df09f43b4d14c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_900df09f43b4d14c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_900df09f43b4d14c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_900df09f43b4d14c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_900df09f43b4d14c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_900df09f43b4d14c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_900df09f43b4d14c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_900df09f43b4d14c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_900df09f43b4d14c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_900df09f43b4d14c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_900df09f43b4d14c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_900df09f43b4d14c)]
    fn rust_900df09f43b4d14c(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_900df09f43b4d14c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_900df09f43b4d14c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_900DF09F43B4D14C,
        GROUP_NAME,
        "count_rust_android_application_1_300_900df09f43b4d14c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_900df09f43b4d14c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_900df09f43b4d14c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_900df09f43b4d14c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_900df09f43b4d14c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_900df09f43b4d14c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_900df09f43b4d14c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_900df09f43b4d14c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_900df09f43b4d14c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_900df09f43b4d14c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_900df09f43b4d14c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_900df09f43b4d14c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_900df09f43b4d14c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_900df09f43b4d14c)]
    fn reference_900df09f43b4d14c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_900df09f43b4d14c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ee6d5723444a1f72(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_EE6D5723444A1F72,
        GROUP_NAME,
        "count_pcre_table_references_constraint_ee6d5723444a1f72"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ee6d5723444a1f72)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ee6d5723444a1f72)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ee6d5723444a1f72)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ee6d5723444a1f72)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ee6d5723444a1f72)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ee6d5723444a1f72)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ee6d5723444a1f72)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ee6d5723444a1f72)]
    #[bench::space_run(args = (8usize), setup = setup_native_ee6d5723444a1f72)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ee6d5723444a1f72)]
    #[bench::alternating(args = (10usize), setup = setup_native_ee6d5723444a1f72)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ee6d5723444a1f72)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ee6d5723444a1f72)]
    fn native_ee6d5723444a1f72(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ee6d5723444a1f72"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ee6d5723444a1f72(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_EE6D5723444A1F72,
        GROUP_NAME,
        "count_rust_table_references_constraint_ee6d5723444a1f72"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ee6d5723444a1f72)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ee6d5723444a1f72)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ee6d5723444a1f72)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ee6d5723444a1f72)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ee6d5723444a1f72)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ee6d5723444a1f72)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ee6d5723444a1f72)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ee6d5723444a1f72)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ee6d5723444a1f72)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ee6d5723444a1f72)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ee6d5723444a1f72)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ee6d5723444a1f72)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ee6d5723444a1f72)]
    fn rust_ee6d5723444a1f72(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ee6d5723444a1f72"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ee6d5723444a1f72(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_EE6D5723444A1F72,
        GROUP_NAME,
        "count_rust_table_references_constraint_ee6d5723444a1f72"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ee6d5723444a1f72)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ee6d5723444a1f72)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ee6d5723444a1f72)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ee6d5723444a1f72)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ee6d5723444a1f72)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ee6d5723444a1f72)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ee6d5723444a1f72)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ee6d5723444a1f72)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ee6d5723444a1f72)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ee6d5723444a1f72)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ee6d5723444a1f72)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ee6d5723444a1f72)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ee6d5723444a1f72)]
    fn reference_ee6d5723444a1f72(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ee6d5723444a1f72"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_fe593ad261d79d99(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_FE593AD261D79D99,
        GROUP_NAME,
        "count_rust_href_alert_prompt_confirm_fe593ad261d79d99"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_fe593ad261d79d99)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_fe593ad261d79d99)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_fe593ad261d79d99)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_fe593ad261d79d99)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_fe593ad261d79d99)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_fe593ad261d79d99)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_fe593ad261d79d99)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_fe593ad261d79d99)]
    #[bench::space_run(args = (8usize), setup = setup_rust_fe593ad261d79d99)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_fe593ad261d79d99)]
    #[bench::alternating(args = (10usize), setup = setup_rust_fe593ad261d79d99)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_fe593ad261d79d99)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_fe593ad261d79d99)]
    fn rust_fe593ad261d79d99(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_fe593ad261d79d99"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_fe593ad261d79d99(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FE593AD261D79D99,
        GROUP_NAME,
        "count_rust_href_alert_prompt_confirm_fe593ad261d79d99"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_fe593ad261d79d99)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_fe593ad261d79d99)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_fe593ad261d79d99)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_fe593ad261d79d99)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_fe593ad261d79d99)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_fe593ad261d79d99)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_fe593ad261d79d99)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_fe593ad261d79d99)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_fe593ad261d79d99)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_fe593ad261d79d99)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_fe593ad261d79d99)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_fe593ad261d79d99)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_fe593ad261d79d99)]
    fn reference_fe593ad261d79d99(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_fe593ad261d79d99"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_980ac8a5966ad734(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_980AC8A5966AD734,
        GROUP_NAME,
        "count_rust_src_alert_prompt_confirm_980ac8a5966ad734"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_980ac8a5966ad734)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_980ac8a5966ad734)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_980ac8a5966ad734)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_980ac8a5966ad734)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_980ac8a5966ad734)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_980ac8a5966ad734)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_980ac8a5966ad734)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_980ac8a5966ad734)]
    #[bench::space_run(args = (8usize), setup = setup_rust_980ac8a5966ad734)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_980ac8a5966ad734)]
    #[bench::alternating(args = (10usize), setup = setup_rust_980ac8a5966ad734)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_980ac8a5966ad734)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_980ac8a5966ad734)]
    fn rust_980ac8a5966ad734(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_980ac8a5966ad734"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_980ac8a5966ad734(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_980AC8A5966AD734,
        GROUP_NAME,
        "count_rust_src_alert_prompt_confirm_980ac8a5966ad734"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_980ac8a5966ad734)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_980ac8a5966ad734)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_980ac8a5966ad734)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_980ac8a5966ad734)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_980ac8a5966ad734)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_980ac8a5966ad734)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_980ac8a5966ad734)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_980ac8a5966ad734)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_980ac8a5966ad734)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_980ac8a5966ad734)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_980ac8a5966ad734)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_980ac8a5966ad734)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_980ac8a5966ad734)]
    fn reference_980ac8a5966ad734(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_980ac8a5966ad734"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c67f87e65982a844(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_C67F87E65982A844, GROUP_NAME, "count_pcre_r_c67f87e65982a844")]
    #[bench::empty(args = (0usize), setup = setup_native_c67f87e65982a844)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c67f87e65982a844)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c67f87e65982a844)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c67f87e65982a844)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c67f87e65982a844)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c67f87e65982a844)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c67f87e65982a844)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c67f87e65982a844)]
    #[bench::space_run(args = (8usize), setup = setup_native_c67f87e65982a844)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c67f87e65982a844)]
    #[bench::alternating(args = (10usize), setup = setup_native_c67f87e65982a844)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c67f87e65982a844)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c67f87e65982a844)]
    fn native_c67f87e65982a844(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c67f87e65982a844"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c67f87e65982a844(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_C67F87E65982A844, GROUP_NAME, "count_rust_r_c67f87e65982a844")]
    #[bench::empty(args = (0usize), setup = setup_rust_c67f87e65982a844)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c67f87e65982a844)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c67f87e65982a844)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c67f87e65982a844)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c67f87e65982a844)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c67f87e65982a844)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c67f87e65982a844)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c67f87e65982a844)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c67f87e65982a844)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c67f87e65982a844)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c67f87e65982a844)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c67f87e65982a844)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c67f87e65982a844)]
    fn rust_c67f87e65982a844(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c67f87e65982a844"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c67f87e65982a844(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C67F87E65982A844,
        GROUP_NAME,
        "count_rust_r_c67f87e65982a844"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c67f87e65982a844)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c67f87e65982a844)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c67f87e65982a844)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c67f87e65982a844)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c67f87e65982a844)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c67f87e65982a844)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c67f87e65982a844)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c67f87e65982a844)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c67f87e65982a844)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c67f87e65982a844)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c67f87e65982a844)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c67f87e65982a844)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c67f87e65982a844)]
    fn reference_c67f87e65982a844(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c67f87e65982a844"
        );
        std::hint::black_box(result)
    }
    fn setup_native_cfbef7c7cde9140d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_CFBEF7C7CDE9140D,
        GROUP_NAME,
        "count_pcre_linux_crkey_d_d_cfbef7c7cde9140d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_cfbef7c7cde9140d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_cfbef7c7cde9140d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_cfbef7c7cde9140d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_cfbef7c7cde9140d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_cfbef7c7cde9140d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_cfbef7c7cde9140d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_cfbef7c7cde9140d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_cfbef7c7cde9140d)]
    #[bench::space_run(args = (8usize), setup = setup_native_cfbef7c7cde9140d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_cfbef7c7cde9140d)]
    #[bench::alternating(args = (10usize), setup = setup_native_cfbef7c7cde9140d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_cfbef7c7cde9140d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_cfbef7c7cde9140d)]
    fn native_cfbef7c7cde9140d(input: support::Input) -> usize {
        let result = native_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_cfbef7c7cde9140d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_cfbef7c7cde9140d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_CFBEF7C7CDE9140D,
        GROUP_NAME,
        "count_rust_linux_crkey_d_d_cfbef7c7cde9140d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_cfbef7c7cde9140d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_cfbef7c7cde9140d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_cfbef7c7cde9140d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_cfbef7c7cde9140d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_cfbef7c7cde9140d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_cfbef7c7cde9140d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_cfbef7c7cde9140d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_cfbef7c7cde9140d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_cfbef7c7cde9140d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_cfbef7c7cde9140d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_cfbef7c7cde9140d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_cfbef7c7cde9140d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_cfbef7c7cde9140d)]
    fn rust_cfbef7c7cde9140d(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_cfbef7c7cde9140d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_cfbef7c7cde9140d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CFBEF7C7CDE9140D,
        GROUP_NAME,
        "count_rust_linux_crkey_d_d_cfbef7c7cde9140d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_cfbef7c7cde9140d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_cfbef7c7cde9140d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_cfbef7c7cde9140d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_cfbef7c7cde9140d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_cfbef7c7cde9140d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_cfbef7c7cde9140d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_cfbef7c7cde9140d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_cfbef7c7cde9140d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_cfbef7c7cde9140d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_cfbef7c7cde9140d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_cfbef7c7cde9140d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_cfbef7c7cde9140d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_cfbef7c7cde9140d)]
    fn reference_cfbef7c7cde9140d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_cfbef7c7cde9140d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d05be15d5de5d650(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D05BE15D5DE5D650,
        GROUP_NAME,
        "count_pcre_fuchsia_crkey_d_d_d05be15d5de5d650"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d05be15d5de5d650)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d05be15d5de5d650)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d05be15d5de5d650)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d05be15d5de5d650)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d05be15d5de5d650)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d05be15d5de5d650)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d05be15d5de5d650)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d05be15d5de5d650)]
    #[bench::space_run(args = (8usize), setup = setup_native_d05be15d5de5d650)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d05be15d5de5d650)]
    #[bench::alternating(args = (10usize), setup = setup_native_d05be15d5de5d650)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d05be15d5de5d650)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d05be15d5de5d650)]
    fn native_d05be15d5de5d650(input: support::Input) -> usize {
        let result = native_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d05be15d5de5d650"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d05be15d5de5d650(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D05BE15D5DE5D650,
        GROUP_NAME,
        "count_rust_fuchsia_crkey_d_d_d05be15d5de5d650"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d05be15d5de5d650)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d05be15d5de5d650)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d05be15d5de5d650)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d05be15d5de5d650)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d05be15d5de5d650)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d05be15d5de5d650)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d05be15d5de5d650)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d05be15d5de5d650)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d05be15d5de5d650)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d05be15d5de5d650)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d05be15d5de5d650)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d05be15d5de5d650)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d05be15d5de5d650)]
    fn rust_d05be15d5de5d650(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d05be15d5de5d650"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d05be15d5de5d650(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D05BE15D5DE5D650,
        GROUP_NAME,
        "count_rust_fuchsia_crkey_d_d_d05be15d5de5d650"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d05be15d5de5d650)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d05be15d5de5d650)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d05be15d5de5d650)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d05be15d5de5d650)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d05be15d5de5d650)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d05be15d5de5d650)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d05be15d5de5d650)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d05be15d5de5d650)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d05be15d5de5d650)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d05be15d5de5d650)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d05be15d5de5d650)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d05be15d5de5d650)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d05be15d5de5d650)]
    fn reference_d05be15d5de5d650(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d05be15d5de5d650"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c20a558543ac2626(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_C20A558543AC2626,
        GROUP_NAME,
        "count_pcre_linux_crkey_d_d_c20a558543ac2626"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_c20a558543ac2626)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c20a558543ac2626)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c20a558543ac2626)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c20a558543ac2626)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c20a558543ac2626)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c20a558543ac2626)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c20a558543ac2626)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c20a558543ac2626)]
    #[bench::space_run(args = (8usize), setup = setup_native_c20a558543ac2626)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c20a558543ac2626)]
    #[bench::alternating(args = (10usize), setup = setup_native_c20a558543ac2626)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c20a558543ac2626)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c20a558543ac2626)]
    fn native_c20a558543ac2626(input: support::Input) -> usize {
        let result = native_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c20a558543ac2626"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c20a558543ac2626(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C20A558543AC2626,
        GROUP_NAME,
        "count_rust_linux_crkey_d_d_c20a558543ac2626"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c20a558543ac2626)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c20a558543ac2626)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c20a558543ac2626)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c20a558543ac2626)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c20a558543ac2626)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c20a558543ac2626)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c20a558543ac2626)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c20a558543ac2626)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c20a558543ac2626)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c20a558543ac2626)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c20a558543ac2626)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c20a558543ac2626)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c20a558543ac2626)]
    fn rust_c20a558543ac2626(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c20a558543ac2626"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c20a558543ac2626(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C20A558543AC2626,
        GROUP_NAME,
        "count_rust_linux_crkey_d_d_c20a558543ac2626"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c20a558543ac2626)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c20a558543ac2626)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c20a558543ac2626)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c20a558543ac2626)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c20a558543ac2626)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c20a558543ac2626)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c20a558543ac2626)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c20a558543ac2626)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c20a558543ac2626)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c20a558543ac2626)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c20a558543ac2626)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c20a558543ac2626)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c20a558543ac2626)]
    fn reference_c20a558543ac2626(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c20a558543ac2626"
        );
        std::hint::black_box(result)
    }
    fn setup_native_18045effc4dae470(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_18045EFFC4DAE470,
        GROUP_NAME,
        "count_pcre_s_i_frame_form_18045effc4dae470"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_18045effc4dae470)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_18045effc4dae470)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_18045effc4dae470)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_18045effc4dae470)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_18045effc4dae470)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_18045effc4dae470)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_18045effc4dae470)]
    #[bench::zero_run(args = (7usize), setup = setup_native_18045effc4dae470)]
    #[bench::space_run(args = (8usize), setup = setup_native_18045effc4dae470)]
    #[bench::newline_run(args = (9usize), setup = setup_native_18045effc4dae470)]
    #[bench::alternating(args = (10usize), setup = setup_native_18045effc4dae470)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_18045effc4dae470)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_18045effc4dae470)]
    fn native_18045effc4dae470(input: support::Input) -> usize {
        let result = native_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_18045effc4dae470"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_18045effc4dae470(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_18045EFFC4DAE470,
        GROUP_NAME,
        "count_rust_s_i_frame_form_18045effc4dae470"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_18045effc4dae470)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_18045effc4dae470)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_18045effc4dae470)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_18045effc4dae470)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_18045effc4dae470)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_18045effc4dae470)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_18045effc4dae470)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_18045effc4dae470)]
    #[bench::space_run(args = (8usize), setup = setup_rust_18045effc4dae470)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_18045effc4dae470)]
    #[bench::alternating(args = (10usize), setup = setup_rust_18045effc4dae470)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_18045effc4dae470)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_18045effc4dae470)]
    fn rust_18045effc4dae470(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_18045effc4dae470"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_18045effc4dae470(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_18045EFFC4DAE470,
        GROUP_NAME,
        "count_rust_s_i_frame_form_18045effc4dae470"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_18045effc4dae470)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_18045effc4dae470)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_18045effc4dae470)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_18045effc4dae470)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_18045effc4dae470)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_18045effc4dae470)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_18045effc4dae470)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_18045effc4dae470)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_18045effc4dae470)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_18045effc4dae470)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_18045effc4dae470)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_18045effc4dae470)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_18045effc4dae470)]
    fn reference_18045effc4dae470(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_18045effc4dae470"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_095e1e21f51bd7fc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_095E1E21F51BD7FC,
        GROUP_NAME,
        "count_rust_s_yes_no_s_095e1e21f51bd7fc"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_095e1e21f51bd7fc)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_095e1e21f51bd7fc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_095e1e21f51bd7fc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_095e1e21f51bd7fc)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_095e1e21f51bd7fc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_095e1e21f51bd7fc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_095e1e21f51bd7fc)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_095e1e21f51bd7fc)]
    #[bench::space_run(args = (8usize), setup = setup_rust_095e1e21f51bd7fc)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_095e1e21f51bd7fc)]
    #[bench::alternating(args = (10usize), setup = setup_rust_095e1e21f51bd7fc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_095e1e21f51bd7fc)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_095e1e21f51bd7fc)]
    fn rust_095e1e21f51bd7fc(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_095e1e21f51bd7fc"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_095e1e21f51bd7fc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_095E1E21F51BD7FC,
        GROUP_NAME,
        "count_rust_s_yes_no_s_095e1e21f51bd7fc"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_095e1e21f51bd7fc)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_095e1e21f51bd7fc)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_095e1e21f51bd7fc)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_095e1e21f51bd7fc)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_095e1e21f51bd7fc)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_095e1e21f51bd7fc)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_095e1e21f51bd7fc)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_095e1e21f51bd7fc)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_095e1e21f51bd7fc)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_095e1e21f51bd7fc)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_095e1e21f51bd7fc)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_095e1e21f51bd7fc)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_095e1e21f51bd7fc)]
    fn reference_095e1e21f51bd7fc(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_095e1e21f51bd7fc"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b1e8f6d380592200(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B1E8F6D380592200,
        GROUP_NAME,
        "count_pcre_sunos_solaris_b1e8f6d380592200"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b1e8f6d380592200)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b1e8f6d380592200)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b1e8f6d380592200)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b1e8f6d380592200)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b1e8f6d380592200)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b1e8f6d380592200)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b1e8f6d380592200)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b1e8f6d380592200)]
    #[bench::space_run(args = (8usize), setup = setup_native_b1e8f6d380592200)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b1e8f6d380592200)]
    #[bench::alternating(args = (10usize), setup = setup_native_b1e8f6d380592200)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b1e8f6d380592200)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b1e8f6d380592200)]
    fn native_b1e8f6d380592200(input: support::Input) -> usize {
        let result = native_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b1e8f6d380592200"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b1e8f6d380592200(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B1E8F6D380592200,
        GROUP_NAME,
        "count_rust_sunos_solaris_b1e8f6d380592200"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b1e8f6d380592200)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b1e8f6d380592200)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b1e8f6d380592200)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b1e8f6d380592200)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b1e8f6d380592200)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b1e8f6d380592200)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b1e8f6d380592200)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b1e8f6d380592200)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b1e8f6d380592200)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b1e8f6d380592200)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b1e8f6d380592200)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b1e8f6d380592200)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b1e8f6d380592200)]
    fn rust_b1e8f6d380592200(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b1e8f6d380592200"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b1e8f6d380592200(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B1E8F6D380592200,
        GROUP_NAME,
        "count_rust_sunos_solaris_b1e8f6d380592200"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b1e8f6d380592200)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b1e8f6d380592200)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b1e8f6d380592200)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b1e8f6d380592200)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b1e8f6d380592200)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b1e8f6d380592200)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b1e8f6d380592200)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b1e8f6d380592200)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b1e8f6d380592200)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b1e8f6d380592200)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b1e8f6d380592200)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b1e8f6d380592200)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b1e8f6d380592200)]
    fn reference_b1e8f6d380592200(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b1e8f6d380592200"
        );
        std::hint::black_box(result)
    }
    fn setup_native_bccf7a937a8a7c2d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_BCCF7A937A8A7C2D,
        GROUP_NAME,
        "count_pcre_s_p_div_h_bccf7a937a8a7c2d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_bccf7a937a8a7c2d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_bccf7a937a8a7c2d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_bccf7a937a8a7c2d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_bccf7a937a8a7c2d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_bccf7a937a8a7c2d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_bccf7a937a8a7c2d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_bccf7a937a8a7c2d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_bccf7a937a8a7c2d)]
    #[bench::space_run(args = (8usize), setup = setup_native_bccf7a937a8a7c2d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_bccf7a937a8a7c2d)]
    #[bench::alternating(args = (10usize), setup = setup_native_bccf7a937a8a7c2d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_bccf7a937a8a7c2d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_bccf7a937a8a7c2d)]
    fn native_bccf7a937a8a7c2d(input: support::Input) -> usize {
        let result = native_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_bccf7a937a8a7c2d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_bccf7a937a8a7c2d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_BCCF7A937A8A7C2D,
        GROUP_NAME,
        "count_rust_s_p_div_h_bccf7a937a8a7c2d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_bccf7a937a8a7c2d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_bccf7a937a8a7c2d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_bccf7a937a8a7c2d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_bccf7a937a8a7c2d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_bccf7a937a8a7c2d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_bccf7a937a8a7c2d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_bccf7a937a8a7c2d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_bccf7a937a8a7c2d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_bccf7a937a8a7c2d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_bccf7a937a8a7c2d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_bccf7a937a8a7c2d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_bccf7a937a8a7c2d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_bccf7a937a8a7c2d)]
    fn rust_bccf7a937a8a7c2d(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_bccf7a937a8a7c2d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_bccf7a937a8a7c2d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BCCF7A937A8A7C2D,
        GROUP_NAME,
        "count_rust_s_p_div_h_bccf7a937a8a7c2d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_bccf7a937a8a7c2d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_bccf7a937a8a7c2d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_bccf7a937a8a7c2d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_bccf7a937a8a7c2d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_bccf7a937a8a7c2d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_bccf7a937a8a7c2d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_bccf7a937a8a7c2d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_bccf7a937a8a7c2d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_bccf7a937a8a7c2d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_bccf7a937a8a7c2d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_bccf7a937a8a7c2d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_bccf7a937a8a7c2d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_bccf7a937a8a7c2d)]
    fn reference_bccf7a937a8a7c2d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_bccf7a937a8a7c2d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_aca3349b84c20cd5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_ACA3349B84C20CD5,
        GROUP_NAME,
        "count_rust_ix0_9_86_on_aca3349b84c20cd5"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_aca3349b84c20cd5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_aca3349b84c20cd5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_aca3349b84c20cd5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_aca3349b84c20cd5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_aca3349b84c20cd5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_aca3349b84c20cd5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_aca3349b84c20cd5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_aca3349b84c20cd5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_aca3349b84c20cd5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_aca3349b84c20cd5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_aca3349b84c20cd5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_aca3349b84c20cd5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_aca3349b84c20cd5)]
    fn rust_aca3349b84c20cd5(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_aca3349b84c20cd5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_aca3349b84c20cd5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_ACA3349B84C20CD5,
        GROUP_NAME,
        "count_rust_ix0_9_86_on_aca3349b84c20cd5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_aca3349b84c20cd5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_aca3349b84c20cd5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_aca3349b84c20cd5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_aca3349b84c20cd5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_aca3349b84c20cd5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_aca3349b84c20cd5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_aca3349b84c20cd5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_aca3349b84c20cd5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_aca3349b84c20cd5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_aca3349b84c20cd5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_aca3349b84c20cd5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_aca3349b84c20cd5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_aca3349b84c20cd5)]
    fn reference_aca3349b84c20cd5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_aca3349b84c20cd5"
        );
        std::hint::black_box(result)
    }
    fn setup_native_8eabf2fc34cb8bdf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_8EABF2FC34CB8BDF,
        GROUP_NAME,
        "count_pcre_s_post_get_request_8eabf2fc34cb8bdf"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_8eabf2fc34cb8bdf)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_8eabf2fc34cb8bdf)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_8eabf2fc34cb8bdf)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_8eabf2fc34cb8bdf)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_8eabf2fc34cb8bdf)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_8eabf2fc34cb8bdf)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_8eabf2fc34cb8bdf)]
    #[bench::zero_run(args = (7usize), setup = setup_native_8eabf2fc34cb8bdf)]
    #[bench::space_run(args = (8usize), setup = setup_native_8eabf2fc34cb8bdf)]
    #[bench::newline_run(args = (9usize), setup = setup_native_8eabf2fc34cb8bdf)]
    #[bench::alternating(args = (10usize), setup = setup_native_8eabf2fc34cb8bdf)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_8eabf2fc34cb8bdf)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_8eabf2fc34cb8bdf)]
    fn native_8eabf2fc34cb8bdf(input: support::Input) -> usize {
        let result = native_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_8eabf2fc34cb8bdf"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8eabf2fc34cb8bdf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8EABF2FC34CB8BDF,
        GROUP_NAME,
        "count_rust_s_post_get_request_8eabf2fc34cb8bdf"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8eabf2fc34cb8bdf)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8eabf2fc34cb8bdf)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8eabf2fc34cb8bdf)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8eabf2fc34cb8bdf)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8eabf2fc34cb8bdf)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8eabf2fc34cb8bdf)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8eabf2fc34cb8bdf)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8eabf2fc34cb8bdf)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8eabf2fc34cb8bdf)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8eabf2fc34cb8bdf)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8eabf2fc34cb8bdf)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8eabf2fc34cb8bdf)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8eabf2fc34cb8bdf)]
    fn rust_8eabf2fc34cb8bdf(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8eabf2fc34cb8bdf"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8eabf2fc34cb8bdf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8EABF2FC34CB8BDF,
        GROUP_NAME,
        "count_rust_s_post_get_request_8eabf2fc34cb8bdf"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8eabf2fc34cb8bdf)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8eabf2fc34cb8bdf)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8eabf2fc34cb8bdf)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8eabf2fc34cb8bdf)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8eabf2fc34cb8bdf)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8eabf2fc34cb8bdf)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8eabf2fc34cb8bdf)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8eabf2fc34cb8bdf)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8eabf2fc34cb8bdf)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8eabf2fc34cb8bdf)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8eabf2fc34cb8bdf)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8eabf2fc34cb8bdf)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8eabf2fc34cb8bdf)]
    fn reference_8eabf2fc34cb8bdf(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8eabf2fc34cb8bdf"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_876cddd97ee19a12(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_876CDDD97EE19A12,
        GROUP_NAME,
        "count_rust_fmgpon_loid_s_s_876cddd97ee19a12"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_876cddd97ee19a12)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_876cddd97ee19a12)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_876cddd97ee19a12)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_876cddd97ee19a12)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_876cddd97ee19a12)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_876cddd97ee19a12)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_876cddd97ee19a12)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_876cddd97ee19a12)]
    #[bench::space_run(args = (8usize), setup = setup_rust_876cddd97ee19a12)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_876cddd97ee19a12)]
    #[bench::alternating(args = (10usize), setup = setup_rust_876cddd97ee19a12)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_876cddd97ee19a12)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_876cddd97ee19a12)]
    fn rust_876cddd97ee19a12(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_876cddd97ee19a12"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_876cddd97ee19a12(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_876CDDD97EE19A12,
        GROUP_NAME,
        "count_rust_fmgpon_loid_s_s_876cddd97ee19a12"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_876cddd97ee19a12)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_876cddd97ee19a12)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_876cddd97ee19a12)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_876cddd97ee19a12)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_876cddd97ee19a12)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_876cddd97ee19a12)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_876cddd97ee19a12)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_876cddd97ee19a12)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_876cddd97ee19a12)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_876cddd97ee19a12)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_876cddd97ee19a12)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_876cddd97ee19a12)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_876cddd97ee19a12)]
    fn reference_876cddd97ee19a12(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_876cddd97ee19a12"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9a0d0d84c115c704(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9A0D0D84C115C704,
        GROUP_NAME,
        "count_rust_apis_s_s_2e_9a0d0d84c115c704"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9a0d0d84c115c704)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9a0d0d84c115c704)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9a0d0d84c115c704)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9a0d0d84c115c704)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9a0d0d84c115c704)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9a0d0d84c115c704)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9a0d0d84c115c704)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9a0d0d84c115c704)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9a0d0d84c115c704)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9a0d0d84c115c704)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9a0d0d84c115c704)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9a0d0d84c115c704)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9a0d0d84c115c704)]
    fn rust_9a0d0d84c115c704(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9a0d0d84c115c704"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9a0d0d84c115c704(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9A0D0D84C115C704,
        GROUP_NAME,
        "count_rust_apis_s_s_2e_9a0d0d84c115c704"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9a0d0d84c115c704)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9a0d0d84c115c704)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9a0d0d84c115c704)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9a0d0d84c115c704)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9a0d0d84c115c704)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9a0d0d84c115c704)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9a0d0d84c115c704)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9a0d0d84c115c704)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9a0d0d84c115c704)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9a0d0d84c115c704)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9a0d0d84c115c704)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9a0d0d84c115c704)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9a0d0d84c115c704)]
    fn reference_9a0d0d84c115c704(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9a0d0d84c115c704"
        );
        std::hint::black_box(result)
    }
    fn setup_native_de1ec844c78d1e20(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_DE1EC844C78D1E20,
        GROUP_NAME,
        "count_pcre_s_script_s_grab_de1ec844c78d1e20"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_de1ec844c78d1e20)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_de1ec844c78d1e20)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_de1ec844c78d1e20)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_de1ec844c78d1e20)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_de1ec844c78d1e20)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_de1ec844c78d1e20)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_de1ec844c78d1e20)]
    #[bench::zero_run(args = (7usize), setup = setup_native_de1ec844c78d1e20)]
    #[bench::space_run(args = (8usize), setup = setup_native_de1ec844c78d1e20)]
    #[bench::newline_run(args = (9usize), setup = setup_native_de1ec844c78d1e20)]
    #[bench::alternating(args = (10usize), setup = setup_native_de1ec844c78d1e20)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_de1ec844c78d1e20)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_de1ec844c78d1e20)]
    fn native_de1ec844c78d1e20(input: support::Input) -> usize {
        let result = native_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_de1ec844c78d1e20"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_de1ec844c78d1e20(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_DE1EC844C78D1E20,
        GROUP_NAME,
        "count_rust_s_script_s_grab_de1ec844c78d1e20"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_de1ec844c78d1e20)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_de1ec844c78d1e20)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_de1ec844c78d1e20)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_de1ec844c78d1e20)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_de1ec844c78d1e20)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_de1ec844c78d1e20)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_de1ec844c78d1e20)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_de1ec844c78d1e20)]
    #[bench::space_run(args = (8usize), setup = setup_rust_de1ec844c78d1e20)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_de1ec844c78d1e20)]
    #[bench::alternating(args = (10usize), setup = setup_rust_de1ec844c78d1e20)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_de1ec844c78d1e20)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_de1ec844c78d1e20)]
    fn rust_de1ec844c78d1e20(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_de1ec844c78d1e20"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_de1ec844c78d1e20(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DE1EC844C78D1E20,
        GROUP_NAME,
        "count_rust_s_script_s_grab_de1ec844c78d1e20"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_de1ec844c78d1e20)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_de1ec844c78d1e20)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_de1ec844c78d1e20)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_de1ec844c78d1e20)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_de1ec844c78d1e20)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_de1ec844c78d1e20)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_de1ec844c78d1e20)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_de1ec844c78d1e20)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_de1ec844c78d1e20)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_de1ec844c78d1e20)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_de1ec844c78d1e20)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_de1ec844c78d1e20)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_de1ec844c78d1e20)]
    fn reference_de1ec844c78d1e20(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_de1ec844c78d1e20"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1cb5d22f6f3615c6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1CB5D22F6F3615C6,
        GROUP_NAME,
        "count_rust_https_github_tar_zip_1cb5d22f6f3615c6"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1cb5d22f6f3615c6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1cb5d22f6f3615c6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1cb5d22f6f3615c6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1cb5d22f6f3615c6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1cb5d22f6f3615c6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1cb5d22f6f3615c6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1cb5d22f6f3615c6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1cb5d22f6f3615c6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1cb5d22f6f3615c6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1cb5d22f6f3615c6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1cb5d22f6f3615c6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1cb5d22f6f3615c6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1cb5d22f6f3615c6)]
    fn rust_1cb5d22f6f3615c6(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1cb5d22f6f3615c6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1cb5d22f6f3615c6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1CB5D22F6F3615C6,
        GROUP_NAME,
        "count_rust_https_github_tar_zip_1cb5d22f6f3615c6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1cb5d22f6f3615c6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1cb5d22f6f3615c6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1cb5d22f6f3615c6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1cb5d22f6f3615c6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1cb5d22f6f3615c6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1cb5d22f6f3615c6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1cb5d22f6f3615c6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1cb5d22f6f3615c6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1cb5d22f6f3615c6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1cb5d22f6f3615c6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1cb5d22f6f3615c6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1cb5d22f6f3615c6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1cb5d22f6f3615c6)]
    fn reference_1cb5d22f6f3615c6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1cb5d22f6f3615c6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1531dbb965766832(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1531DBB965766832,
        GROUP_NAME,
        "count_rust_win_dows_nt_1531dbb965766832"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1531dbb965766832)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1531dbb965766832)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1531dbb965766832)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1531dbb965766832)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1531dbb965766832)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1531dbb965766832)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1531dbb965766832)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1531dbb965766832)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1531dbb965766832)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1531dbb965766832)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1531dbb965766832)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1531dbb965766832)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1531dbb965766832)]
    fn rust_1531dbb965766832(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1531dbb965766832"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1531dbb965766832(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1531DBB965766832,
        GROUP_NAME,
        "count_rust_win_dows_nt_1531dbb965766832"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1531dbb965766832)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1531dbb965766832)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1531dbb965766832)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1531dbb965766832)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1531dbb965766832)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1531dbb965766832)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1531dbb965766832)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1531dbb965766832)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1531dbb965766832)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1531dbb965766832)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1531dbb965766832)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1531dbb965766832)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1531dbb965766832)]
    fn reference_1531dbb965766832(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1531dbb965766832"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_365a7bfea82b2b06(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_365A7BFEA82B2B06,
        GROUP_NAME,
        "count_rust_mac_os_x_mach_365a7bfea82b2b06"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_365a7bfea82b2b06)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_365a7bfea82b2b06)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_365a7bfea82b2b06)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_365a7bfea82b2b06)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_365a7bfea82b2b06)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_365a7bfea82b2b06)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_365a7bfea82b2b06)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_365a7bfea82b2b06)]
    #[bench::space_run(args = (8usize), setup = setup_rust_365a7bfea82b2b06)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_365a7bfea82b2b06)]
    #[bench::alternating(args = (10usize), setup = setup_rust_365a7bfea82b2b06)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_365a7bfea82b2b06)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_365a7bfea82b2b06)]
    fn rust_365a7bfea82b2b06(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_365a7bfea82b2b06"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_365a7bfea82b2b06(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_365A7BFEA82B2B06,
        GROUP_NAME,
        "count_rust_mac_os_x_mach_365a7bfea82b2b06"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_365a7bfea82b2b06)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_365a7bfea82b2b06)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_365a7bfea82b2b06)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_365a7bfea82b2b06)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_365a7bfea82b2b06)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_365a7bfea82b2b06)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_365a7bfea82b2b06)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_365a7bfea82b2b06)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_365a7bfea82b2b06)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_365a7bfea82b2b06)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_365a7bfea82b2b06)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_365a7bfea82b2b06)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_365a7bfea82b2b06)]
    fn reference_365a7bfea82b2b06(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_365a7bfea82b2b06"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_49ce46fd27c9d65b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_49CE46FD27C9D65B,
        GROUP_NAME,
        "count_rust_mac_os_x_mach_49ce46fd27c9d65b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_49ce46fd27c9d65b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_49ce46fd27c9d65b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_49ce46fd27c9d65b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_49ce46fd27c9d65b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_49ce46fd27c9d65b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_49ce46fd27c9d65b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_49ce46fd27c9d65b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_49ce46fd27c9d65b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_49ce46fd27c9d65b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_49ce46fd27c9d65b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_49ce46fd27c9d65b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_49ce46fd27c9d65b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_49ce46fd27c9d65b)]
    fn rust_49ce46fd27c9d65b(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_49ce46fd27c9d65b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_49ce46fd27c9d65b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_49CE46FD27C9D65B,
        GROUP_NAME,
        "count_rust_mac_os_x_mach_49ce46fd27c9d65b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_49ce46fd27c9d65b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_49ce46fd27c9d65b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_49ce46fd27c9d65b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_49ce46fd27c9d65b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_49ce46fd27c9d65b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_49ce46fd27c9d65b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_49ce46fd27c9d65b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_49ce46fd27c9d65b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_49ce46fd27c9d65b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_49ce46fd27c9d65b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_49ce46fd27c9d65b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_49ce46fd27c9d65b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_49ce46fd27c9d65b)]
    fn reference_49ce46fd27c9d65b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_49ce46fd27c9d65b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_60b3a9ec46bdc9fd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_60B3A9EC46BDC9FD,
        GROUP_NAME,
        "count_rust_mac_os_x_mach_60b3a9ec46bdc9fd"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_60b3a9ec46bdc9fd)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_60b3a9ec46bdc9fd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_60b3a9ec46bdc9fd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_60b3a9ec46bdc9fd)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_60b3a9ec46bdc9fd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_60b3a9ec46bdc9fd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_60b3a9ec46bdc9fd)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_60b3a9ec46bdc9fd)]
    #[bench::space_run(args = (8usize), setup = setup_rust_60b3a9ec46bdc9fd)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_60b3a9ec46bdc9fd)]
    #[bench::alternating(args = (10usize), setup = setup_rust_60b3a9ec46bdc9fd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_60b3a9ec46bdc9fd)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_60b3a9ec46bdc9fd)]
    fn rust_60b3a9ec46bdc9fd(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_60b3a9ec46bdc9fd"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_60b3a9ec46bdc9fd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_60B3A9EC46BDC9FD,
        GROUP_NAME,
        "count_rust_mac_os_x_mach_60b3a9ec46bdc9fd"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_60b3a9ec46bdc9fd)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_60b3a9ec46bdc9fd)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_60b3a9ec46bdc9fd)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_60b3a9ec46bdc9fd)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_60b3a9ec46bdc9fd)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_60b3a9ec46bdc9fd)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_60b3a9ec46bdc9fd)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_60b3a9ec46bdc9fd)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_60b3a9ec46bdc9fd)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_60b3a9ec46bdc9fd)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_60b3a9ec46bdc9fd)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_60b3a9ec46bdc9fd)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_60b3a9ec46bdc9fd)]
    fn reference_60b3a9ec46bdc9fd(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_60b3a9ec46bdc9fd"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7a8ab902dd8b00f0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7A8AB902DD8B00F0,
        GROUP_NAME,
        "count_rust_mac_os_x_mach_7a8ab902dd8b00f0"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7a8ab902dd8b00f0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7a8ab902dd8b00f0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7a8ab902dd8b00f0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7a8ab902dd8b00f0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7a8ab902dd8b00f0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7a8ab902dd8b00f0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7a8ab902dd8b00f0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7a8ab902dd8b00f0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7a8ab902dd8b00f0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7a8ab902dd8b00f0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7a8ab902dd8b00f0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7a8ab902dd8b00f0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7a8ab902dd8b00f0)]
    fn rust_7a8ab902dd8b00f0(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7a8ab902dd8b00f0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7a8ab902dd8b00f0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7A8AB902DD8B00F0,
        GROUP_NAME,
        "count_rust_mac_os_x_mach_7a8ab902dd8b00f0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7a8ab902dd8b00f0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7a8ab902dd8b00f0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7a8ab902dd8b00f0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7a8ab902dd8b00f0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7a8ab902dd8b00f0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7a8ab902dd8b00f0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7a8ab902dd8b00f0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7a8ab902dd8b00f0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7a8ab902dd8b00f0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7a8ab902dd8b00f0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7a8ab902dd8b00f0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7a8ab902dd8b00f0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7a8ab902dd8b00f0)]
    fn reference_7a8ab902dd8b00f0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7a8ab902dd8b00f0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_89ff0f2b33aa6a77(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_89FF0F2B33AA6A77,
        GROUP_NAME,
        "count_rust_mac_os_x_mach_89ff0f2b33aa6a77"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_89ff0f2b33aa6a77)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_89ff0f2b33aa6a77)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_89ff0f2b33aa6a77)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_89ff0f2b33aa6a77)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_89ff0f2b33aa6a77)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_89ff0f2b33aa6a77)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_89ff0f2b33aa6a77)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_89ff0f2b33aa6a77)]
    #[bench::space_run(args = (8usize), setup = setup_rust_89ff0f2b33aa6a77)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_89ff0f2b33aa6a77)]
    #[bench::alternating(args = (10usize), setup = setup_rust_89ff0f2b33aa6a77)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_89ff0f2b33aa6a77)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_89ff0f2b33aa6a77)]
    fn rust_89ff0f2b33aa6a77(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_89ff0f2b33aa6a77"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_89ff0f2b33aa6a77(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_89FF0F2B33AA6A77,
        GROUP_NAME,
        "count_rust_mac_os_x_mach_89ff0f2b33aa6a77"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_89ff0f2b33aa6a77)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_89ff0f2b33aa6a77)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_89ff0f2b33aa6a77)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_89ff0f2b33aa6a77)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_89ff0f2b33aa6a77)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_89ff0f2b33aa6a77)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_89ff0f2b33aa6a77)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_89ff0f2b33aa6a77)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_89ff0f2b33aa6a77)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_89ff0f2b33aa6a77)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_89ff0f2b33aa6a77)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_89ff0f2b33aa6a77)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_89ff0f2b33aa6a77)]
    fn reference_89ff0f2b33aa6a77(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_89ff0f2b33aa6a77"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_944637e1c2a41d92(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_944637E1C2A41D92,
        GROUP_NAME,
        "count_rust_mac_os_x_mach_944637e1c2a41d92"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_944637e1c2a41d92)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_944637e1c2a41d92)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_944637e1c2a41d92)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_944637e1c2a41d92)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_944637e1c2a41d92)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_944637e1c2a41d92)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_944637e1c2a41d92)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_944637e1c2a41d92)]
    #[bench::space_run(args = (8usize), setup = setup_rust_944637e1c2a41d92)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_944637e1c2a41d92)]
    #[bench::alternating(args = (10usize), setup = setup_rust_944637e1c2a41d92)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_944637e1c2a41d92)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_944637e1c2a41d92)]
    fn rust_944637e1c2a41d92(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_944637e1c2a41d92"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_944637e1c2a41d92(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_944637E1C2A41D92,
        GROUP_NAME,
        "count_rust_mac_os_x_mach_944637e1c2a41d92"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_944637e1c2a41d92)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_944637e1c2a41d92)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_944637e1c2a41d92)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_944637e1c2a41d92)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_944637e1c2a41d92)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_944637e1c2a41d92)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_944637e1c2a41d92)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_944637e1c2a41d92)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_944637e1c2a41d92)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_944637e1c2a41d92)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_944637e1c2a41d92)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_944637e1c2a41d92)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_944637e1c2a41d92)]
    fn reference_944637e1c2a41d92(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_944637e1c2a41d92"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_adcb7805139d005c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_ADCB7805139D005C,
        GROUP_NAME,
        "count_rust_mac_os_x_mach_adcb7805139d005c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_adcb7805139d005c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_adcb7805139d005c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_adcb7805139d005c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_adcb7805139d005c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_adcb7805139d005c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_adcb7805139d005c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_adcb7805139d005c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_adcb7805139d005c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_adcb7805139d005c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_adcb7805139d005c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_adcb7805139d005c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_adcb7805139d005c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_adcb7805139d005c)]
    fn rust_adcb7805139d005c(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_adcb7805139d005c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_adcb7805139d005c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_ADCB7805139D005C,
        GROUP_NAME,
        "count_rust_mac_os_x_mach_adcb7805139d005c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_adcb7805139d005c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_adcb7805139d005c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_adcb7805139d005c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_adcb7805139d005c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_adcb7805139d005c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_adcb7805139d005c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_adcb7805139d005c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_adcb7805139d005c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_adcb7805139d005c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_adcb7805139d005c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_adcb7805139d005c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_adcb7805139d005c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_adcb7805139d005c)]
    fn reference_adcb7805139d005c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_adcb7805139d005c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_df0ca6d765cbc529(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_DF0CA6D765CBC529,
        GROUP_NAME,
        "count_rust_mac_os_x_mach_df0ca6d765cbc529"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_df0ca6d765cbc529)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_df0ca6d765cbc529)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_df0ca6d765cbc529)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_df0ca6d765cbc529)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_df0ca6d765cbc529)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_df0ca6d765cbc529)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_df0ca6d765cbc529)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_df0ca6d765cbc529)]
    #[bench::space_run(args = (8usize), setup = setup_rust_df0ca6d765cbc529)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_df0ca6d765cbc529)]
    #[bench::alternating(args = (10usize), setup = setup_rust_df0ca6d765cbc529)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_df0ca6d765cbc529)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_df0ca6d765cbc529)]
    fn rust_df0ca6d765cbc529(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_df0ca6d765cbc529"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_df0ca6d765cbc529(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DF0CA6D765CBC529,
        GROUP_NAME,
        "count_rust_mac_os_x_mach_df0ca6d765cbc529"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_df0ca6d765cbc529)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_df0ca6d765cbc529)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_df0ca6d765cbc529)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_df0ca6d765cbc529)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_df0ca6d765cbc529)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_df0ca6d765cbc529)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_df0ca6d765cbc529)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_df0ca6d765cbc529)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_df0ca6d765cbc529)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_df0ca6d765cbc529)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_df0ca6d765cbc529)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_df0ca6d765cbc529)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_df0ca6d765cbc529)]
    fn reference_df0ca6d765cbc529(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_df0ca6d765cbc529"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7055bdb21f17a258(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7055BDB21F17A258,
        GROUP_NAME,
        "count_rust_win_dows_39m_7055bdb21f17a258"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7055bdb21f17a258)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7055bdb21f17a258)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7055bdb21f17a258)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7055bdb21f17a258)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7055bdb21f17a258)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7055bdb21f17a258)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7055bdb21f17a258)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7055bdb21f17a258)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7055bdb21f17a258)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7055bdb21f17a258)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7055bdb21f17a258)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7055bdb21f17a258)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7055bdb21f17a258)]
    fn rust_7055bdb21f17a258(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7055bdb21f17a258"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7055bdb21f17a258(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7055BDB21F17A258,
        GROUP_NAME,
        "count_rust_win_dows_39m_7055bdb21f17a258"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7055bdb21f17a258)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7055bdb21f17a258)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7055bdb21f17a258)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7055bdb21f17a258)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7055bdb21f17a258)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7055bdb21f17a258)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7055bdb21f17a258)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7055bdb21f17a258)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7055bdb21f17a258)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7055bdb21f17a258)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7055bdb21f17a258)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7055bdb21f17a258)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7055bdb21f17a258)]
    fn reference_7055bdb21f17a258(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7055bdb21f17a258"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_388b1986c652cb6e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_388B1986C652CB6E,
        GROUP_NAME,
        "count_rust_win_dows_m_ee_388b1986c652cb6e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_388b1986c652cb6e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_388b1986c652cb6e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_388b1986c652cb6e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_388b1986c652cb6e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_388b1986c652cb6e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_388b1986c652cb6e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_388b1986c652cb6e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_388b1986c652cb6e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_388b1986c652cb6e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_388b1986c652cb6e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_388b1986c652cb6e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_388b1986c652cb6e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_388b1986c652cb6e)]
    fn rust_388b1986c652cb6e(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_388b1986c652cb6e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_388b1986c652cb6e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_388B1986C652CB6E,
        GROUP_NAME,
        "count_rust_win_dows_m_ee_388b1986c652cb6e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_388b1986c652cb6e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_388b1986c652cb6e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_388b1986c652cb6e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_388b1986c652cb6e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_388b1986c652cb6e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_388b1986c652cb6e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_388b1986c652cb6e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_388b1986c652cb6e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_388b1986c652cb6e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_388b1986c652cb6e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_388b1986c652cb6e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_388b1986c652cb6e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_388b1986c652cb6e)]
    fn reference_388b1986c652cb6e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_388b1986c652cb6e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b2ad305ba7a22880(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B2AD305BA7A22880,
        GROUP_NAME,
        "count_rust_win_dows_16_b2ad305ba7a22880"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b2ad305ba7a22880)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b2ad305ba7a22880)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b2ad305ba7a22880)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b2ad305ba7a22880)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b2ad305ba7a22880)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b2ad305ba7a22880)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b2ad305ba7a22880)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b2ad305ba7a22880)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b2ad305ba7a22880)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b2ad305ba7a22880)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b2ad305ba7a22880)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b2ad305ba7a22880)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b2ad305ba7a22880)]
    fn rust_b2ad305ba7a22880(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b2ad305ba7a22880"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b2ad305ba7a22880(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B2AD305BA7A22880,
        GROUP_NAME,
        "count_rust_win_dows_16_b2ad305ba7a22880"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b2ad305ba7a22880)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b2ad305ba7a22880)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b2ad305ba7a22880)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b2ad305ba7a22880)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b2ad305ba7a22880)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b2ad305ba7a22880)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b2ad305ba7a22880)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b2ad305ba7a22880)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b2ad305ba7a22880)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b2ad305ba7a22880)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b2ad305ba7a22880)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b2ad305ba7a22880)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b2ad305ba7a22880)]
    fn reference_b2ad305ba7a22880(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b2ad305ba7a22880"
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
                criterion::BenchmarkId::new(NATIVE_05537795DAAE2F11.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_05537795daae2f11(regime);
                    bencher.iter(|| native_05537795daae2f11(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_05537795DAAE2F11.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_05537795daae2f11(regime);
                    bencher.iter(|| rust_05537795daae2f11(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_05537795DAAE2F11.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_05537795daae2f11(regime);
                    bencher.iter(|| reference_05537795daae2f11(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_1010D3BCB4341CED.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_1010d3bcb4341ced(regime);
                    bencher.iter(|| native_1010d3bcb4341ced(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1010D3BCB4341CED.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1010d3bcb4341ced(regime);
                    bencher.iter(|| rust_1010d3bcb4341ced(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1010D3BCB4341CED.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1010d3bcb4341ced(regime);
                    bencher.iter(|| reference_1010d3bcb4341ced(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_900DF09F43B4D14C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_900df09f43b4d14c(regime);
                    bencher.iter(|| native_900df09f43b4d14c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_900DF09F43B4D14C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_900df09f43b4d14c(regime);
                    bencher.iter(|| rust_900df09f43b4d14c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_900DF09F43B4D14C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_900df09f43b4d14c(regime);
                    bencher.iter(|| reference_900df09f43b4d14c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_EE6D5723444A1F72.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ee6d5723444a1f72(regime);
                    bencher.iter(|| native_ee6d5723444a1f72(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_EE6D5723444A1F72.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ee6d5723444a1f72(regime);
                    bencher.iter(|| rust_ee6d5723444a1f72(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_EE6D5723444A1F72.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ee6d5723444a1f72(regime);
                    bencher.iter(|| reference_ee6d5723444a1f72(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FE593AD261D79D99.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_fe593ad261d79d99(regime);
                    bencher.iter(|| rust_fe593ad261d79d99(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FE593AD261D79D99.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_fe593ad261d79d99(regime);
                    bencher.iter(|| reference_fe593ad261d79d99(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_980AC8A5966AD734.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_980ac8a5966ad734(regime);
                    bencher.iter(|| rust_980ac8a5966ad734(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_980AC8A5966AD734.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_980ac8a5966ad734(regime);
                    bencher.iter(|| reference_980ac8a5966ad734(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C67F87E65982A844.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c67f87e65982a844(regime);
                    bencher.iter(|| native_c67f87e65982a844(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C67F87E65982A844.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c67f87e65982a844(regime);
                    bencher.iter(|| rust_c67f87e65982a844(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C67F87E65982A844.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c67f87e65982a844(regime);
                    bencher.iter(|| reference_c67f87e65982a844(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_CFBEF7C7CDE9140D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_cfbef7c7cde9140d(regime);
                    bencher.iter(|| native_cfbef7c7cde9140d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CFBEF7C7CDE9140D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_cfbef7c7cde9140d(regime);
                    bencher.iter(|| rust_cfbef7c7cde9140d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CFBEF7C7CDE9140D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_cfbef7c7cde9140d(regime);
                    bencher.iter(|| reference_cfbef7c7cde9140d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D05BE15D5DE5D650.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d05be15d5de5d650(regime);
                    bencher.iter(|| native_d05be15d5de5d650(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D05BE15D5DE5D650.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d05be15d5de5d650(regime);
                    bencher.iter(|| rust_d05be15d5de5d650(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D05BE15D5DE5D650.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d05be15d5de5d650(regime);
                    bencher.iter(|| reference_d05be15d5de5d650(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C20A558543AC2626.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c20a558543ac2626(regime);
                    bencher.iter(|| native_c20a558543ac2626(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C20A558543AC2626.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c20a558543ac2626(regime);
                    bencher.iter(|| rust_c20a558543ac2626(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C20A558543AC2626.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c20a558543ac2626(regime);
                    bencher.iter(|| reference_c20a558543ac2626(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_18045EFFC4DAE470.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_18045effc4dae470(regime);
                    bencher.iter(|| native_18045effc4dae470(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_18045EFFC4DAE470.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_18045effc4dae470(regime);
                    bencher.iter(|| rust_18045effc4dae470(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_18045EFFC4DAE470.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_18045effc4dae470(regime);
                    bencher.iter(|| reference_18045effc4dae470(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_095E1E21F51BD7FC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_095e1e21f51bd7fc(regime);
                    bencher.iter(|| rust_095e1e21f51bd7fc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_095E1E21F51BD7FC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_095e1e21f51bd7fc(regime);
                    bencher.iter(|| reference_095e1e21f51bd7fc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B1E8F6D380592200.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b1e8f6d380592200(regime);
                    bencher.iter(|| native_b1e8f6d380592200(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B1E8F6D380592200.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b1e8f6d380592200(regime);
                    bencher.iter(|| rust_b1e8f6d380592200(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B1E8F6D380592200.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b1e8f6d380592200(regime);
                    bencher.iter(|| reference_b1e8f6d380592200(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_BCCF7A937A8A7C2D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_bccf7a937a8a7c2d(regime);
                    bencher.iter(|| native_bccf7a937a8a7c2d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BCCF7A937A8A7C2D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_bccf7a937a8a7c2d(regime);
                    bencher.iter(|| rust_bccf7a937a8a7c2d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BCCF7A937A8A7C2D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_bccf7a937a8a7c2d(regime);
                    bencher.iter(|| reference_bccf7a937a8a7c2d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_ACA3349B84C20CD5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_aca3349b84c20cd5(regime);
                    bencher.iter(|| rust_aca3349b84c20cd5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_ACA3349B84C20CD5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_aca3349b84c20cd5(regime);
                    bencher.iter(|| reference_aca3349b84c20cd5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_8EABF2FC34CB8BDF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_8eabf2fc34cb8bdf(regime);
                    bencher.iter(|| native_8eabf2fc34cb8bdf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8EABF2FC34CB8BDF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8eabf2fc34cb8bdf(regime);
                    bencher.iter(|| rust_8eabf2fc34cb8bdf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8EABF2FC34CB8BDF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8eabf2fc34cb8bdf(regime);
                    bencher.iter(|| reference_8eabf2fc34cb8bdf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_876CDDD97EE19A12.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_876cddd97ee19a12(regime);
                    bencher.iter(|| rust_876cddd97ee19a12(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_876CDDD97EE19A12.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_876cddd97ee19a12(regime);
                    bencher.iter(|| reference_876cddd97ee19a12(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9A0D0D84C115C704.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9a0d0d84c115c704(regime);
                    bencher.iter(|| rust_9a0d0d84c115c704(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9A0D0D84C115C704.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9a0d0d84c115c704(regime);
                    bencher.iter(|| reference_9a0d0d84c115c704(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_DE1EC844C78D1E20.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_de1ec844c78d1e20(regime);
                    bencher.iter(|| native_de1ec844c78d1e20(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DE1EC844C78D1E20.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_de1ec844c78d1e20(regime);
                    bencher.iter(|| rust_de1ec844c78d1e20(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DE1EC844C78D1E20.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_de1ec844c78d1e20(regime);
                    bencher.iter(|| reference_de1ec844c78d1e20(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1CB5D22F6F3615C6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1cb5d22f6f3615c6(regime);
                    bencher.iter(|| rust_1cb5d22f6f3615c6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1CB5D22F6F3615C6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1cb5d22f6f3615c6(regime);
                    bencher.iter(|| reference_1cb5d22f6f3615c6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1531DBB965766832.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1531dbb965766832(regime);
                    bencher.iter(|| rust_1531dbb965766832(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1531DBB965766832.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1531dbb965766832(regime);
                    bencher.iter(|| reference_1531dbb965766832(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_365A7BFEA82B2B06.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_365a7bfea82b2b06(regime);
                    bencher.iter(|| rust_365a7bfea82b2b06(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_365A7BFEA82B2B06.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_365a7bfea82b2b06(regime);
                    bencher.iter(|| reference_365a7bfea82b2b06(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_49CE46FD27C9D65B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_49ce46fd27c9d65b(regime);
                    bencher.iter(|| rust_49ce46fd27c9d65b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_49CE46FD27C9D65B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_49ce46fd27c9d65b(regime);
                    bencher.iter(|| reference_49ce46fd27c9d65b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_60B3A9EC46BDC9FD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_60b3a9ec46bdc9fd(regime);
                    bencher.iter(|| rust_60b3a9ec46bdc9fd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_60B3A9EC46BDC9FD.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_60b3a9ec46bdc9fd(regime);
                    bencher.iter(|| reference_60b3a9ec46bdc9fd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7A8AB902DD8B00F0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7a8ab902dd8b00f0(regime);
                    bencher.iter(|| rust_7a8ab902dd8b00f0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7A8AB902DD8B00F0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7a8ab902dd8b00f0(regime);
                    bencher.iter(|| reference_7a8ab902dd8b00f0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_89FF0F2B33AA6A77.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_89ff0f2b33aa6a77(regime);
                    bencher.iter(|| rust_89ff0f2b33aa6a77(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_89FF0F2B33AA6A77.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_89ff0f2b33aa6a77(regime);
                    bencher.iter(|| reference_89ff0f2b33aa6a77(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_944637E1C2A41D92.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_944637e1c2a41d92(regime);
                    bencher.iter(|| rust_944637e1c2a41d92(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_944637E1C2A41D92.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_944637e1c2a41d92(regime);
                    bencher.iter(|| reference_944637e1c2a41d92(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_ADCB7805139D005C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_adcb7805139d005c(regime);
                    bencher.iter(|| rust_adcb7805139d005c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_ADCB7805139D005C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_adcb7805139d005c(regime);
                    bencher.iter(|| reference_adcb7805139d005c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DF0CA6D765CBC529.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_df0ca6d765cbc529(regime);
                    bencher.iter(|| rust_df0ca6d765cbc529(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DF0CA6D765CBC529.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_df0ca6d765cbc529(regime);
                    bencher.iter(|| reference_df0ca6d765cbc529(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7055BDB21F17A258.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7055bdb21f17a258(regime);
                    bencher.iter(|| rust_7055bdb21f17a258(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7055BDB21F17A258.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7055bdb21f17a258(regime);
                    bencher.iter(|| reference_7055bdb21f17a258(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_388B1986C652CB6E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_388b1986c652cb6e(regime);
                    bencher.iter(|| rust_388b1986c652cb6e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_388B1986C652CB6E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_388b1986c652cb6e(regime);
                    bencher.iter(|| reference_388b1986c652cb6e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B2AD305BA7A22880.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b2ad305ba7a22880(regime);
                    bencher.iter(|| rust_b2ad305ba7a22880(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B2AD305BA7A22880.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b2ad305ba7a22880(regime);
                    bencher.iter(|| reference_b2ad305ba7a22880(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_05537795DAAE2F11 , RUST_05537795DAAE2F11 , REFERENCE_05537795DAAE2F11 , NATIVE_1010D3BCB4341CED , RUST_1010D3BCB4341CED , REFERENCE_1010D3BCB4341CED , NATIVE_900DF09F43B4D14C , RUST_900DF09F43B4D14C , REFERENCE_900DF09F43B4D14C , NATIVE_EE6D5723444A1F72 , RUST_EE6D5723444A1F72 , REFERENCE_EE6D5723444A1F72 , RUST_FE593AD261D79D99 , REFERENCE_FE593AD261D79D99 , RUST_980AC8A5966AD734 , REFERENCE_980AC8A5966AD734 , NATIVE_C67F87E65982A844 , RUST_C67F87E65982A844 , REFERENCE_C67F87E65982A844 , NATIVE_CFBEF7C7CDE9140D , RUST_CFBEF7C7CDE9140D , REFERENCE_CFBEF7C7CDE9140D , NATIVE_D05BE15D5DE5D650 , RUST_D05BE15D5DE5D650 , REFERENCE_D05BE15D5DE5D650 , NATIVE_C20A558543AC2626 , RUST_C20A558543AC2626 , REFERENCE_C20A558543AC2626 , NATIVE_18045EFFC4DAE470 , RUST_18045EFFC4DAE470 , REFERENCE_18045EFFC4DAE470 , RUST_095E1E21F51BD7FC , REFERENCE_095E1E21F51BD7FC , NATIVE_B1E8F6D380592200 , RUST_B1E8F6D380592200 , REFERENCE_B1E8F6D380592200 , NATIVE_BCCF7A937A8A7C2D , RUST_BCCF7A937A8A7C2D , REFERENCE_BCCF7A937A8A7C2D , RUST_ACA3349B84C20CD5 , REFERENCE_ACA3349B84C20CD5 , NATIVE_8EABF2FC34CB8BDF , RUST_8EABF2FC34CB8BDF , REFERENCE_8EABF2FC34CB8BDF , RUST_876CDDD97EE19A12 , REFERENCE_876CDDD97EE19A12 , RUST_9A0D0D84C115C704 , REFERENCE_9A0D0D84C115C704 , NATIVE_DE1EC844C78D1E20 , RUST_DE1EC844C78D1E20 , REFERENCE_DE1EC844C78D1E20 , RUST_1CB5D22F6F3615C6 , REFERENCE_1CB5D22F6F3615C6 , RUST_1531DBB965766832 , REFERENCE_1531DBB965766832 , RUST_365A7BFEA82B2B06 , REFERENCE_365A7BFEA82B2B06 , RUST_49CE46FD27C9D65B , REFERENCE_49CE46FD27C9D65B , RUST_60B3A9EC46BDC9FD , REFERENCE_60B3A9EC46BDC9FD , RUST_7A8AB902DD8B00F0 , REFERENCE_7A8AB902DD8B00F0 , RUST_89FF0F2B33AA6A77 , REFERENCE_89FF0F2B33AA6A77 , RUST_944637E1C2A41D92 , REFERENCE_944637E1C2A41D92 , RUST_ADCB7805139D005C , REFERENCE_ADCB7805139D005C , RUST_DF0CA6D765CBC529 , REFERENCE_DF0CA6D765CBC529 , RUST_7055BDB21F17A258 , REFERENCE_7055BDB21F17A258 , RUST_388B1986C652CB6E , REFERENCE_388B1986C652CB6E , RUST_B2AD305BA7A22880 , REFERENCE_B2AD305BA7A22880] , } , } ,);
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
