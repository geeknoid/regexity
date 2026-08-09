//! Count workloads for related pcre expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_pcre_repeat_ascii_001";
regexity::regex!(Native0, "[a-zA-Z][a-zA-Z0-9_]*", dialect = Pcre);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "[a-zA-Z][a-zA-Z0-9_]*", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(Native1, "[A-Z][A-Z0-9_]*", dialect = Pcre);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "[A-Z][A-Z0-9_]*", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(Native2, "[a-zA-Z][a-zA-Z0-9_\\-.]*", dialect = Pcre);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, "[a-zA-Z][a-zA-Z0-9_\\-.]*", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(Native3, "[a-z*][a-z0-9_.*-]*", dialect = Pcre);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Rust3, "[a-z*][a-z0-9_.*-]*", dialect = Rust);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(
    Native4,
    "[a-zA-Z*][a-zA-Z0-9:\\/!#$%&'*+.^_`|~-]*",
    dialect = Pcre
);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(
    Rust4,
    "[a-zA-Z*][a-zA-Z0-9:\\/!#$%&'*+.^_`|~-]*",
    dialect = Rust
);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(Native5, "[a-zA-Z][a-zA-Z0-9_+\\-:,.=!/ ]*", dialect = Pcre);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Rust5, "[a-zA-Z][a-zA-Z0-9_+\\-:,.=!/ ]*", dialect = Rust);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(
    Native6,
    "[a-zA-Z][a-zA-Z0-9_\\\\/+\\-:,.=!?()'; |]*",
    dialect = Pcre
);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(
    Rust6,
    "[a-zA-Z][a-zA-Z0-9_\\\\/+\\-:,.=!?()'; |]*",
    dialect = Rust
);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(Native7, "[a-zA-Z_:][a-zA-Z0-9_:]*", dialect = Pcre);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Rust7, "[a-zA-Z_:][a-zA-Z0-9_:]*", dialect = Rust);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(Native8, "[A-Z][A-Za-z0-9_]{0,63}", dialect = Pcre);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Rust8, "[A-Z][A-Za-z0-9_]{0,63}", dialect = Rust);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(Native9, "[A-Z][a-zA-Z0-9_]{0,63}", dialect = Pcre);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Rust9, "[A-Z][a-zA-Z0-9_]{0,63}", dialect = Rust);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(Native10, "[?&]v=([a-zA-Z0-9_-]{11})", dialect = Pcre);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Rust10, "[?&]v=([a-zA-Z0-9_-]{11})", dialect = Rust);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(Native11, "[a-z]+[1-9]+", dialect = Pcre);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Rust11, "[a-z]+[1-9]+", dialect = Rust);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(Native12, "(?:[a-z0-9-]+\\.)", dialect = Pcre);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Rust12, "(?:[a-z0-9-]+\\.)", dialect = Rust);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(Native13, "[ \\t\\*]+@property[ \\t]+", dialect = Pcre);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(Rust13, "[ \\t\\*]+@property[ \\t]+", dialect = Rust);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(Native14, "[A-Za-z]+[:][0-9]+", dialect = Pcre);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(Rust14, "[A-Za-z]+[:][0-9]+", dialect = Rust);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(
    Native15,
    "[ \\t\\*]+@psalm-suppress[ \\t]+PropertyNotSetInConstructor",
    dialect = Pcre
);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(
    Rust15,
    "[ \\t\\*]+@psalm-suppress[ \\t]+PropertyNotSetInConstructor",
    dialect = Rust
);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(
    Native16,
    "[0-9]+\\.[0-9]+\\.[0-9]+\\.[0-9]+",
    dialect = Pcre
);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(Rust16, "[0-9]+\\.[0-9]+\\.[0-9]+\\.[0-9]+", dialect = Rust);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(Native17, "[a-zA-Z]{2}-[a-zA-Z]{2}", dialect = Pcre);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(Rust17, "[a-zA-Z]{2}-[a-zA-Z]{2}", dialect = Rust);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(Native18, "\\.{1,2}[\\/|\\\\]", dialect = Pcre);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(Rust18, "\\.{1,2}[\\/|\\\\]", dialect = Rust);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(Native19, "[[:space:]]*`{3,}", dialect = Pcre);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(Rust19, "[[:space:]]*`{3,}", dialect = Rust);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(Native20, "[0-9]*\\*[0-9]*()", dialect = Pcre);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(Rust20, "[0-9]*\\*[0-9]*()", dialect = Rust);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(Native21, "[ \\n\\t]*\\n[ \\t]*", dialect = Pcre);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(Rust21, "[ \\n\\t]*\\n[ \\t]*", dialect = Rust);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(
    Native22,
    "(MS)?IE ([0-9]{1,2}\\.[0-9]{1,2})",
    dialect = Pcre
);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(Rust22, "(MS)?IE ([0-9]{1,2}\\.[0-9]{1,2})", dialect = Rust);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(Native23, "(media)?wiki", dialect = Pcre);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(Rust23, "(media)?wiki", dialect = Rust);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(Native24, "\"?[Nn][Oo]\"?", dialect = Pcre);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(Rust24, "\"?[Nn][Oo]\"?", dialect = Rust);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(Native25, "-?[0-9]+,-?[0-9]+,[0-9]+,[0-9]+", dialect = Pcre);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(Rust25, "-?[0-9]+,-?[0-9]+,[0-9]+,[0-9]+", dialect = Rust);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(Native26, "\\r?\\n(\\t| )+", dialect = Pcre);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(Rust26, "\\r?\\n(\\t| )+", dialect = Rust);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(Native27, "\\/?\\?_task=[a-z]+", dialect = Pcre);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(Rust27, "\\/?\\?_task=[a-z]+", dialect = Rust);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(Native28, "\\$([a-zA-Z][a-zA-Z0-9_-]*)", dialect = Pcre);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(Rust28, "\\$([a-zA-Z][a-zA-Z0-9_-]*)", dialect = Rust);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(Native29, "MOT\\-([A-z0-9][A-z0-9\\-]*)", dialect = Pcre);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(Rust29, "MOT\\-([A-z0-9][A-z0-9\\-]*)", dialect = Rust);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(
    Native30,
    "\\{\\{field:([a-zA-Z_][a-zA-Z0-9_]*)\\}\\}",
    dialect = Pcre
);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(
    Rust30,
    "\\{\\{field:([a-zA-Z_][a-zA-Z0-9_]*)\\}\\}",
    dialect = Rust
);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(
    Native31,
    "\\{\\{setting:([a-z][a-z0-9_]*)\\}\\}",
    dialect = Pcre
);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(
    Rust31,
    "\\{\\{setting:([a-z][a-z0-9_]*)\\}\\}",
    dialect = Rust
);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 6179usize,
        id: "08ed5810aa3151de",
        pattern: "[a-zA-Z][a-zA-Z0-9_]*",
        engine: "Oniguruma (TextMate grammar)",
        url: "https://github.com/Digital-EDA/Digital-IDE/blob/a2ac69c5c589929ca92d5b50a6f3c44535a394bb/syntaxes/vvp.tmLanguage.json",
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
        index: 5575usize,
        id: "1e60dd43a5b65bde",
        pattern: "[A-Z][A-Z0-9_]*",
        engine: "W3C XML Schema regex",
        url: "https://github.com/Autodesk/AutomaticComponentToolkit/blob/33422936d34156d0d683e8ab363a8e10b14491c6/Source/ACT.xsd",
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
        index: 6177usize,
        id: "40d48ce3818f3e1b",
        pattern: "[a-zA-Z][a-zA-Z0-9_\\-.]*",
        engine: "W3C XML Schema regex",
        url: "https://github.com/Autodesk/AutomaticComponentToolkit/blob/33422936d34156d0d683e8ab363a8e10b14491c6/Source/ACT.xsd",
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
        index: 6130usize,
        id: "924f2fba15a5fe89",
        pattern: "[a-z*][a-z0-9_.*-]*",
        engine: "PHP PCRE2",
        url: "https://github.com/symfony/symfony/blob/93fcc92c8bf9b9e444da19e2e24d801d39634bde/src/Symfony/Component/WebLink/LinkTemplateHeaderParser.php",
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
        index: 6145usize,
        id: "a0b4701e033e7c49",
        pattern: "[a-zA-Z*][a-zA-Z0-9:\\/!#$%&'*+.^_`|~-]*",
        engine: "PHP PCRE2",
        url: "https://github.com/symfony/symfony/blob/93fcc92c8bf9b9e444da19e2e24d801d39634bde/src/Symfony/Component/WebLink/LinkTemplateHeaderParser.php",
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
        index: 6175usize,
        id: "bdc61e8febf40935",
        pattern: "[a-zA-Z][a-zA-Z0-9_+\\-:,.=!/ ]*",
        engine: "W3C XML Schema regex",
        url: "https://github.com/Autodesk/AutomaticComponentToolkit/blob/33422936d34156d0d683e8ab363a8e10b14491c6/Source/ACT.xsd",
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
        index: 6178usize,
        id: "ea2c2971e52eb009",
        pattern: "[a-zA-Z][a-zA-Z0-9_\\\\/+\\-:,.=!?()'; |]*",
        engine: "W3C XML Schema regex",
        url: "https://github.com/Autodesk/AutomaticComponentToolkit/blob/33422936d34156d0d683e8ab363a8e10b14491c6/Source/ACT.xsd",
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
        index: 6185usize,
        id: "f2124c6d54c36551",
        pattern: "[a-zA-Z_:][a-zA-Z0-9_:]*",
        engine: "Oniguruma (TextMate grammar)",
        url: "https://github.com/AnimalLogic/AL_usd_vscode_extension/blob/69b7e01df6446487c2d0c6124ba48aa7b38be686/syntaxes/usd.tmLanguage.json",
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
        index: 5576usize,
        id: "ec2566904475f001",
        pattern: "[A-Z][A-Za-z0-9_]{0,63}",
        engine: "W3C XML Schema regex",
        url: "https://github.com/Autodesk/AutomaticComponentToolkit/blob/33422936d34156d0d683e8ab363a8e10b14491c6/Source/ACT.xsd",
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
        index: 5578usize,
        id: "f04370af11752401",
        pattern: "[A-Z][a-zA-Z0-9_]{0,63}",
        engine: "W3C XML Schema regex",
        url: "https://github.com/Autodesk/AutomaticComponentToolkit/blob/33422936d34156d0d683e8ab363a8e10b14491c6/Source/ACT.xsd",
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
        index: 5569usize,
        id: "4cd99463a871b5f8",
        pattern: "[?&]v=([a-zA-Z0-9_-]{11})",
        engine: "Ruby Onigmo",
        url: "https://github.com/forem/forem/blob/e42bbe20603b18de948f38532650e7a11694af92/app/liquid_tags/youtube_tag.rb",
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
        index: 6199usize,
        id: "49b53e2b1bcce72c",
        pattern: "[a-z]+[1-9]+",
        engine: "Ruby Onigmo",
        url: "https://github.com/puppetlabs/puppet/blob/e227c27540975c25aa22d533a52424a9d2fc886a/lib/puppet/functions/match.rb",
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
        index: 954usize,
        id: "12ac8cd544d4dd91",
        pattern: "(?:[a-z0-9-]+\\.)",
        engine: "Ruby Onigmo",
        url: "https://github.com/rails/rails/blob/e1f496d774049d0125b6128525d1bd3bff10e8f8/actionpack/lib/action_dispatch/middleware/host_authorization.rb",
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
        index: 5298usize,
        id: "3e21c4a92561e102",
        pattern: "[ \\t\\*]+@property[ \\t]+",
        engine: "PHP PCRE2",
        url: "https://github.com/vimeo/psalm/blob/7385c402699026d000ccce5f96415257c0ccc0d0/src/Psalm/Internal/PhpVisitor/Reflector/ClassLikeNodeScanner.php",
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
        index: 5591usize,
        id: "e8957d17bbe20f5f",
        pattern: "[A-Za-z]+[:][0-9]+",
        engine: "Perl Regexp",
        url: "https://github.com/bugzilla/bugzilla/blob/5756ec67b506c20ff4b2c32d80e6fcf35e536b76/Bugzilla/Search/Quicksearch.pm",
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
        index: 5299usize,
        id: "f00dc1f5b5dbc169",
        pattern: "[ \\t\\*]+@psalm-suppress[ \\t]+PropertyNotSetInConstructor",
        engine: "PHP PCRE2",
        url: "https://github.com/vimeo/psalm/blob/7385c402699026d000ccce5f96415257c0ccc0d0/src/Psalm/Internal/PhpVisitor/Reflector/ClassLikeNodeScanner.php",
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
        index: 5494usize,
        id: "547340f021141eef",
        pattern: "[0-9]+\\.[0-9]+\\.[0-9]+\\.[0-9]+",
        engine: "Perl Regexp",
        url: "https://github.com/bugzilla/bugzilla/blob/5756ec67b506c20ff4b2c32d80e6fcf35e536b76/Bugzilla/Search/Quicksearch.pm",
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
        index: 6182usize,
        id: "7c54882ccae1b5a2",
        pattern: "[a-zA-Z]{2}-[a-zA-Z]{2}",
        engine: "PHP PCRE2",
        url: "https://github.com/getgrav/grav/blob/893845561609a74f92cc08a2dd6ed458bcf3734c/system/src/Grav/Common/Language/LanguageCodes.php",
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
        index: 6795usize,
        id: "c43b58a45048129f",
        pattern: "\\.{1,2}[\\/|\\\\]",
        engine: "PHP PCRE2",
        url: "https://github.com/PrestaShop/PrestaShop/blob/240824bcc7d68af4651202816394296651ab013d/admin-dev/filemanager/force_download.php",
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
        index: 5613usize,
        id: "6208af4641f3fe46",
        pattern: "[[:space:]]*`{3,}",
        engine: "Ruby Onigmo",
        url: "https://github.com/forem/forem/blob/e42bbe20603b18de948f38532650e7a11694af92/app/services/markdown_processor/parser.rb",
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
        index: 5490usize,
        id: "f503c5ea44a8b578",
        pattern: "[0-9]*\\*[0-9]*()",
        engine: "W3C XML Schema regex",
        url: "https://github.com/ietf-wg-cellar/ebml-specification/blob/a4b3c4a88fe56ab4066e26f76691ca0c7c9274d7/EBMLSchema.xsd",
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
        index: 5296usize,
        id: "b7340b8960a77091",
        pattern: "[ \\n\\t]*\\n[ \\t]*",
        engine: "PHP PCRE2",
        url: "https://github.com/WordPress/wordpress-develop/blob/3f5fdc537810c3b11f8084f3d35398edad5f8f35/src/wp-admin/includes/media.php",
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
        index: 2021usize,
        id: "516ab4da9f9b677a",
        pattern: "(MS)?IE ([0-9]{1,2}\\.[0-9]{1,2})",
        engine: "PHP PCRE2",
        url: "https://github.com/phpmyadmin/phpmyadmin/blob/3d9563c5ea5f1b1b8cedc3a5e4dbb5baaa0efde1/src/Utils/UserAgentParser.php",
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
        index: 3146usize,
        id: "227a497fd1418a19",
        pattern: "(media)?wiki",
        engine: "Ruby Onigmo",
        url: "https://github.com/gitlabhq/gitlabhq/blob/97b62765a0f7057825987fa10b274a48b677b047/app/models/wiki.rb",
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
        index: 275usize,
        id: "85d6a42c26d59adb",
        pattern: "\"?[Nn][Oo]\"?",
        engine: "Ruby Onigmo",
        url: "https://github.com/chef/chef/blob/7660208e142a6c48eaee90b27a19e4f88624bee0/lib/chef/provider/service/openbsd.rb",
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
        index: 3356usize,
        id: "72a571ddac90107f",
        pattern: "-?[0-9]+,-?[0-9]+,[0-9]+,[0-9]+",
        engine: "W3C XML Schema regex",
        url: "https://github.com/QuantumLeaps/qm/blob/21496ed205c1b1db5bb936a091f435110c156efc/qm7.xsd",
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
        index: 8132usize,
        id: "17cefc10064caa4e",
        pattern: "\\r?\\n(\\t| )+",
        engine: "PHP PCRE2",
        url: "https://github.com/roundcube/roundcubemail/blob/3283b0e9e86f38e73d8f3736857d48ab9c175867/program/lib/Roundcube/rcube_mime.php",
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
        index: 6814usize,
        id: "8e1cc562f72166c4",
        pattern: "\\/?\\?_task=[a-z]+",
        engine: "PHP PCRE2",
        url: "https://github.com/roundcube/roundcubemail/blob/3283b0e9e86f38e73d8f3736857d48ab9c175867/program/include/rcmail_output_html.php",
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
        index: 6256usize,
        id: "394114cc9ed8d830",
        pattern: "\\$([a-zA-Z][a-zA-Z0-9_-]*)",
        engine: "PHP PCRE2",
        url: "https://github.com/shopware/shopware/blob/2b5e54f0824ca8225a609e68529712bdcbb696e5/src/Storefront/Theme/ThemeConfigValueAccessor.php",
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
        index: 4956usize,
        id: "f3ffd9c90e52bd20",
        pattern: "MOT\\-([A-z0-9][A-z0-9\\-]*)",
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
        index: 8529usize,
        id: "17c9578a963ec3e2",
        pattern: "\\{\\{field:([a-zA-Z_][a-zA-Z0-9_]*)\\}\\}",
        engine: "PHP PCRE2",
        url: "https://github.com/MISP/MISP/blob/843b67445060e4da71ebf75cc4a9646c301f749d/app/Lib/Tools/EventTemplateValidator.php",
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
        index: 8530usize,
        id: "698741dd337a9ba9",
        pattern: "\\{\\{setting:([a-z][a-z0-9_]*)\\}\\}",
        engine: "Ruby Onigmo",
        url: "https://github.com/discourse/discourse/blob/ed9f07d9f5cebcd9160c149cd179de98256e5dea/lib/site_settings/label_formatter.rb",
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
    fn setup_rust_08ed5810aa3151de(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_08ED5810AA3151DE,
        GROUP_NAME,
        "count_rust_a_za_z_a_08ed5810aa3151de"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_08ed5810aa3151de)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_08ed5810aa3151de)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_08ed5810aa3151de)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_08ed5810aa3151de)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_08ed5810aa3151de)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_08ed5810aa3151de)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_08ed5810aa3151de)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_08ed5810aa3151de)]
    #[bench::space_run(args = (8usize), setup = setup_rust_08ed5810aa3151de)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_08ed5810aa3151de)]
    #[bench::alternating(args = (10usize), setup = setup_rust_08ed5810aa3151de)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_08ed5810aa3151de)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_08ed5810aa3151de)]
    fn rust_08ed5810aa3151de(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_08ed5810aa3151de"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_08ed5810aa3151de(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_08ED5810AA3151DE,
        GROUP_NAME,
        "count_rust_a_za_z_a_08ed5810aa3151de"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_08ed5810aa3151de)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_08ed5810aa3151de)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_08ed5810aa3151de)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_08ed5810aa3151de)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_08ed5810aa3151de)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_08ed5810aa3151de)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_08ed5810aa3151de)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_08ed5810aa3151de)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_08ed5810aa3151de)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_08ed5810aa3151de)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_08ed5810aa3151de)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_08ed5810aa3151de)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_08ed5810aa3151de)]
    fn reference_08ed5810aa3151de(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_08ed5810aa3151de"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1e60dd43a5b65bde(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1E60DD43A5B65BDE,
        GROUP_NAME,
        "count_rust_a_z_a_z0_1e60dd43a5b65bde"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1e60dd43a5b65bde)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1e60dd43a5b65bde)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1e60dd43a5b65bde)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1e60dd43a5b65bde)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1e60dd43a5b65bde)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1e60dd43a5b65bde)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1e60dd43a5b65bde)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1e60dd43a5b65bde)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1e60dd43a5b65bde)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1e60dd43a5b65bde)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1e60dd43a5b65bde)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1e60dd43a5b65bde)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1e60dd43a5b65bde)]
    fn rust_1e60dd43a5b65bde(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1e60dd43a5b65bde"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1e60dd43a5b65bde(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1E60DD43A5B65BDE,
        GROUP_NAME,
        "count_rust_a_z_a_z0_1e60dd43a5b65bde"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1e60dd43a5b65bde)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1e60dd43a5b65bde)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1e60dd43a5b65bde)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1e60dd43a5b65bde)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1e60dd43a5b65bde)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1e60dd43a5b65bde)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1e60dd43a5b65bde)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1e60dd43a5b65bde)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1e60dd43a5b65bde)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1e60dd43a5b65bde)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1e60dd43a5b65bde)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1e60dd43a5b65bde)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1e60dd43a5b65bde)]
    fn reference_1e60dd43a5b65bde(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1e60dd43a5b65bde"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_40d48ce3818f3e1b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_40D48CE3818F3E1B,
        GROUP_NAME,
        "count_rust_a_za_z_a_40d48ce3818f3e1b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_40d48ce3818f3e1b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_40d48ce3818f3e1b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_40d48ce3818f3e1b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_40d48ce3818f3e1b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_40d48ce3818f3e1b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_40d48ce3818f3e1b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_40d48ce3818f3e1b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_40d48ce3818f3e1b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_40d48ce3818f3e1b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_40d48ce3818f3e1b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_40d48ce3818f3e1b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_40d48ce3818f3e1b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_40d48ce3818f3e1b)]
    fn rust_40d48ce3818f3e1b(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_40d48ce3818f3e1b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_40d48ce3818f3e1b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_40D48CE3818F3E1B,
        GROUP_NAME,
        "count_rust_a_za_z_a_40d48ce3818f3e1b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_40d48ce3818f3e1b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_40d48ce3818f3e1b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_40d48ce3818f3e1b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_40d48ce3818f3e1b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_40d48ce3818f3e1b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_40d48ce3818f3e1b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_40d48ce3818f3e1b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_40d48ce3818f3e1b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_40d48ce3818f3e1b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_40d48ce3818f3e1b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_40d48ce3818f3e1b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_40d48ce3818f3e1b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_40d48ce3818f3e1b)]
    fn reference_40d48ce3818f3e1b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_40d48ce3818f3e1b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_924f2fba15a5fe89(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_924F2FBA15A5FE89,
        GROUP_NAME,
        "count_rust_a_z_a_z0_924f2fba15a5fe89"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_924f2fba15a5fe89)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_924f2fba15a5fe89)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_924f2fba15a5fe89)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_924f2fba15a5fe89)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_924f2fba15a5fe89)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_924f2fba15a5fe89)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_924f2fba15a5fe89)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_924f2fba15a5fe89)]
    #[bench::space_run(args = (8usize), setup = setup_rust_924f2fba15a5fe89)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_924f2fba15a5fe89)]
    #[bench::alternating(args = (10usize), setup = setup_rust_924f2fba15a5fe89)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_924f2fba15a5fe89)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_924f2fba15a5fe89)]
    fn rust_924f2fba15a5fe89(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_924f2fba15a5fe89"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_924f2fba15a5fe89(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_924F2FBA15A5FE89,
        GROUP_NAME,
        "count_rust_a_z_a_z0_924f2fba15a5fe89"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_924f2fba15a5fe89)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_924f2fba15a5fe89)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_924f2fba15a5fe89)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_924f2fba15a5fe89)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_924f2fba15a5fe89)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_924f2fba15a5fe89)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_924f2fba15a5fe89)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_924f2fba15a5fe89)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_924f2fba15a5fe89)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_924f2fba15a5fe89)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_924f2fba15a5fe89)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_924f2fba15a5fe89)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_924f2fba15a5fe89)]
    fn reference_924f2fba15a5fe89(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_924f2fba15a5fe89"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a0b4701e033e7c49(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A0B4701E033E7C49,
        GROUP_NAME,
        "count_rust_a_za_z_a_a0b4701e033e7c49"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a0b4701e033e7c49)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a0b4701e033e7c49)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a0b4701e033e7c49)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a0b4701e033e7c49)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a0b4701e033e7c49)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a0b4701e033e7c49)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a0b4701e033e7c49)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a0b4701e033e7c49)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a0b4701e033e7c49)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a0b4701e033e7c49)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a0b4701e033e7c49)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a0b4701e033e7c49)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a0b4701e033e7c49)]
    fn rust_a0b4701e033e7c49(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a0b4701e033e7c49"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a0b4701e033e7c49(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A0B4701E033E7C49,
        GROUP_NAME,
        "count_rust_a_za_z_a_a0b4701e033e7c49"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a0b4701e033e7c49)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a0b4701e033e7c49)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a0b4701e033e7c49)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a0b4701e033e7c49)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a0b4701e033e7c49)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a0b4701e033e7c49)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a0b4701e033e7c49)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a0b4701e033e7c49)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a0b4701e033e7c49)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a0b4701e033e7c49)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a0b4701e033e7c49)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a0b4701e033e7c49)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a0b4701e033e7c49)]
    fn reference_a0b4701e033e7c49(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a0b4701e033e7c49"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_bdc61e8febf40935(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_BDC61E8FEBF40935,
        GROUP_NAME,
        "count_rust_a_za_z_a_bdc61e8febf40935"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_bdc61e8febf40935)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_bdc61e8febf40935)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_bdc61e8febf40935)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_bdc61e8febf40935)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_bdc61e8febf40935)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_bdc61e8febf40935)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_bdc61e8febf40935)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_bdc61e8febf40935)]
    #[bench::space_run(args = (8usize), setup = setup_rust_bdc61e8febf40935)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_bdc61e8febf40935)]
    #[bench::alternating(args = (10usize), setup = setup_rust_bdc61e8febf40935)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_bdc61e8febf40935)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_bdc61e8febf40935)]
    fn rust_bdc61e8febf40935(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_bdc61e8febf40935"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_bdc61e8febf40935(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BDC61E8FEBF40935,
        GROUP_NAME,
        "count_rust_a_za_z_a_bdc61e8febf40935"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_bdc61e8febf40935)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_bdc61e8febf40935)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_bdc61e8febf40935)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_bdc61e8febf40935)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_bdc61e8febf40935)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_bdc61e8febf40935)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_bdc61e8febf40935)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_bdc61e8febf40935)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_bdc61e8febf40935)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_bdc61e8febf40935)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_bdc61e8febf40935)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_bdc61e8febf40935)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_bdc61e8febf40935)]
    fn reference_bdc61e8febf40935(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_bdc61e8febf40935"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ea2c2971e52eb009(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_EA2C2971E52EB009,
        GROUP_NAME,
        "count_rust_a_za_z_a_ea2c2971e52eb009"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ea2c2971e52eb009)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ea2c2971e52eb009)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ea2c2971e52eb009)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ea2c2971e52eb009)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ea2c2971e52eb009)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ea2c2971e52eb009)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ea2c2971e52eb009)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ea2c2971e52eb009)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ea2c2971e52eb009)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ea2c2971e52eb009)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ea2c2971e52eb009)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ea2c2971e52eb009)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ea2c2971e52eb009)]
    fn rust_ea2c2971e52eb009(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ea2c2971e52eb009"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ea2c2971e52eb009(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_EA2C2971E52EB009,
        GROUP_NAME,
        "count_rust_a_za_z_a_ea2c2971e52eb009"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ea2c2971e52eb009)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ea2c2971e52eb009)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ea2c2971e52eb009)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ea2c2971e52eb009)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ea2c2971e52eb009)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ea2c2971e52eb009)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ea2c2971e52eb009)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ea2c2971e52eb009)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ea2c2971e52eb009)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ea2c2971e52eb009)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ea2c2971e52eb009)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ea2c2971e52eb009)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ea2c2971e52eb009)]
    fn reference_ea2c2971e52eb009(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ea2c2971e52eb009"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f2124c6d54c36551(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F2124C6D54C36551,
        GROUP_NAME,
        "count_rust_a_za_z_a_f2124c6d54c36551"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f2124c6d54c36551)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f2124c6d54c36551)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f2124c6d54c36551)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f2124c6d54c36551)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f2124c6d54c36551)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f2124c6d54c36551)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f2124c6d54c36551)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f2124c6d54c36551)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f2124c6d54c36551)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f2124c6d54c36551)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f2124c6d54c36551)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f2124c6d54c36551)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f2124c6d54c36551)]
    fn rust_f2124c6d54c36551(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f2124c6d54c36551"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f2124c6d54c36551(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F2124C6D54C36551,
        GROUP_NAME,
        "count_rust_a_za_z_a_f2124c6d54c36551"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f2124c6d54c36551)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f2124c6d54c36551)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f2124c6d54c36551)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f2124c6d54c36551)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f2124c6d54c36551)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f2124c6d54c36551)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f2124c6d54c36551)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f2124c6d54c36551)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f2124c6d54c36551)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f2124c6d54c36551)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f2124c6d54c36551)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f2124c6d54c36551)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f2124c6d54c36551)]
    fn reference_f2124c6d54c36551(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f2124c6d54c36551"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ec2566904475f001(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_EC2566904475F001,
        GROUP_NAME,
        "count_rust_a_z_a_za_ec2566904475f001"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ec2566904475f001)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ec2566904475f001)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ec2566904475f001)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ec2566904475f001)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ec2566904475f001)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ec2566904475f001)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ec2566904475f001)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ec2566904475f001)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ec2566904475f001)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ec2566904475f001)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ec2566904475f001)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ec2566904475f001)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ec2566904475f001)]
    fn rust_ec2566904475f001(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ec2566904475f001"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ec2566904475f001(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_EC2566904475F001,
        GROUP_NAME,
        "count_rust_a_z_a_za_ec2566904475f001"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ec2566904475f001)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ec2566904475f001)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ec2566904475f001)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ec2566904475f001)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ec2566904475f001)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ec2566904475f001)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ec2566904475f001)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ec2566904475f001)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ec2566904475f001)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ec2566904475f001)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ec2566904475f001)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ec2566904475f001)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ec2566904475f001)]
    fn reference_ec2566904475f001(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ec2566904475f001"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f04370af11752401(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F04370AF11752401,
        GROUP_NAME,
        "count_rust_a_z_a_za_f04370af11752401"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f04370af11752401)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f04370af11752401)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f04370af11752401)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f04370af11752401)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f04370af11752401)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f04370af11752401)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f04370af11752401)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f04370af11752401)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f04370af11752401)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f04370af11752401)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f04370af11752401)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f04370af11752401)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f04370af11752401)]
    fn rust_f04370af11752401(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f04370af11752401"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f04370af11752401(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F04370AF11752401,
        GROUP_NAME,
        "count_rust_a_z_a_za_f04370af11752401"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f04370af11752401)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f04370af11752401)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f04370af11752401)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f04370af11752401)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f04370af11752401)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f04370af11752401)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f04370af11752401)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f04370af11752401)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f04370af11752401)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f04370af11752401)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f04370af11752401)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f04370af11752401)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f04370af11752401)]
    fn reference_f04370af11752401(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f04370af11752401"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4cd99463a871b5f8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4CD99463A871B5F8,
        GROUP_NAME,
        "count_rust_v_a_za_z0_4cd99463a871b5f8"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4cd99463a871b5f8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4cd99463a871b5f8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4cd99463a871b5f8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4cd99463a871b5f8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4cd99463a871b5f8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4cd99463a871b5f8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4cd99463a871b5f8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4cd99463a871b5f8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4cd99463a871b5f8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4cd99463a871b5f8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4cd99463a871b5f8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4cd99463a871b5f8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4cd99463a871b5f8)]
    fn rust_4cd99463a871b5f8(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4cd99463a871b5f8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4cd99463a871b5f8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4CD99463A871B5F8,
        GROUP_NAME,
        "count_rust_v_a_za_z0_4cd99463a871b5f8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4cd99463a871b5f8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4cd99463a871b5f8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4cd99463a871b5f8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4cd99463a871b5f8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4cd99463a871b5f8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4cd99463a871b5f8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4cd99463a871b5f8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4cd99463a871b5f8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4cd99463a871b5f8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4cd99463a871b5f8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4cd99463a871b5f8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4cd99463a871b5f8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4cd99463a871b5f8)]
    fn reference_4cd99463a871b5f8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4cd99463a871b5f8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_49b53e2b1bcce72c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_49B53E2B1BCCE72C,
        GROUP_NAME,
        "count_rust_a_z_1_9_49b53e2b1bcce72c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_49b53e2b1bcce72c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_49b53e2b1bcce72c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_49b53e2b1bcce72c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_49b53e2b1bcce72c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_49b53e2b1bcce72c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_49b53e2b1bcce72c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_49b53e2b1bcce72c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_49b53e2b1bcce72c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_49b53e2b1bcce72c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_49b53e2b1bcce72c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_49b53e2b1bcce72c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_49b53e2b1bcce72c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_49b53e2b1bcce72c)]
    fn rust_49b53e2b1bcce72c(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_49b53e2b1bcce72c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_49b53e2b1bcce72c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_49B53E2B1BCCE72C,
        GROUP_NAME,
        "count_rust_a_z_1_9_49b53e2b1bcce72c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_49b53e2b1bcce72c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_49b53e2b1bcce72c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_49b53e2b1bcce72c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_49b53e2b1bcce72c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_49b53e2b1bcce72c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_49b53e2b1bcce72c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_49b53e2b1bcce72c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_49b53e2b1bcce72c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_49b53e2b1bcce72c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_49b53e2b1bcce72c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_49b53e2b1bcce72c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_49b53e2b1bcce72c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_49b53e2b1bcce72c)]
    fn reference_49b53e2b1bcce72c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_49b53e2b1bcce72c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_12ac8cd544d4dd91(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_12AC8CD544D4DD91,
        GROUP_NAME,
        "count_rust_a_z0_9_12ac8cd544d4dd91"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_12ac8cd544d4dd91)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_12ac8cd544d4dd91)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_12ac8cd544d4dd91)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_12ac8cd544d4dd91)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_12ac8cd544d4dd91)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_12ac8cd544d4dd91)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_12ac8cd544d4dd91)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_12ac8cd544d4dd91)]
    #[bench::space_run(args = (8usize), setup = setup_rust_12ac8cd544d4dd91)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_12ac8cd544d4dd91)]
    #[bench::alternating(args = (10usize), setup = setup_rust_12ac8cd544d4dd91)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_12ac8cd544d4dd91)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_12ac8cd544d4dd91)]
    fn rust_12ac8cd544d4dd91(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_12ac8cd544d4dd91"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_12ac8cd544d4dd91(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_12AC8CD544D4DD91,
        GROUP_NAME,
        "count_rust_a_z0_9_12ac8cd544d4dd91"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_12ac8cd544d4dd91)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_12ac8cd544d4dd91)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_12ac8cd544d4dd91)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_12ac8cd544d4dd91)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_12ac8cd544d4dd91)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_12ac8cd544d4dd91)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_12ac8cd544d4dd91)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_12ac8cd544d4dd91)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_12ac8cd544d4dd91)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_12ac8cd544d4dd91)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_12ac8cd544d4dd91)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_12ac8cd544d4dd91)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_12ac8cd544d4dd91)]
    fn reference_12ac8cd544d4dd91(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_12ac8cd544d4dd91"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3e21c4a92561e102(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3E21C4A92561E102,
        GROUP_NAME,
        "count_rust_t_property_t_3e21c4a92561e102"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3e21c4a92561e102)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3e21c4a92561e102)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3e21c4a92561e102)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3e21c4a92561e102)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3e21c4a92561e102)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3e21c4a92561e102)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3e21c4a92561e102)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3e21c4a92561e102)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3e21c4a92561e102)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3e21c4a92561e102)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3e21c4a92561e102)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3e21c4a92561e102)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3e21c4a92561e102)]
    fn rust_3e21c4a92561e102(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3e21c4a92561e102"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3e21c4a92561e102(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3E21C4A92561E102,
        GROUP_NAME,
        "count_rust_t_property_t_3e21c4a92561e102"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3e21c4a92561e102)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3e21c4a92561e102)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3e21c4a92561e102)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3e21c4a92561e102)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3e21c4a92561e102)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3e21c4a92561e102)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3e21c4a92561e102)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3e21c4a92561e102)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3e21c4a92561e102)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3e21c4a92561e102)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3e21c4a92561e102)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3e21c4a92561e102)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3e21c4a92561e102)]
    fn reference_3e21c4a92561e102(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3e21c4a92561e102"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e8957d17bbe20f5f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E8957D17BBE20F5F,
        GROUP_NAME,
        "count_rust_a_za_z_0_e8957d17bbe20f5f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e8957d17bbe20f5f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e8957d17bbe20f5f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e8957d17bbe20f5f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e8957d17bbe20f5f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e8957d17bbe20f5f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e8957d17bbe20f5f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e8957d17bbe20f5f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e8957d17bbe20f5f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e8957d17bbe20f5f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e8957d17bbe20f5f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e8957d17bbe20f5f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e8957d17bbe20f5f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e8957d17bbe20f5f)]
    fn rust_e8957d17bbe20f5f(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e8957d17bbe20f5f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e8957d17bbe20f5f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E8957D17BBE20F5F,
        GROUP_NAME,
        "count_rust_a_za_z_0_e8957d17bbe20f5f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e8957d17bbe20f5f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e8957d17bbe20f5f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e8957d17bbe20f5f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e8957d17bbe20f5f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e8957d17bbe20f5f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e8957d17bbe20f5f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e8957d17bbe20f5f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e8957d17bbe20f5f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e8957d17bbe20f5f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e8957d17bbe20f5f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e8957d17bbe20f5f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e8957d17bbe20f5f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e8957d17bbe20f5f)]
    fn reference_e8957d17bbe20f5f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e8957d17bbe20f5f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f00dc1f5b5dbc169(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F00DC1F5B5DBC169,
        GROUP_NAME,
        "count_rust_t_psalm_suppress_t_f00dc1f5b5dbc169"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f00dc1f5b5dbc169)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f00dc1f5b5dbc169)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f00dc1f5b5dbc169)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f00dc1f5b5dbc169)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f00dc1f5b5dbc169)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f00dc1f5b5dbc169)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f00dc1f5b5dbc169)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f00dc1f5b5dbc169)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f00dc1f5b5dbc169)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f00dc1f5b5dbc169)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f00dc1f5b5dbc169)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f00dc1f5b5dbc169)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f00dc1f5b5dbc169)]
    fn rust_f00dc1f5b5dbc169(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f00dc1f5b5dbc169"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f00dc1f5b5dbc169(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F00DC1F5B5DBC169,
        GROUP_NAME,
        "count_rust_t_psalm_suppress_t_f00dc1f5b5dbc169"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f00dc1f5b5dbc169)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f00dc1f5b5dbc169)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f00dc1f5b5dbc169)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f00dc1f5b5dbc169)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f00dc1f5b5dbc169)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f00dc1f5b5dbc169)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f00dc1f5b5dbc169)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f00dc1f5b5dbc169)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f00dc1f5b5dbc169)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f00dc1f5b5dbc169)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f00dc1f5b5dbc169)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f00dc1f5b5dbc169)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f00dc1f5b5dbc169)]
    fn reference_f00dc1f5b5dbc169(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f00dc1f5b5dbc169"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_547340f021141eef(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_547340F021141EEF,
        GROUP_NAME,
        "count_rust_0_9_0_9_547340f021141eef"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_547340f021141eef)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_547340f021141eef)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_547340f021141eef)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_547340f021141eef)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_547340f021141eef)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_547340f021141eef)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_547340f021141eef)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_547340f021141eef)]
    #[bench::space_run(args = (8usize), setup = setup_rust_547340f021141eef)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_547340f021141eef)]
    #[bench::alternating(args = (10usize), setup = setup_rust_547340f021141eef)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_547340f021141eef)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_547340f021141eef)]
    fn rust_547340f021141eef(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_547340f021141eef"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_547340f021141eef(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_547340F021141EEF,
        GROUP_NAME,
        "count_rust_0_9_0_9_547340f021141eef"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_547340f021141eef)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_547340f021141eef)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_547340f021141eef)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_547340f021141eef)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_547340f021141eef)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_547340f021141eef)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_547340f021141eef)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_547340f021141eef)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_547340f021141eef)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_547340f021141eef)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_547340f021141eef)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_547340f021141eef)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_547340f021141eef)]
    fn reference_547340f021141eef(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_547340f021141eef"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7c54882ccae1b5a2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7C54882CCAE1B5A2,
        GROUP_NAME,
        "count_rust_a_za_z_2_7c54882ccae1b5a2"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7c54882ccae1b5a2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7c54882ccae1b5a2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7c54882ccae1b5a2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7c54882ccae1b5a2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7c54882ccae1b5a2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7c54882ccae1b5a2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7c54882ccae1b5a2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7c54882ccae1b5a2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7c54882ccae1b5a2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7c54882ccae1b5a2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7c54882ccae1b5a2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7c54882ccae1b5a2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7c54882ccae1b5a2)]
    fn rust_7c54882ccae1b5a2(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7c54882ccae1b5a2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7c54882ccae1b5a2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7C54882CCAE1B5A2,
        GROUP_NAME,
        "count_rust_a_za_z_2_7c54882ccae1b5a2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7c54882ccae1b5a2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7c54882ccae1b5a2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7c54882ccae1b5a2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7c54882ccae1b5a2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7c54882ccae1b5a2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7c54882ccae1b5a2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7c54882ccae1b5a2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7c54882ccae1b5a2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7c54882ccae1b5a2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7c54882ccae1b5a2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7c54882ccae1b5a2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7c54882ccae1b5a2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7c54882ccae1b5a2)]
    fn reference_7c54882ccae1b5a2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7c54882ccae1b5a2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c43b58a45048129f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_C43B58A45048129F, GROUP_NAME, "count_rust_1_2_c43b58a45048129f")]
    #[bench::empty(args = (0usize), setup = setup_rust_c43b58a45048129f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c43b58a45048129f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c43b58a45048129f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c43b58a45048129f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c43b58a45048129f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c43b58a45048129f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c43b58a45048129f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c43b58a45048129f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c43b58a45048129f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c43b58a45048129f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c43b58a45048129f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c43b58a45048129f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c43b58a45048129f)]
    fn rust_c43b58a45048129f(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c43b58a45048129f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c43b58a45048129f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C43B58A45048129F,
        GROUP_NAME,
        "count_rust_1_2_c43b58a45048129f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c43b58a45048129f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c43b58a45048129f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c43b58a45048129f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c43b58a45048129f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c43b58a45048129f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c43b58a45048129f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c43b58a45048129f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c43b58a45048129f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c43b58a45048129f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c43b58a45048129f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c43b58a45048129f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c43b58a45048129f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c43b58a45048129f)]
    fn reference_c43b58a45048129f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c43b58a45048129f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6208af4641f3fe46(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6208AF4641F3FE46,
        GROUP_NAME,
        "count_rust_space_3_6208af4641f3fe46"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6208af4641f3fe46)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6208af4641f3fe46)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6208af4641f3fe46)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6208af4641f3fe46)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6208af4641f3fe46)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6208af4641f3fe46)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6208af4641f3fe46)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6208af4641f3fe46)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6208af4641f3fe46)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6208af4641f3fe46)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6208af4641f3fe46)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6208af4641f3fe46)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6208af4641f3fe46)]
    fn rust_6208af4641f3fe46(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6208af4641f3fe46"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6208af4641f3fe46(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6208AF4641F3FE46,
        GROUP_NAME,
        "count_rust_space_3_6208af4641f3fe46"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6208af4641f3fe46)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6208af4641f3fe46)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6208af4641f3fe46)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6208af4641f3fe46)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6208af4641f3fe46)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6208af4641f3fe46)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6208af4641f3fe46)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6208af4641f3fe46)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6208af4641f3fe46)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6208af4641f3fe46)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6208af4641f3fe46)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6208af4641f3fe46)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6208af4641f3fe46)]
    fn reference_6208af4641f3fe46(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6208af4641f3fe46"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f503c5ea44a8b578(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F503C5EA44A8B578,
        GROUP_NAME,
        "count_rust_0_9_0_9_f503c5ea44a8b578"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f503c5ea44a8b578)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f503c5ea44a8b578)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f503c5ea44a8b578)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f503c5ea44a8b578)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f503c5ea44a8b578)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f503c5ea44a8b578)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f503c5ea44a8b578)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f503c5ea44a8b578)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f503c5ea44a8b578)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f503c5ea44a8b578)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f503c5ea44a8b578)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f503c5ea44a8b578)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f503c5ea44a8b578)]
    fn rust_f503c5ea44a8b578(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f503c5ea44a8b578"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f503c5ea44a8b578(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F503C5EA44A8B578,
        GROUP_NAME,
        "count_rust_0_9_0_9_f503c5ea44a8b578"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f503c5ea44a8b578)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f503c5ea44a8b578)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f503c5ea44a8b578)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f503c5ea44a8b578)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f503c5ea44a8b578)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f503c5ea44a8b578)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f503c5ea44a8b578)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f503c5ea44a8b578)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f503c5ea44a8b578)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f503c5ea44a8b578)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f503c5ea44a8b578)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f503c5ea44a8b578)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f503c5ea44a8b578)]
    fn reference_f503c5ea44a8b578(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f503c5ea44a8b578"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b7340b8960a77091(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B7340B8960A77091,
        GROUP_NAME,
        "count_rust_n_t_n_t_b7340b8960a77091"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b7340b8960a77091)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b7340b8960a77091)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b7340b8960a77091)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b7340b8960a77091)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b7340b8960a77091)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b7340b8960a77091)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b7340b8960a77091)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b7340b8960a77091)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b7340b8960a77091)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b7340b8960a77091)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b7340b8960a77091)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b7340b8960a77091)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b7340b8960a77091)]
    fn rust_b7340b8960a77091(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b7340b8960a77091"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b7340b8960a77091(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B7340B8960A77091,
        GROUP_NAME,
        "count_rust_n_t_n_t_b7340b8960a77091"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b7340b8960a77091)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b7340b8960a77091)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b7340b8960a77091)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b7340b8960a77091)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b7340b8960a77091)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b7340b8960a77091)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b7340b8960a77091)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b7340b8960a77091)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b7340b8960a77091)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b7340b8960a77091)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b7340b8960a77091)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b7340b8960a77091)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b7340b8960a77091)]
    fn reference_b7340b8960a77091(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b7340b8960a77091"
        );
        std::hint::black_box(result)
    }
    fn setup_native_516ab4da9f9b677a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_516AB4DA9F9B677A,
        GROUP_NAME,
        "count_pcre_ms_ie_0_9_516ab4da9f9b677a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_516ab4da9f9b677a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_516ab4da9f9b677a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_516ab4da9f9b677a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_516ab4da9f9b677a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_516ab4da9f9b677a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_516ab4da9f9b677a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_516ab4da9f9b677a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_516ab4da9f9b677a)]
    #[bench::space_run(args = (8usize), setup = setup_native_516ab4da9f9b677a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_516ab4da9f9b677a)]
    #[bench::alternating(args = (10usize), setup = setup_native_516ab4da9f9b677a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_516ab4da9f9b677a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_516ab4da9f9b677a)]
    fn native_516ab4da9f9b677a(input: support::Input) -> usize {
        let result = native_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_516ab4da9f9b677a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_516ab4da9f9b677a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_516AB4DA9F9B677A,
        GROUP_NAME,
        "count_rust_ms_ie_0_9_516ab4da9f9b677a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_516ab4da9f9b677a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_516ab4da9f9b677a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_516ab4da9f9b677a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_516ab4da9f9b677a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_516ab4da9f9b677a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_516ab4da9f9b677a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_516ab4da9f9b677a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_516ab4da9f9b677a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_516ab4da9f9b677a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_516ab4da9f9b677a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_516ab4da9f9b677a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_516ab4da9f9b677a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_516ab4da9f9b677a)]
    fn rust_516ab4da9f9b677a(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_516ab4da9f9b677a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_516ab4da9f9b677a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_516AB4DA9F9B677A,
        GROUP_NAME,
        "count_rust_ms_ie_0_9_516ab4da9f9b677a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_516ab4da9f9b677a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_516ab4da9f9b677a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_516ab4da9f9b677a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_516ab4da9f9b677a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_516ab4da9f9b677a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_516ab4da9f9b677a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_516ab4da9f9b677a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_516ab4da9f9b677a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_516ab4da9f9b677a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_516ab4da9f9b677a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_516ab4da9f9b677a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_516ab4da9f9b677a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_516ab4da9f9b677a)]
    fn reference_516ab4da9f9b677a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_516ab4da9f9b677a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_227a497fd1418a19(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_227A497FD1418A19,
        GROUP_NAME,
        "count_rust_media_wiki_227a497fd1418a19"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_227a497fd1418a19)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_227a497fd1418a19)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_227a497fd1418a19)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_227a497fd1418a19)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_227a497fd1418a19)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_227a497fd1418a19)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_227a497fd1418a19)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_227a497fd1418a19)]
    #[bench::space_run(args = (8usize), setup = setup_rust_227a497fd1418a19)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_227a497fd1418a19)]
    #[bench::alternating(args = (10usize), setup = setup_rust_227a497fd1418a19)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_227a497fd1418a19)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_227a497fd1418a19)]
    fn rust_227a497fd1418a19(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_227a497fd1418a19"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_227a497fd1418a19(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_227A497FD1418A19,
        GROUP_NAME,
        "count_rust_media_wiki_227a497fd1418a19"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_227a497fd1418a19)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_227a497fd1418a19)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_227a497fd1418a19)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_227a497fd1418a19)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_227a497fd1418a19)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_227a497fd1418a19)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_227a497fd1418a19)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_227a497fd1418a19)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_227a497fd1418a19)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_227a497fd1418a19)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_227a497fd1418a19)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_227a497fd1418a19)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_227a497fd1418a19)]
    fn reference_227a497fd1418a19(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_227a497fd1418a19"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_85d6a42c26d59adb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_85D6A42C26D59ADB, GROUP_NAME, "count_rust_nn_oo_85d6a42c26d59adb")]
    #[bench::empty(args = (0usize), setup = setup_rust_85d6a42c26d59adb)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_85d6a42c26d59adb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_85d6a42c26d59adb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_85d6a42c26d59adb)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_85d6a42c26d59adb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_85d6a42c26d59adb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_85d6a42c26d59adb)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_85d6a42c26d59adb)]
    #[bench::space_run(args = (8usize), setup = setup_rust_85d6a42c26d59adb)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_85d6a42c26d59adb)]
    #[bench::alternating(args = (10usize), setup = setup_rust_85d6a42c26d59adb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_85d6a42c26d59adb)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_85d6a42c26d59adb)]
    fn rust_85d6a42c26d59adb(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_85d6a42c26d59adb"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_85d6a42c26d59adb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_85D6A42C26D59ADB,
        GROUP_NAME,
        "count_rust_nn_oo_85d6a42c26d59adb"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_85d6a42c26d59adb)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_85d6a42c26d59adb)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_85d6a42c26d59adb)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_85d6a42c26d59adb)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_85d6a42c26d59adb)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_85d6a42c26d59adb)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_85d6a42c26d59adb)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_85d6a42c26d59adb)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_85d6a42c26d59adb)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_85d6a42c26d59adb)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_85d6a42c26d59adb)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_85d6a42c26d59adb)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_85d6a42c26d59adb)]
    fn reference_85d6a42c26d59adb(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_85d6a42c26d59adb"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_72a571ddac90107f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_72A571DDAC90107F,
        GROUP_NAME,
        "count_rust_0_9_0_9_72a571ddac90107f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_72a571ddac90107f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_72a571ddac90107f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_72a571ddac90107f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_72a571ddac90107f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_72a571ddac90107f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_72a571ddac90107f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_72a571ddac90107f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_72a571ddac90107f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_72a571ddac90107f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_72a571ddac90107f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_72a571ddac90107f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_72a571ddac90107f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_72a571ddac90107f)]
    fn rust_72a571ddac90107f(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_72a571ddac90107f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_72a571ddac90107f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_72A571DDAC90107F,
        GROUP_NAME,
        "count_rust_0_9_0_9_72a571ddac90107f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_72a571ddac90107f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_72a571ddac90107f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_72a571ddac90107f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_72a571ddac90107f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_72a571ddac90107f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_72a571ddac90107f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_72a571ddac90107f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_72a571ddac90107f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_72a571ddac90107f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_72a571ddac90107f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_72a571ddac90107f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_72a571ddac90107f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_72a571ddac90107f)]
    fn reference_72a571ddac90107f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_72a571ddac90107f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_17cefc10064caa4e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_17CEFC10064CAA4E, GROUP_NAME, "count_rust_r_n_t_17cefc10064caa4e")]
    #[bench::empty(args = (0usize), setup = setup_rust_17cefc10064caa4e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_17cefc10064caa4e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_17cefc10064caa4e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_17cefc10064caa4e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_17cefc10064caa4e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_17cefc10064caa4e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_17cefc10064caa4e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_17cefc10064caa4e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_17cefc10064caa4e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_17cefc10064caa4e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_17cefc10064caa4e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_17cefc10064caa4e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_17cefc10064caa4e)]
    fn rust_17cefc10064caa4e(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_17cefc10064caa4e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_17cefc10064caa4e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_17CEFC10064CAA4E,
        GROUP_NAME,
        "count_rust_r_n_t_17cefc10064caa4e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_17cefc10064caa4e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_17cefc10064caa4e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_17cefc10064caa4e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_17cefc10064caa4e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_17cefc10064caa4e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_17cefc10064caa4e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_17cefc10064caa4e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_17cefc10064caa4e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_17cefc10064caa4e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_17cefc10064caa4e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_17cefc10064caa4e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_17cefc10064caa4e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_17cefc10064caa4e)]
    fn reference_17cefc10064caa4e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_17cefc10064caa4e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8e1cc562f72166c4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8E1CC562F72166C4,
        GROUP_NAME,
        "count_rust_task_a_z_8e1cc562f72166c4"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8e1cc562f72166c4)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8e1cc562f72166c4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8e1cc562f72166c4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8e1cc562f72166c4)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8e1cc562f72166c4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8e1cc562f72166c4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8e1cc562f72166c4)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8e1cc562f72166c4)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8e1cc562f72166c4)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8e1cc562f72166c4)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8e1cc562f72166c4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8e1cc562f72166c4)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8e1cc562f72166c4)]
    fn rust_8e1cc562f72166c4(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8e1cc562f72166c4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8e1cc562f72166c4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8E1CC562F72166C4,
        GROUP_NAME,
        "count_rust_task_a_z_8e1cc562f72166c4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8e1cc562f72166c4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8e1cc562f72166c4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8e1cc562f72166c4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8e1cc562f72166c4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8e1cc562f72166c4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8e1cc562f72166c4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8e1cc562f72166c4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8e1cc562f72166c4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8e1cc562f72166c4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8e1cc562f72166c4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8e1cc562f72166c4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8e1cc562f72166c4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8e1cc562f72166c4)]
    fn reference_8e1cc562f72166c4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8e1cc562f72166c4"
        );
        std::hint::black_box(result)
    }
    fn setup_native_394114cc9ed8d830(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_394114CC9ED8D830,
        GROUP_NAME,
        "count_pcre_a_za_z_a_394114cc9ed8d830"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_394114cc9ed8d830)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_394114cc9ed8d830)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_394114cc9ed8d830)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_394114cc9ed8d830)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_394114cc9ed8d830)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_394114cc9ed8d830)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_394114cc9ed8d830)]
    #[bench::zero_run(args = (7usize), setup = setup_native_394114cc9ed8d830)]
    #[bench::space_run(args = (8usize), setup = setup_native_394114cc9ed8d830)]
    #[bench::newline_run(args = (9usize), setup = setup_native_394114cc9ed8d830)]
    #[bench::alternating(args = (10usize), setup = setup_native_394114cc9ed8d830)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_394114cc9ed8d830)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_394114cc9ed8d830)]
    fn native_394114cc9ed8d830(input: support::Input) -> usize {
        let result = native_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_394114cc9ed8d830"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_394114cc9ed8d830(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_394114CC9ED8D830,
        GROUP_NAME,
        "count_rust_a_za_z_a_394114cc9ed8d830"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_394114cc9ed8d830)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_394114cc9ed8d830)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_394114cc9ed8d830)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_394114cc9ed8d830)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_394114cc9ed8d830)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_394114cc9ed8d830)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_394114cc9ed8d830)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_394114cc9ed8d830)]
    #[bench::space_run(args = (8usize), setup = setup_rust_394114cc9ed8d830)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_394114cc9ed8d830)]
    #[bench::alternating(args = (10usize), setup = setup_rust_394114cc9ed8d830)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_394114cc9ed8d830)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_394114cc9ed8d830)]
    fn rust_394114cc9ed8d830(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_394114cc9ed8d830"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_394114cc9ed8d830(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_394114CC9ED8D830,
        GROUP_NAME,
        "count_rust_a_za_z_a_394114cc9ed8d830"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_394114cc9ed8d830)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_394114cc9ed8d830)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_394114cc9ed8d830)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_394114cc9ed8d830)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_394114cc9ed8d830)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_394114cc9ed8d830)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_394114cc9ed8d830)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_394114cc9ed8d830)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_394114cc9ed8d830)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_394114cc9ed8d830)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_394114cc9ed8d830)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_394114cc9ed8d830)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_394114cc9ed8d830)]
    fn reference_394114cc9ed8d830(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_394114cc9ed8d830"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f3ffd9c90e52bd20(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F3FFD9C90E52BD20,
        GROUP_NAME,
        "count_rust_mot_a_z0_9_f3ffd9c90e52bd20"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f3ffd9c90e52bd20)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f3ffd9c90e52bd20)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f3ffd9c90e52bd20)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f3ffd9c90e52bd20)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f3ffd9c90e52bd20)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f3ffd9c90e52bd20)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f3ffd9c90e52bd20)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f3ffd9c90e52bd20)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f3ffd9c90e52bd20)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f3ffd9c90e52bd20)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f3ffd9c90e52bd20)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f3ffd9c90e52bd20)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f3ffd9c90e52bd20)]
    fn rust_f3ffd9c90e52bd20(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f3ffd9c90e52bd20"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f3ffd9c90e52bd20(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F3FFD9C90E52BD20,
        GROUP_NAME,
        "count_rust_mot_a_z0_9_f3ffd9c90e52bd20"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f3ffd9c90e52bd20)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f3ffd9c90e52bd20)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f3ffd9c90e52bd20)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f3ffd9c90e52bd20)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f3ffd9c90e52bd20)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f3ffd9c90e52bd20)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f3ffd9c90e52bd20)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f3ffd9c90e52bd20)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f3ffd9c90e52bd20)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f3ffd9c90e52bd20)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f3ffd9c90e52bd20)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f3ffd9c90e52bd20)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f3ffd9c90e52bd20)]
    fn reference_f3ffd9c90e52bd20(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f3ffd9c90e52bd20"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_17c9578a963ec3e2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_17C9578A963EC3E2,
        GROUP_NAME,
        "count_rust_field_a_za_z_17c9578a963ec3e2"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_17c9578a963ec3e2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_17c9578a963ec3e2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_17c9578a963ec3e2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_17c9578a963ec3e2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_17c9578a963ec3e2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_17c9578a963ec3e2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_17c9578a963ec3e2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_17c9578a963ec3e2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_17c9578a963ec3e2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_17c9578a963ec3e2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_17c9578a963ec3e2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_17c9578a963ec3e2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_17c9578a963ec3e2)]
    fn rust_17c9578a963ec3e2(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_17c9578a963ec3e2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_17c9578a963ec3e2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_17C9578A963EC3E2,
        GROUP_NAME,
        "count_rust_field_a_za_z_17c9578a963ec3e2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_17c9578a963ec3e2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_17c9578a963ec3e2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_17c9578a963ec3e2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_17c9578a963ec3e2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_17c9578a963ec3e2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_17c9578a963ec3e2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_17c9578a963ec3e2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_17c9578a963ec3e2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_17c9578a963ec3e2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_17c9578a963ec3e2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_17c9578a963ec3e2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_17c9578a963ec3e2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_17c9578a963ec3e2)]
    fn reference_17c9578a963ec3e2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_17c9578a963ec3e2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_698741dd337a9ba9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_698741DD337A9BA9,
        GROUP_NAME,
        "count_rust_setting_a_z_a_698741dd337a9ba9"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_698741dd337a9ba9)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_698741dd337a9ba9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_698741dd337a9ba9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_698741dd337a9ba9)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_698741dd337a9ba9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_698741dd337a9ba9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_698741dd337a9ba9)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_698741dd337a9ba9)]
    #[bench::space_run(args = (8usize), setup = setup_rust_698741dd337a9ba9)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_698741dd337a9ba9)]
    #[bench::alternating(args = (10usize), setup = setup_rust_698741dd337a9ba9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_698741dd337a9ba9)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_698741dd337a9ba9)]
    fn rust_698741dd337a9ba9(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_698741dd337a9ba9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_698741dd337a9ba9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_698741DD337A9BA9,
        GROUP_NAME,
        "count_rust_setting_a_z_a_698741dd337a9ba9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_698741dd337a9ba9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_698741dd337a9ba9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_698741dd337a9ba9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_698741dd337a9ba9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_698741dd337a9ba9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_698741dd337a9ba9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_698741dd337a9ba9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_698741dd337a9ba9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_698741dd337a9ba9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_698741dd337a9ba9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_698741dd337a9ba9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_698741dd337a9ba9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_698741dd337a9ba9)]
    fn reference_698741dd337a9ba9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_698741dd337a9ba9"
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
                criterion::BenchmarkId::new(RUST_08ED5810AA3151DE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_08ed5810aa3151de(regime);
                    bencher.iter(|| rust_08ed5810aa3151de(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_08ED5810AA3151DE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_08ed5810aa3151de(regime);
                    bencher.iter(|| reference_08ed5810aa3151de(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1E60DD43A5B65BDE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1e60dd43a5b65bde(regime);
                    bencher.iter(|| rust_1e60dd43a5b65bde(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1E60DD43A5B65BDE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1e60dd43a5b65bde(regime);
                    bencher.iter(|| reference_1e60dd43a5b65bde(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_40D48CE3818F3E1B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_40d48ce3818f3e1b(regime);
                    bencher.iter(|| rust_40d48ce3818f3e1b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_40D48CE3818F3E1B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_40d48ce3818f3e1b(regime);
                    bencher.iter(|| reference_40d48ce3818f3e1b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_924F2FBA15A5FE89.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_924f2fba15a5fe89(regime);
                    bencher.iter(|| rust_924f2fba15a5fe89(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_924F2FBA15A5FE89.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_924f2fba15a5fe89(regime);
                    bencher.iter(|| reference_924f2fba15a5fe89(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A0B4701E033E7C49.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a0b4701e033e7c49(regime);
                    bencher.iter(|| rust_a0b4701e033e7c49(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A0B4701E033E7C49.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a0b4701e033e7c49(regime);
                    bencher.iter(|| reference_a0b4701e033e7c49(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BDC61E8FEBF40935.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_bdc61e8febf40935(regime);
                    bencher.iter(|| rust_bdc61e8febf40935(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BDC61E8FEBF40935.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_bdc61e8febf40935(regime);
                    bencher.iter(|| reference_bdc61e8febf40935(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_EA2C2971E52EB009.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ea2c2971e52eb009(regime);
                    bencher.iter(|| rust_ea2c2971e52eb009(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_EA2C2971E52EB009.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ea2c2971e52eb009(regime);
                    bencher.iter(|| reference_ea2c2971e52eb009(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F2124C6D54C36551.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f2124c6d54c36551(regime);
                    bencher.iter(|| rust_f2124c6d54c36551(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F2124C6D54C36551.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f2124c6d54c36551(regime);
                    bencher.iter(|| reference_f2124c6d54c36551(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_EC2566904475F001.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ec2566904475f001(regime);
                    bencher.iter(|| rust_ec2566904475f001(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_EC2566904475F001.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ec2566904475f001(regime);
                    bencher.iter(|| reference_ec2566904475f001(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F04370AF11752401.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f04370af11752401(regime);
                    bencher.iter(|| rust_f04370af11752401(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F04370AF11752401.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f04370af11752401(regime);
                    bencher.iter(|| reference_f04370af11752401(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4CD99463A871B5F8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4cd99463a871b5f8(regime);
                    bencher.iter(|| rust_4cd99463a871b5f8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4CD99463A871B5F8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4cd99463a871b5f8(regime);
                    bencher.iter(|| reference_4cd99463a871b5f8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_49B53E2B1BCCE72C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_49b53e2b1bcce72c(regime);
                    bencher.iter(|| rust_49b53e2b1bcce72c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_49B53E2B1BCCE72C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_49b53e2b1bcce72c(regime);
                    bencher.iter(|| reference_49b53e2b1bcce72c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_12AC8CD544D4DD91.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_12ac8cd544d4dd91(regime);
                    bencher.iter(|| rust_12ac8cd544d4dd91(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_12AC8CD544D4DD91.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_12ac8cd544d4dd91(regime);
                    bencher.iter(|| reference_12ac8cd544d4dd91(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3E21C4A92561E102.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3e21c4a92561e102(regime);
                    bencher.iter(|| rust_3e21c4a92561e102(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3E21C4A92561E102.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3e21c4a92561e102(regime);
                    bencher.iter(|| reference_3e21c4a92561e102(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E8957D17BBE20F5F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e8957d17bbe20f5f(regime);
                    bencher.iter(|| rust_e8957d17bbe20f5f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E8957D17BBE20F5F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e8957d17bbe20f5f(regime);
                    bencher.iter(|| reference_e8957d17bbe20f5f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F00DC1F5B5DBC169.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f00dc1f5b5dbc169(regime);
                    bencher.iter(|| rust_f00dc1f5b5dbc169(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F00DC1F5B5DBC169.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f00dc1f5b5dbc169(regime);
                    bencher.iter(|| reference_f00dc1f5b5dbc169(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_547340F021141EEF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_547340f021141eef(regime);
                    bencher.iter(|| rust_547340f021141eef(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_547340F021141EEF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_547340f021141eef(regime);
                    bencher.iter(|| reference_547340f021141eef(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7C54882CCAE1B5A2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7c54882ccae1b5a2(regime);
                    bencher.iter(|| rust_7c54882ccae1b5a2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7C54882CCAE1B5A2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7c54882ccae1b5a2(regime);
                    bencher.iter(|| reference_7c54882ccae1b5a2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C43B58A45048129F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c43b58a45048129f(regime);
                    bencher.iter(|| rust_c43b58a45048129f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C43B58A45048129F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c43b58a45048129f(regime);
                    bencher.iter(|| reference_c43b58a45048129f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6208AF4641F3FE46.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6208af4641f3fe46(regime);
                    bencher.iter(|| rust_6208af4641f3fe46(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6208AF4641F3FE46.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6208af4641f3fe46(regime);
                    bencher.iter(|| reference_6208af4641f3fe46(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F503C5EA44A8B578.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f503c5ea44a8b578(regime);
                    bencher.iter(|| rust_f503c5ea44a8b578(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F503C5EA44A8B578.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f503c5ea44a8b578(regime);
                    bencher.iter(|| reference_f503c5ea44a8b578(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B7340B8960A77091.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b7340b8960a77091(regime);
                    bencher.iter(|| rust_b7340b8960a77091(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B7340B8960A77091.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b7340b8960a77091(regime);
                    bencher.iter(|| reference_b7340b8960a77091(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_516AB4DA9F9B677A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_516ab4da9f9b677a(regime);
                    bencher.iter(|| native_516ab4da9f9b677a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_516AB4DA9F9B677A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_516ab4da9f9b677a(regime);
                    bencher.iter(|| rust_516ab4da9f9b677a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_516AB4DA9F9B677A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_516ab4da9f9b677a(regime);
                    bencher.iter(|| reference_516ab4da9f9b677a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_227A497FD1418A19.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_227a497fd1418a19(regime);
                    bencher.iter(|| rust_227a497fd1418a19(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_227A497FD1418A19.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_227a497fd1418a19(regime);
                    bencher.iter(|| reference_227a497fd1418a19(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_85D6A42C26D59ADB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_85d6a42c26d59adb(regime);
                    bencher.iter(|| rust_85d6a42c26d59adb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_85D6A42C26D59ADB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_85d6a42c26d59adb(regime);
                    bencher.iter(|| reference_85d6a42c26d59adb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_72A571DDAC90107F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_72a571ddac90107f(regime);
                    bencher.iter(|| rust_72a571ddac90107f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_72A571DDAC90107F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_72a571ddac90107f(regime);
                    bencher.iter(|| reference_72a571ddac90107f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_17CEFC10064CAA4E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_17cefc10064caa4e(regime);
                    bencher.iter(|| rust_17cefc10064caa4e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_17CEFC10064CAA4E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_17cefc10064caa4e(regime);
                    bencher.iter(|| reference_17cefc10064caa4e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8E1CC562F72166C4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8e1cc562f72166c4(regime);
                    bencher.iter(|| rust_8e1cc562f72166c4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8E1CC562F72166C4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8e1cc562f72166c4(regime);
                    bencher.iter(|| reference_8e1cc562f72166c4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_394114CC9ED8D830.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_394114cc9ed8d830(regime);
                    bencher.iter(|| native_394114cc9ed8d830(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_394114CC9ED8D830.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_394114cc9ed8d830(regime);
                    bencher.iter(|| rust_394114cc9ed8d830(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_394114CC9ED8D830.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_394114cc9ed8d830(regime);
                    bencher.iter(|| reference_394114cc9ed8d830(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F3FFD9C90E52BD20.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f3ffd9c90e52bd20(regime);
                    bencher.iter(|| rust_f3ffd9c90e52bd20(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F3FFD9C90E52BD20.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f3ffd9c90e52bd20(regime);
                    bencher.iter(|| reference_f3ffd9c90e52bd20(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_17C9578A963EC3E2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_17c9578a963ec3e2(regime);
                    bencher.iter(|| rust_17c9578a963ec3e2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_17C9578A963EC3E2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_17c9578a963ec3e2(regime);
                    bencher.iter(|| reference_17c9578a963ec3e2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_698741DD337A9BA9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_698741dd337a9ba9(regime);
                    bencher.iter(|| rust_698741dd337a9ba9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_698741DD337A9BA9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_698741dd337a9ba9(regime);
                    bencher.iter(|| reference_698741dd337a9ba9(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [RUST_08ED5810AA3151DE , REFERENCE_08ED5810AA3151DE , RUST_1E60DD43A5B65BDE , REFERENCE_1E60DD43A5B65BDE , RUST_40D48CE3818F3E1B , REFERENCE_40D48CE3818F3E1B , RUST_924F2FBA15A5FE89 , REFERENCE_924F2FBA15A5FE89 , RUST_A0B4701E033E7C49 , REFERENCE_A0B4701E033E7C49 , RUST_BDC61E8FEBF40935 , REFERENCE_BDC61E8FEBF40935 , RUST_EA2C2971E52EB009 , REFERENCE_EA2C2971E52EB009 , RUST_F2124C6D54C36551 , REFERENCE_F2124C6D54C36551 , RUST_EC2566904475F001 , REFERENCE_EC2566904475F001 , RUST_F04370AF11752401 , REFERENCE_F04370AF11752401 , RUST_4CD99463A871B5F8 , REFERENCE_4CD99463A871B5F8 , RUST_49B53E2B1BCCE72C , REFERENCE_49B53E2B1BCCE72C , RUST_12AC8CD544D4DD91 , REFERENCE_12AC8CD544D4DD91 , RUST_3E21C4A92561E102 , REFERENCE_3E21C4A92561E102 , RUST_E8957D17BBE20F5F , REFERENCE_E8957D17BBE20F5F , RUST_F00DC1F5B5DBC169 , REFERENCE_F00DC1F5B5DBC169 , RUST_547340F021141EEF , REFERENCE_547340F021141EEF , RUST_7C54882CCAE1B5A2 , REFERENCE_7C54882CCAE1B5A2 , RUST_C43B58A45048129F , REFERENCE_C43B58A45048129F , RUST_6208AF4641F3FE46 , REFERENCE_6208AF4641F3FE46 , RUST_F503C5EA44A8B578 , REFERENCE_F503C5EA44A8B578 , RUST_B7340B8960A77091 , REFERENCE_B7340B8960A77091 , NATIVE_516AB4DA9F9B677A , RUST_516AB4DA9F9B677A , REFERENCE_516AB4DA9F9B677A , RUST_227A497FD1418A19 , REFERENCE_227A497FD1418A19 , RUST_85D6A42C26D59ADB , REFERENCE_85D6A42C26D59ADB , RUST_72A571DDAC90107F , REFERENCE_72A571DDAC90107F , RUST_17CEFC10064CAA4E , REFERENCE_17CEFC10064CAA4E , RUST_8E1CC562F72166C4 , REFERENCE_8E1CC562F72166C4 , NATIVE_394114CC9ED8D830 , RUST_394114CC9ED8D830 , REFERENCE_394114CC9ED8D830 , RUST_F3FFD9C90E52BD20 , REFERENCE_F3FFD9C90E52BD20 , RUST_17C9578A963EC3E2 , REFERENCE_17C9578A963EC3E2 , RUST_698741DD337A9BA9 , REFERENCE_698741DD337A9BA9] , } , } ,);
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
