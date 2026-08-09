//! Count workloads for related pcre expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_pcre_nested_repeat_ascii_anchored_001";
regexity::regex!(Native0, "^([0-9a-f]{2}:){5}[0-9a-f]{2}$", dialect = Pcre);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "^([0-9a-f]{2}:){5}[0-9a-f]{2}$", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(
    Native1,
    "^([0-9a-f]{2}\\.){3}[0-9a-f]{2}\\z",
    dialect = Pcre
);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "^([0-9a-f]{2}\\.){3}[0-9a-f]{2}\\z", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(Native2, "^([a-f0-9]{2}:){5}[a-f0-9]{2}$", dialect = Pcre);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, "^([a-f0-9]{2}:){5}[a-f0-9]{2}$", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(
    Native3,
    "^([a-f0-9]{2}:){3}ff:fe(:[a-f0-9]{2}){3}$",
    dialect = Pcre
);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(
    Rust3,
    "^([a-f0-9]{2}:){3}ff:fe(:[a-f0-9]{2}){3}$",
    dialect = Rust
);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(
    Native4,
    "^([a-zA-Z0-9-._~!$&\\'()*+,;=]|%[[:xdigit:]]{2}){1,254}$",
    dialect = Pcre
);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(
    Rust4,
    "^([a-zA-Z0-9-._~!$&\\'()*+,;=]|%[[:xdigit:]]{2}){1,254}$",
    dialect = Rust
);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(
    Native5,
    "\\A(?:[a-f0-9]{1,4}:){7}[a-f0-9]{1,4}\\z",
    dialect = Pcre
);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(
    Rust5,
    "\\A(?:[a-f0-9]{1,4}:){7}[a-f0-9]{1,4}\\z",
    dialect = Rust
);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(Native6, "^[a-z]{2}(?:-[a-z0-9]+)+-[0-9]+$", dialect = Pcre);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Rust6, "^[a-z]{2}(?:-[a-z0-9]+)+-[0-9]+$", dialect = Rust);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(
    Native7,
    "^[0-9a-fA-F]{8}(-[0-9a-fA-F]{4}){3}-[0-9a-fA-F]{12}$",
    dialect = Pcre
);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(
    Rust7,
    "^[0-9a-fA-F]{8}(-[0-9a-fA-F]{4}){3}-[0-9a-fA-F]{12}$",
    dialect = Rust
);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(
    Native8,
    "^[0-9a-f]{8}(?:-[0-9a-f]{4}){2}-[89ab][0-9a-f]{3}-[0-9a-f]{12}$",
    dialect = Pcre
);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(
    Rust8,
    "^[0-9a-f]{8}(?:-[0-9a-f]{4}){2}-[89ab][0-9a-f]{3}-[0-9a-f]{12}$",
    dialect = Rust
);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(
    Native9,
    "^[0-9a-f]{8}(?:-[0-9a-f]{4}){3}-[0-9a-f]{12}$",
    dialect = Pcre
);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(
    Rust9,
    "^[0-9a-f]{8}(?:-[0-9a-f]{4}){3}-[0-9a-f]{12}$",
    dialect = Rust
);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(
    Native10,
    "^[a-zA-Z0-9]{1,4}((-)[a-zA-Z0-9]{1,4})?$",
    dialect = Pcre
);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(
    Rust10,
    "^[a-zA-Z0-9]{1,4}((-)[a-zA-Z0-9]{1,4})?$",
    dialect = Rust
);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(Native11, "^[a-zA-Z]{2}(-[a-zA-Z]{2})?$", dialect = Pcre);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Rust11, "^[a-zA-Z]{2}(-[a-zA-Z]{2})?$", dialect = Rust);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(Native12, "^[0-9]{1,10}(\\.[0-9]{1,9})?$", dialect = Pcre);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Rust12, "^[0-9]{1,10}(\\.[0-9]{1,9})?$", dialect = Rust);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(
    Native13,
    "^[a-zA-Z]{2,3}(?:[-_][a-zA-Z0-9]{2,8})?$",
    dialect = Pcre
);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(
    Rust13,
    "^[a-zA-Z]{2,3}(?:[-_][a-zA-Z0-9]{2,8})?$",
    dialect = Rust
);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(Native14, "^([a-zA-Z0-9]*\\/)*", dialect = Pcre);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(Rust14, "^([a-zA-Z0-9]*\\/)*", dialect = Rust);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(Native15, "^(?:[a-z0-9_]+-)*[a-z0-9_]+$", dialect = Pcre);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Rust15, "^(?:[a-z0-9_]+-)*[a-z0-9_]+$", dialect = Rust);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(
    Native16,
    "^[v= ]*(([0-9]+)(\\.([0-9]+)(\\.([0-9]+)(-([0-9]+))?(-?([a-zA-Z-+][a-zA-Z0-9.\\-:]*)?)?)?)?)$",
    dialect = Pcre
);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(
    Rust16,
    "^[v= ]*(([0-9]+)(\\.([0-9]+)(\\.([0-9]+)(-([0-9]+))?(-?([a-zA-Z-+][a-zA-Z0-9.\\-:]*)?)?)?)?)$",
    dialect = Rust
);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(
    Native17,
    "^(([A-Z][a-zA-Z0-9_]{0,63}):){0,1}([a-zA-Z0-9_]{0,64})",
    dialect = Pcre
);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(
    Rust17,
    "^(([A-Z][a-zA-Z0-9_]{0,63}):){0,1}([a-zA-Z0-9_]{0,64})",
    dialect = Rust
);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(
    Native18,
    "^([a-zA-Z0-9][a-zA-Z0-9\\-_]*\\.)?drupal\\.org$",
    dialect = Pcre
);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(
    Rust18,
    "^([a-zA-Z0-9][a-zA-Z0-9\\-_]*\\.)?drupal\\.org$",
    dialect = Rust
);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(Native19, "^([a-z]+:)?//", dialect = Pcre);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(Rust19, "^([a-z]+:)?//", dialect = Rust);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(Native20, "^([a-z0-9]+:)?//", dialect = Pcre);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(Rust20, "^([a-z0-9]+:)?//", dialect = Rust);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(
    Native21,
    "^([a-z0-9_.-]*\\/)?[a-z0-9_.-]*\\.php$",
    dialect = Pcre
);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(
    Rust21,
    "^([a-z0-9_.-]*\\/)?[a-z0-9_.-]*\\.php$",
    dialect = Rust
);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(Native22, "^(https?://)?(www\\.)?", dialect = Pcre);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(Rust22, "^(https?://)?(www\\.)?", dialect = Rust);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(Native23, "^(https?:)?//", dialect = Pcre);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(Rust23, "^(https?:)?//", dialect = Rust);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(Native24, "^(https?:)?//goo\\.gl/maps/", dialect = Pcre);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(Rust24, "^(https?:)?//goo\\.gl/maps/", dialect = Rust);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(
    Native25,
    "^(https?:)?\\/\\/[$~:;#,%&_=\\(\\)\\[\\]\\.\\? \\+\\-@\\/a-zA-Z0-9]+$",
    dialect = Pcre
);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(
    Rust25,
    "^(https?:)?\\/\\/[$~:;#,%&_=\\(\\)\\[\\]\\.\\? \\+\\-@\\/a-zA-Z0-9]+$",
    dialect = Rust
);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(
    Native26,
    "^(\\+)?([0-9]{1,3}(\\(0\\))?)?[0-9\\/\\-]{5,}[0-9]$",
    dialect = Pcre
);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(
    Rust26,
    "^(\\+)?([0-9]{1,3}(\\(0\\))?)?[0-9\\/\\-]{5,}[0-9]$",
    dialect = Rust
);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(Native27, "^(https?|feed)?$", dialect = Pcre);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(Rust27, "^(https?|feed)?$", dialect = Rust);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(Native28, "^[+-]?[0-9]+(\\.[0-9]+)?$", dialect = Pcre);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(Rust28, "^[+-]?[0-9]+(\\.[0-9]+)?$", dialect = Rust);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(Native29, "^\\-?(0|[1-9]([0-9_]*[0-9])?)$", dialect = Pcre);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(Rust29, "^\\-?(0|[1-9]([0-9_]*[0-9])?)$", dialect = Rust);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(Native30, "^[#]?([0-9a-fA-F]{3}){1,2}$", dialect = Pcre);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(Rust30, "^[#]?([0-9a-fA-F]{3}){1,2}$", dialect = Rust);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(
    Native31,
    "\\A(?:::)?(?:[a-f0-9]{1,4}:){6}[a-f0-9]{1,4}(?:::)?\\z",
    dialect = Pcre
);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(
    Rust31,
    "\\A(?:::)?(?:[a-f0-9]{1,4}:){6}[a-f0-9]{1,4}(?:::)?\\z",
    dialect = Rust
);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 9682usize,
        id: "639cda04841e0ac3",
        pattern: "^([0-9a-f]{2}:){5}[0-9a-f]{2}$",
        engine: "PCRE",
        url: "https://github.com/cornet/ccze/blob/da40b194db910de610faccbabe559ed79c0b4411/src/ccze-wordcolor.c",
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
        index: 9683usize,
        id: "863add79ad6ac6a3",
        pattern: "^([0-9a-f]{2}\\.){3}[0-9a-f]{2}\\z",
        engine: "PHP PCRE2",
        url: "https://github.com/laminas/laminas-validator/blob/2642e9c0d4d6bee64e87370992ddabe89ea131d7/src/Ip.php",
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
        index: 9821usize,
        id: "ac86ebcae5f097a3",
        pattern: "^([a-f0-9]{2}:){5}[a-f0-9]{2}$",
        engine: "PHP PCRE2",
        url: "https://github.com/MISP/MISP/blob/843b67445060e4da71ebf75cc4a9646c301f749d/app/Lib/Tools/AttributeValidationTool.php",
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
        index: 9820usize,
        id: "71c3f0349f81d732",
        pattern: "^([a-f0-9]{2}:){3}ff:fe(:[a-f0-9]{2}){3}$",
        engine: "PHP PCRE2",
        url: "https://github.com/MISP/MISP/blob/843b67445060e4da71ebf75cc4a9646c301f749d/app/Lib/Tools/AttributeValidationTool.php",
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
        index: 9834usize,
        id: "9492d3f725eac0c2",
        pattern: "^([a-zA-Z0-9-._~!$&\\'()*+,;=]|%[[:xdigit:]]{2}){1,254}$",
        engine: "PHP PCRE2",
        url: "https://github.com/laminas/laminas-validator/blob/2642e9c0d4d6bee64e87370992ddabe89ea131d7/src/Hostname.php",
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
        index: 6993usize,
        id: "5a0373ab56ab7e29",
        pattern: "\\A(?:[a-f0-9]{1,4}:){7}[a-f0-9]{1,4}\\z",
        engine: "PHP PCRE2",
        url: "https://github.com/laminas/laminas-validator/blob/2642e9c0d4d6bee64e87370992ddabe89ea131d7/src/Ip.php",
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
        index: 11656usize,
        id: "8894fe8bea9c8fa8",
        pattern: "^[a-z]{2}(?:-[a-z0-9]+)+-[0-9]+$",
        engine: "PHP PCRE2",
        url: "https://github.com/matomo-org/matomo/blob/0dc026007b69a7da2294e3f8ae51270937ec9206/plugins/AIProviders/Provider/Bedrock.php",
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
        index: 11089usize,
        id: "02a2d761a05a0d56",
        pattern: "^[0-9a-fA-F]{8}(-[0-9a-fA-F]{4}){3}-[0-9a-fA-F]{12}$",
        engine: "PHP PCRE2",
        url: "https://github.com/MISP/MISP/blob/843b67445060e4da71ebf75cc4a9646c301f749d/app/Lib/Tools/AttributeValidationTool.php",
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
        index: 11106usize,
        id: "330895691d45db0a",
        pattern: "^[0-9a-f]{8}(?:-[0-9a-f]{4}){2}-[89ab][0-9a-f]{3}-[0-9a-f]{12}$",
        engine: "PHP PCRE2",
        url: "https://github.com/symfony/symfony/blob/93fcc92c8bf9b9e444da19e2e24d801d39634bde/src/Symfony/Component/Uid/Uuid.php",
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
        index: 11107usize,
        id: "f4a5f8d2bdb10925",
        pattern: "^[0-9a-f]{8}(?:-[0-9a-f]{4}){3}-[0-9a-f]{12}$",
        engine: "PHP PCRE2",
        url: "https://github.com/symfony/symfony/blob/93fcc92c8bf9b9e444da19e2e24d801d39634bde/src/Symfony/Component/Uid/Uuid.php",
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
        index: 11523usize,
        id: "53713295f7f7039d",
        pattern: "^[a-zA-Z0-9]{1,4}((-)[a-zA-Z0-9]{1,4})?$",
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
        index: 11588usize,
        id: "7cbce6aaaa2d4be8",
        pattern: "^[a-zA-Z]{2}(-[a-zA-Z]{2})?$",
        engine: "PHP PCRE2",
        url: "https://github.com/PrestaShop/PrestaShop/blob/240824bcc7d68af4651202816394296651ab013d/classes/Validate.php",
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
        index: 11064usize,
        id: "98ba772884cba0cf",
        pattern: "^[0-9]{1,10}(\\.[0-9]{1,9})?$",
        engine: "PHP PCRE2",
        url: "https://github.com/PrestaShop/PrestaShop/blob/240824bcc7d68af4651202816394296651ab013d/classes/Validate.php",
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
        index: 11584usize,
        id: "347339062a8c6c73",
        pattern: "^[a-zA-Z]{2,3}(?:[-_][a-zA-Z0-9]{2,8})?$",
        engine: "PHP PCRE2",
        url: "https://github.com/getgrav/grav/blob/893845561609a74f92cc08a2dd6ed458bcf3734c/system/src/Grav/Common/Language/Language.php",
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
        index: 9842usize,
        id: "777be2cb4bd12347",
        pattern: "^([a-zA-Z0-9]*\\/)*",
        engine: "Perl Regexp",
        url: "https://github.com/oetiker/SmokePing/blob/54e23d2e48841e1579853dd45d0ed934965ef80a/bin/tSmoke",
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
        index: 9154usize,
        id: "0fcfc005ca80fef2",
        pattern: "^(?:[a-z0-9_]+-)*[a-z0-9_]+$",
        engine: "PHP PCRE2",
        url: "https://github.com/yiisoft/yii2/blob/66f00d18a29b520f85e8e8f1e32d1e7e7b556cac/framework/base/Controller.php",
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
        index: 11682usize,
        id: "a565ea1f2ac5e14f",
        pattern: "^[v= ]*(([0-9]+)(\\.([0-9]+)(\\.([0-9]+)(-([0-9]+))?(-?([a-zA-Z-+][a-zA-Z0-9.\\-:]*)?)?)?)?)$",
        engine: "PHP PCRE2",
        url: "https://github.com/sebastianbergmann/phpunit/blob/20921d932420dd756331a2cae657b7b528933c4d/build/scripts/phar-manifest.php",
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
        index: 8800usize,
        id: "59f79fc274fb36ae",
        pattern: "^(([A-Z][a-zA-Z0-9_]{0,63}):){0,1}([a-zA-Z0-9_]{0,64})",
        engine: "W3C XML Schema regex",
        url: "https://github.com/Autodesk/AutomaticComponentToolkit/blob/33422936d34156d0d683e8ab363a8e10b14491c6/Source/ACT.xsd",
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
        index: 9844usize,
        id: "6be6729902e4d6bb",
        pattern: "^([a-zA-Z0-9][a-zA-Z0-9\\-_]*\\.)?drupal\\.org$",
        engine: "PHP PCRE2",
        url: "https://github.com/drupal/drupal/blob/02579164af871a3c0bd72addf198c7adc303b76b/core/modules/announcements_feed/src/AnnounceFetcher.php",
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
        index: 9864usize,
        id: "4b6cd163a5817618",
        pattern: "^([a-z]+:)?//",
        engine: "PHP PCRE2",
        url: "https://github.com/bcit-ci/CodeIgniter/blob/3658d731eaabe6117298a105ffb5b9dd59e190ce/system/helpers/html_helper.php",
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
        index: 9828usize,
        id: "b651b3436f2e9bf2",
        pattern: "^([a-z0-9]+:)?//",
        engine: "PHP PCRE2",
        url: "https://github.com/cakephp/cakephp/blob/df4da586b88909ae6929a3eba69d7aba5b6e21dc/src/Routing/Asset.php",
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
        index: 9829usize,
        id: "bd788f75ac1d1e00",
        pattern: "^([a-z0-9_.-]*\\/)?[a-z0-9_.-]*\\.php$",
        engine: "PHP PCRE2",
        url: "https://github.com/PrestaShop/PrestaShop/blob/240824bcc7d68af4651202816394296651ab013d/classes/Meta.php",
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
        index: 10175usize,
        id: "d11403e20d0b993e",
        pattern: "^(https?://)?(www\\.)?",
        engine: "PHP PCRE2",
        url: "https://github.com/WordPress/wordpress-develop/blob/3f5fdc537810c3b11f8084f3d35398edad5f8f35/src/wp-includes/admin-bar.php",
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
        index: 10164usize,
        id: "78cf7cb385898eb7",
        pattern: "^(https?:)?//",
        engine: "PHP PCRE2",
        url: "https://github.com/WordPress/wordpress-develop/blob/3f5fdc537810c3b11f8084f3d35398edad5f8f35/src/wp-includes/l10n.php",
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
        index: 10171usize,
        id: "a6306f86d1200574",
        pattern: "^(https?:)?//goo\\.gl/maps/",
        engine: "Ruby Onigmo",
        url: "https://github.com/discourse/discourse/blob/ed9f07d9f5cebcd9160c149cd179de98256e5dea/lib/onebox/engine/google_maps_onebox.rb",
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
        index: 10173usize,
        id: "1fac3ee154ae4164",
        pattern: "^(https?:)?\\/\\/[$~:;#,%&_=\\(\\)\\[\\]\\.\\? \\+\\-@\\/a-zA-Z0-9]+$",
        engine: "PHP PCRE2",
        url: "https://github.com/PrestaShop/PrestaShop/blob/240824bcc7d68af4651202816394296651ab013d/classes/Validate.php",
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
        index: 9889usize,
        id: "59d8fb930963f4ee",
        pattern: "^(\\+)?([0-9]{1,3}(\\(0\\))?)?[0-9\\/\\-]{5,}[0-9]$",
        engine: "PHP PCRE2",
        url: "https://github.com/MISP/MISP/blob/843b67445060e4da71ebf75cc4a9646c301f749d/app/Lib/Tools/ComplexTypeTool.php",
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
        index: 10182usize,
        id: "3b1dc5c75d513701",
        pattern: "^(https?|feed)?$",
        engine: "PHP PCRE2",
        url: "https://github.com/WordPress/wordpress-develop/blob/3f5fdc537810c3b11f8084f3d35398edad5f8f35/src/wp-includes/SimplePie/src/Locator.php",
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
        index: 10972usize,
        id: "117e7c02eb0b0916",
        pattern: "^[+-]?[0-9]+(\\.[0-9]+)?$",
        engine: "PHP PCRE2",
        url: "https://github.com/symfony/symfony/blob/93fcc92c8bf9b9e444da19e2e24d801d39634bde/src/Symfony/Component/Config/Util/XmlUtils.php",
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
        index: 11772usize,
        id: "ce1a6bc919360418",
        pattern: "^\\-?(0|[1-9]([0-9_]*[0-9])?)$",
        engine: "PHP PCRE2",
        url: "https://github.com/vimeo/psalm/blob/7385c402699026d000ccce5f96415257c0ccc0d0/src/Psalm/Internal/Type/TypeParser.php",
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
        index: 10946usize,
        id: "5ee76cc1ca0c3f28",
        pattern: "^[#]?([0-9a-fA-F]{3}){1,2}$",
        engine: "PHP PCRE2",
        url: "https://github.com/drupal/drupal/blob/02579164af871a3c0bd72addf198c7adc303b76b/core/lib/Drupal/Component/Utility/Color.php",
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
        index: 6990usize,
        id: "6c29705cace8abe0",
        pattern: "\\A(?:::)?(?:[a-f0-9]{1,4}:){6}[a-f0-9]{1,4}(?:::)?\\z",
        engine: "PHP PCRE2",
        url: "https://github.com/laminas/laminas-validator/blob/2642e9c0d4d6bee64e87370992ddabe89ea131d7/src/Ip.php",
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
    fn setup_native_639cda04841e0ac3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_639CDA04841E0AC3,
        GROUP_NAME,
        "count_pcre_0_9a_f_2_639cda04841e0ac3"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_639cda04841e0ac3)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_639cda04841e0ac3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_639cda04841e0ac3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_639cda04841e0ac3)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_639cda04841e0ac3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_639cda04841e0ac3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_639cda04841e0ac3)]
    #[bench::zero_run(args = (7usize), setup = setup_native_639cda04841e0ac3)]
    #[bench::space_run(args = (8usize), setup = setup_native_639cda04841e0ac3)]
    #[bench::newline_run(args = (9usize), setup = setup_native_639cda04841e0ac3)]
    #[bench::alternating(args = (10usize), setup = setup_native_639cda04841e0ac3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_639cda04841e0ac3)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_639cda04841e0ac3)]
    fn native_639cda04841e0ac3(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_639cda04841e0ac3"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_639cda04841e0ac3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_639CDA04841E0AC3,
        GROUP_NAME,
        "count_rust_0_9a_f_2_639cda04841e0ac3"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_639cda04841e0ac3)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_639cda04841e0ac3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_639cda04841e0ac3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_639cda04841e0ac3)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_639cda04841e0ac3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_639cda04841e0ac3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_639cda04841e0ac3)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_639cda04841e0ac3)]
    #[bench::space_run(args = (8usize), setup = setup_rust_639cda04841e0ac3)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_639cda04841e0ac3)]
    #[bench::alternating(args = (10usize), setup = setup_rust_639cda04841e0ac3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_639cda04841e0ac3)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_639cda04841e0ac3)]
    fn rust_639cda04841e0ac3(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_639cda04841e0ac3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_639cda04841e0ac3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_639CDA04841E0AC3,
        GROUP_NAME,
        "count_rust_0_9a_f_2_639cda04841e0ac3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_639cda04841e0ac3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_639cda04841e0ac3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_639cda04841e0ac3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_639cda04841e0ac3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_639cda04841e0ac3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_639cda04841e0ac3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_639cda04841e0ac3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_639cda04841e0ac3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_639cda04841e0ac3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_639cda04841e0ac3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_639cda04841e0ac3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_639cda04841e0ac3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_639cda04841e0ac3)]
    fn reference_639cda04841e0ac3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_639cda04841e0ac3"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_863add79ad6ac6a3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_863ADD79AD6AC6A3,
        GROUP_NAME,
        "count_rust_0_9a_f_2_863add79ad6ac6a3"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_863add79ad6ac6a3)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_863add79ad6ac6a3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_863add79ad6ac6a3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_863add79ad6ac6a3)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_863add79ad6ac6a3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_863add79ad6ac6a3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_863add79ad6ac6a3)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_863add79ad6ac6a3)]
    #[bench::space_run(args = (8usize), setup = setup_rust_863add79ad6ac6a3)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_863add79ad6ac6a3)]
    #[bench::alternating(args = (10usize), setup = setup_rust_863add79ad6ac6a3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_863add79ad6ac6a3)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_863add79ad6ac6a3)]
    fn rust_863add79ad6ac6a3(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_863add79ad6ac6a3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_863add79ad6ac6a3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_863ADD79AD6AC6A3,
        GROUP_NAME,
        "count_rust_0_9a_f_2_863add79ad6ac6a3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_863add79ad6ac6a3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_863add79ad6ac6a3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_863add79ad6ac6a3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_863add79ad6ac6a3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_863add79ad6ac6a3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_863add79ad6ac6a3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_863add79ad6ac6a3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_863add79ad6ac6a3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_863add79ad6ac6a3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_863add79ad6ac6a3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_863add79ad6ac6a3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_863add79ad6ac6a3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_863add79ad6ac6a3)]
    fn reference_863add79ad6ac6a3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_863add79ad6ac6a3"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ac86ebcae5f097a3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_AC86EBCAE5F097A3,
        GROUP_NAME,
        "count_pcre_a_f0_9_2_ac86ebcae5f097a3"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ac86ebcae5f097a3)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ac86ebcae5f097a3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ac86ebcae5f097a3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ac86ebcae5f097a3)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ac86ebcae5f097a3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ac86ebcae5f097a3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ac86ebcae5f097a3)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ac86ebcae5f097a3)]
    #[bench::space_run(args = (8usize), setup = setup_native_ac86ebcae5f097a3)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ac86ebcae5f097a3)]
    #[bench::alternating(args = (10usize), setup = setup_native_ac86ebcae5f097a3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ac86ebcae5f097a3)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ac86ebcae5f097a3)]
    fn native_ac86ebcae5f097a3(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ac86ebcae5f097a3"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ac86ebcae5f097a3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_AC86EBCAE5F097A3,
        GROUP_NAME,
        "count_rust_a_f0_9_2_ac86ebcae5f097a3"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ac86ebcae5f097a3)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ac86ebcae5f097a3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ac86ebcae5f097a3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ac86ebcae5f097a3)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ac86ebcae5f097a3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ac86ebcae5f097a3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ac86ebcae5f097a3)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ac86ebcae5f097a3)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ac86ebcae5f097a3)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ac86ebcae5f097a3)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ac86ebcae5f097a3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ac86ebcae5f097a3)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ac86ebcae5f097a3)]
    fn rust_ac86ebcae5f097a3(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ac86ebcae5f097a3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ac86ebcae5f097a3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_AC86EBCAE5F097A3,
        GROUP_NAME,
        "count_rust_a_f0_9_2_ac86ebcae5f097a3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ac86ebcae5f097a3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ac86ebcae5f097a3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ac86ebcae5f097a3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ac86ebcae5f097a3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ac86ebcae5f097a3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ac86ebcae5f097a3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ac86ebcae5f097a3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ac86ebcae5f097a3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ac86ebcae5f097a3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ac86ebcae5f097a3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ac86ebcae5f097a3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ac86ebcae5f097a3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ac86ebcae5f097a3)]
    fn reference_ac86ebcae5f097a3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ac86ebcae5f097a3"
        );
        std::hint::black_box(result)
    }
    fn setup_native_71c3f0349f81d732(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_71C3F0349F81D732,
        GROUP_NAME,
        "count_pcre_a_f0_9_2_71c3f0349f81d732"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_71c3f0349f81d732)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_71c3f0349f81d732)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_71c3f0349f81d732)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_71c3f0349f81d732)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_71c3f0349f81d732)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_71c3f0349f81d732)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_71c3f0349f81d732)]
    #[bench::zero_run(args = (7usize), setup = setup_native_71c3f0349f81d732)]
    #[bench::space_run(args = (8usize), setup = setup_native_71c3f0349f81d732)]
    #[bench::newline_run(args = (9usize), setup = setup_native_71c3f0349f81d732)]
    #[bench::alternating(args = (10usize), setup = setup_native_71c3f0349f81d732)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_71c3f0349f81d732)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_71c3f0349f81d732)]
    fn native_71c3f0349f81d732(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_71c3f0349f81d732"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_71c3f0349f81d732(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_71C3F0349F81D732,
        GROUP_NAME,
        "count_rust_a_f0_9_2_71c3f0349f81d732"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_71c3f0349f81d732)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_71c3f0349f81d732)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_71c3f0349f81d732)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_71c3f0349f81d732)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_71c3f0349f81d732)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_71c3f0349f81d732)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_71c3f0349f81d732)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_71c3f0349f81d732)]
    #[bench::space_run(args = (8usize), setup = setup_rust_71c3f0349f81d732)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_71c3f0349f81d732)]
    #[bench::alternating(args = (10usize), setup = setup_rust_71c3f0349f81d732)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_71c3f0349f81d732)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_71c3f0349f81d732)]
    fn rust_71c3f0349f81d732(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_71c3f0349f81d732"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_71c3f0349f81d732(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_71C3F0349F81D732,
        GROUP_NAME,
        "count_rust_a_f0_9_2_71c3f0349f81d732"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_71c3f0349f81d732)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_71c3f0349f81d732)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_71c3f0349f81d732)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_71c3f0349f81d732)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_71c3f0349f81d732)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_71c3f0349f81d732)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_71c3f0349f81d732)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_71c3f0349f81d732)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_71c3f0349f81d732)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_71c3f0349f81d732)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_71c3f0349f81d732)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_71c3f0349f81d732)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_71c3f0349f81d732)]
    fn reference_71c3f0349f81d732(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_71c3f0349f81d732"
        );
        std::hint::black_box(result)
    }
    fn setup_native_9492d3f725eac0c2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_9492D3F725EAC0C2,
        GROUP_NAME,
        "count_pcre_a_za_z0_9_9492d3f725eac0c2"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_9492d3f725eac0c2)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_9492d3f725eac0c2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_9492d3f725eac0c2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_9492d3f725eac0c2)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_9492d3f725eac0c2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_9492d3f725eac0c2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_9492d3f725eac0c2)]
    #[bench::zero_run(args = (7usize), setup = setup_native_9492d3f725eac0c2)]
    #[bench::space_run(args = (8usize), setup = setup_native_9492d3f725eac0c2)]
    #[bench::newline_run(args = (9usize), setup = setup_native_9492d3f725eac0c2)]
    #[bench::alternating(args = (10usize), setup = setup_native_9492d3f725eac0c2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_9492d3f725eac0c2)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_9492d3f725eac0c2)]
    fn native_9492d3f725eac0c2(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_9492d3f725eac0c2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9492d3f725eac0c2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9492D3F725EAC0C2,
        GROUP_NAME,
        "count_rust_a_za_z0_9_9492d3f725eac0c2"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9492d3f725eac0c2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9492d3f725eac0c2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9492d3f725eac0c2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9492d3f725eac0c2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9492d3f725eac0c2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9492d3f725eac0c2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9492d3f725eac0c2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9492d3f725eac0c2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9492d3f725eac0c2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9492d3f725eac0c2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9492d3f725eac0c2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9492d3f725eac0c2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9492d3f725eac0c2)]
    fn rust_9492d3f725eac0c2(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9492d3f725eac0c2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9492d3f725eac0c2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9492D3F725EAC0C2,
        GROUP_NAME,
        "count_rust_a_za_z0_9_9492d3f725eac0c2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9492d3f725eac0c2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9492d3f725eac0c2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9492d3f725eac0c2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9492d3f725eac0c2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9492d3f725eac0c2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9492d3f725eac0c2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9492d3f725eac0c2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9492d3f725eac0c2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9492d3f725eac0c2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9492d3f725eac0c2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9492d3f725eac0c2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9492d3f725eac0c2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9492d3f725eac0c2)]
    fn reference_9492d3f725eac0c2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9492d3f725eac0c2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5a0373ab56ab7e29(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5A0373AB56AB7E29,
        GROUP_NAME,
        "count_rust_a_a_f0_9_5a0373ab56ab7e29"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5a0373ab56ab7e29)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5a0373ab56ab7e29)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5a0373ab56ab7e29)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5a0373ab56ab7e29)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5a0373ab56ab7e29)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5a0373ab56ab7e29)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5a0373ab56ab7e29)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5a0373ab56ab7e29)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5a0373ab56ab7e29)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5a0373ab56ab7e29)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5a0373ab56ab7e29)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5a0373ab56ab7e29)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5a0373ab56ab7e29)]
    fn rust_5a0373ab56ab7e29(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5a0373ab56ab7e29"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5a0373ab56ab7e29(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5A0373AB56AB7E29,
        GROUP_NAME,
        "count_rust_a_a_f0_9_5a0373ab56ab7e29"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5a0373ab56ab7e29)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5a0373ab56ab7e29)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5a0373ab56ab7e29)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5a0373ab56ab7e29)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5a0373ab56ab7e29)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5a0373ab56ab7e29)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5a0373ab56ab7e29)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5a0373ab56ab7e29)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5a0373ab56ab7e29)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5a0373ab56ab7e29)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5a0373ab56ab7e29)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5a0373ab56ab7e29)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5a0373ab56ab7e29)]
    fn reference_5a0373ab56ab7e29(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5a0373ab56ab7e29"
        );
        std::hint::black_box(result)
    }
    fn setup_native_8894fe8bea9c8fa8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_8894FE8BEA9C8FA8,
        GROUP_NAME,
        "count_pcre_a_z_2_a_8894fe8bea9c8fa8"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_8894fe8bea9c8fa8)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_8894fe8bea9c8fa8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_8894fe8bea9c8fa8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_8894fe8bea9c8fa8)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_8894fe8bea9c8fa8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_8894fe8bea9c8fa8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_8894fe8bea9c8fa8)]
    #[bench::zero_run(args = (7usize), setup = setup_native_8894fe8bea9c8fa8)]
    #[bench::space_run(args = (8usize), setup = setup_native_8894fe8bea9c8fa8)]
    #[bench::newline_run(args = (9usize), setup = setup_native_8894fe8bea9c8fa8)]
    #[bench::alternating(args = (10usize), setup = setup_native_8894fe8bea9c8fa8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_8894fe8bea9c8fa8)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_8894fe8bea9c8fa8)]
    fn native_8894fe8bea9c8fa8(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_8894fe8bea9c8fa8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8894fe8bea9c8fa8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8894FE8BEA9C8FA8,
        GROUP_NAME,
        "count_rust_a_z_2_a_8894fe8bea9c8fa8"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8894fe8bea9c8fa8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8894fe8bea9c8fa8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8894fe8bea9c8fa8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8894fe8bea9c8fa8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8894fe8bea9c8fa8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8894fe8bea9c8fa8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8894fe8bea9c8fa8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8894fe8bea9c8fa8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8894fe8bea9c8fa8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8894fe8bea9c8fa8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8894fe8bea9c8fa8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8894fe8bea9c8fa8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8894fe8bea9c8fa8)]
    fn rust_8894fe8bea9c8fa8(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8894fe8bea9c8fa8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8894fe8bea9c8fa8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8894FE8BEA9C8FA8,
        GROUP_NAME,
        "count_rust_a_z_2_a_8894fe8bea9c8fa8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8894fe8bea9c8fa8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8894fe8bea9c8fa8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8894fe8bea9c8fa8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8894fe8bea9c8fa8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8894fe8bea9c8fa8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8894fe8bea9c8fa8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8894fe8bea9c8fa8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8894fe8bea9c8fa8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8894fe8bea9c8fa8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8894fe8bea9c8fa8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8894fe8bea9c8fa8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8894fe8bea9c8fa8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8894fe8bea9c8fa8)]
    fn reference_8894fe8bea9c8fa8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8894fe8bea9c8fa8"
        );
        std::hint::black_box(result)
    }
    fn setup_native_02a2d761a05a0d56(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_02A2D761A05A0D56,
        GROUP_NAME,
        "count_pcre_0_9a_fa_f_02a2d761a05a0d56"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_02a2d761a05a0d56)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_02a2d761a05a0d56)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_02a2d761a05a0d56)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_02a2d761a05a0d56)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_02a2d761a05a0d56)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_02a2d761a05a0d56)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_02a2d761a05a0d56)]
    #[bench::zero_run(args = (7usize), setup = setup_native_02a2d761a05a0d56)]
    #[bench::space_run(args = (8usize), setup = setup_native_02a2d761a05a0d56)]
    #[bench::newline_run(args = (9usize), setup = setup_native_02a2d761a05a0d56)]
    #[bench::alternating(args = (10usize), setup = setup_native_02a2d761a05a0d56)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_02a2d761a05a0d56)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_02a2d761a05a0d56)]
    fn native_02a2d761a05a0d56(input: support::Input) -> usize {
        let result = native_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_02a2d761a05a0d56"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_02a2d761a05a0d56(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_02A2D761A05A0D56,
        GROUP_NAME,
        "count_rust_0_9a_fa_f_02a2d761a05a0d56"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_02a2d761a05a0d56)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_02a2d761a05a0d56)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_02a2d761a05a0d56)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_02a2d761a05a0d56)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_02a2d761a05a0d56)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_02a2d761a05a0d56)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_02a2d761a05a0d56)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_02a2d761a05a0d56)]
    #[bench::space_run(args = (8usize), setup = setup_rust_02a2d761a05a0d56)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_02a2d761a05a0d56)]
    #[bench::alternating(args = (10usize), setup = setup_rust_02a2d761a05a0d56)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_02a2d761a05a0d56)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_02a2d761a05a0d56)]
    fn rust_02a2d761a05a0d56(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_02a2d761a05a0d56"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_02a2d761a05a0d56(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_02A2D761A05A0D56,
        GROUP_NAME,
        "count_rust_0_9a_fa_f_02a2d761a05a0d56"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_02a2d761a05a0d56)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_02a2d761a05a0d56)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_02a2d761a05a0d56)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_02a2d761a05a0d56)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_02a2d761a05a0d56)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_02a2d761a05a0d56)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_02a2d761a05a0d56)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_02a2d761a05a0d56)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_02a2d761a05a0d56)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_02a2d761a05a0d56)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_02a2d761a05a0d56)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_02a2d761a05a0d56)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_02a2d761a05a0d56)]
    fn reference_02a2d761a05a0d56(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_02a2d761a05a0d56"
        );
        std::hint::black_box(result)
    }
    fn setup_native_330895691d45db0a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_330895691D45DB0A,
        GROUP_NAME,
        "count_pcre_0_9a_f_8_330895691d45db0a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_330895691d45db0a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_330895691d45db0a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_330895691d45db0a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_330895691d45db0a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_330895691d45db0a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_330895691d45db0a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_330895691d45db0a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_330895691d45db0a)]
    #[bench::space_run(args = (8usize), setup = setup_native_330895691d45db0a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_330895691d45db0a)]
    #[bench::alternating(args = (10usize), setup = setup_native_330895691d45db0a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_330895691d45db0a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_330895691d45db0a)]
    fn native_330895691d45db0a(input: support::Input) -> usize {
        let result = native_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_330895691d45db0a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_330895691d45db0a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_330895691D45DB0A,
        GROUP_NAME,
        "count_rust_0_9a_f_8_330895691d45db0a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_330895691d45db0a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_330895691d45db0a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_330895691d45db0a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_330895691d45db0a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_330895691d45db0a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_330895691d45db0a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_330895691d45db0a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_330895691d45db0a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_330895691d45db0a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_330895691d45db0a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_330895691d45db0a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_330895691d45db0a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_330895691d45db0a)]
    fn rust_330895691d45db0a(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_330895691d45db0a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_330895691d45db0a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_330895691D45DB0A,
        GROUP_NAME,
        "count_rust_0_9a_f_8_330895691d45db0a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_330895691d45db0a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_330895691d45db0a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_330895691d45db0a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_330895691d45db0a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_330895691d45db0a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_330895691d45db0a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_330895691d45db0a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_330895691d45db0a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_330895691d45db0a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_330895691d45db0a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_330895691d45db0a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_330895691d45db0a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_330895691d45db0a)]
    fn reference_330895691d45db0a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_330895691d45db0a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f4a5f8d2bdb10925(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F4A5F8D2BDB10925,
        GROUP_NAME,
        "count_pcre_0_9a_f_8_f4a5f8d2bdb10925"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f4a5f8d2bdb10925)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f4a5f8d2bdb10925)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f4a5f8d2bdb10925)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f4a5f8d2bdb10925)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f4a5f8d2bdb10925)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f4a5f8d2bdb10925)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f4a5f8d2bdb10925)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f4a5f8d2bdb10925)]
    #[bench::space_run(args = (8usize), setup = setup_native_f4a5f8d2bdb10925)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f4a5f8d2bdb10925)]
    #[bench::alternating(args = (10usize), setup = setup_native_f4a5f8d2bdb10925)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f4a5f8d2bdb10925)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f4a5f8d2bdb10925)]
    fn native_f4a5f8d2bdb10925(input: support::Input) -> usize {
        let result = native_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f4a5f8d2bdb10925"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f4a5f8d2bdb10925(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F4A5F8D2BDB10925,
        GROUP_NAME,
        "count_rust_0_9a_f_8_f4a5f8d2bdb10925"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f4a5f8d2bdb10925)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f4a5f8d2bdb10925)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f4a5f8d2bdb10925)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f4a5f8d2bdb10925)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f4a5f8d2bdb10925)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f4a5f8d2bdb10925)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f4a5f8d2bdb10925)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f4a5f8d2bdb10925)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f4a5f8d2bdb10925)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f4a5f8d2bdb10925)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f4a5f8d2bdb10925)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f4a5f8d2bdb10925)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f4a5f8d2bdb10925)]
    fn rust_f4a5f8d2bdb10925(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f4a5f8d2bdb10925"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f4a5f8d2bdb10925(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F4A5F8D2BDB10925,
        GROUP_NAME,
        "count_rust_0_9a_f_8_f4a5f8d2bdb10925"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f4a5f8d2bdb10925)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f4a5f8d2bdb10925)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f4a5f8d2bdb10925)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f4a5f8d2bdb10925)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f4a5f8d2bdb10925)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f4a5f8d2bdb10925)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f4a5f8d2bdb10925)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f4a5f8d2bdb10925)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f4a5f8d2bdb10925)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f4a5f8d2bdb10925)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f4a5f8d2bdb10925)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f4a5f8d2bdb10925)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f4a5f8d2bdb10925)]
    fn reference_f4a5f8d2bdb10925(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f4a5f8d2bdb10925"
        );
        std::hint::black_box(result)
    }
    fn setup_native_53713295f7f7039d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_53713295F7F7039D,
        GROUP_NAME,
        "count_pcre_a_za_z0_9_53713295f7f7039d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_53713295f7f7039d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_53713295f7f7039d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_53713295f7f7039d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_53713295f7f7039d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_53713295f7f7039d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_53713295f7f7039d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_53713295f7f7039d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_53713295f7f7039d)]
    #[bench::space_run(args = (8usize), setup = setup_native_53713295f7f7039d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_53713295f7f7039d)]
    #[bench::alternating(args = (10usize), setup = setup_native_53713295f7f7039d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_53713295f7f7039d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_53713295f7f7039d)]
    fn native_53713295f7f7039d(input: support::Input) -> usize {
        let result = native_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_53713295f7f7039d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_53713295f7f7039d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_53713295F7F7039D,
        GROUP_NAME,
        "count_rust_a_za_z0_9_53713295f7f7039d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_53713295f7f7039d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_53713295f7f7039d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_53713295f7f7039d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_53713295f7f7039d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_53713295f7f7039d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_53713295f7f7039d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_53713295f7f7039d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_53713295f7f7039d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_53713295f7f7039d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_53713295f7f7039d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_53713295f7f7039d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_53713295f7f7039d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_53713295f7f7039d)]
    fn rust_53713295f7f7039d(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_53713295f7f7039d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_53713295f7f7039d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_53713295F7F7039D,
        GROUP_NAME,
        "count_rust_a_za_z0_9_53713295f7f7039d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_53713295f7f7039d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_53713295f7f7039d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_53713295f7f7039d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_53713295f7f7039d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_53713295f7f7039d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_53713295f7f7039d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_53713295f7f7039d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_53713295f7f7039d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_53713295f7f7039d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_53713295f7f7039d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_53713295f7f7039d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_53713295f7f7039d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_53713295f7f7039d)]
    fn reference_53713295f7f7039d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_53713295f7f7039d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_7cbce6aaaa2d4be8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_7CBCE6AAAA2D4BE8,
        GROUP_NAME,
        "count_pcre_a_za_z_2_7cbce6aaaa2d4be8"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_7cbce6aaaa2d4be8)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_7cbce6aaaa2d4be8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_7cbce6aaaa2d4be8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_7cbce6aaaa2d4be8)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_7cbce6aaaa2d4be8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_7cbce6aaaa2d4be8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_7cbce6aaaa2d4be8)]
    #[bench::zero_run(args = (7usize), setup = setup_native_7cbce6aaaa2d4be8)]
    #[bench::space_run(args = (8usize), setup = setup_native_7cbce6aaaa2d4be8)]
    #[bench::newline_run(args = (9usize), setup = setup_native_7cbce6aaaa2d4be8)]
    #[bench::alternating(args = (10usize), setup = setup_native_7cbce6aaaa2d4be8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_7cbce6aaaa2d4be8)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_7cbce6aaaa2d4be8)]
    fn native_7cbce6aaaa2d4be8(input: support::Input) -> usize {
        let result = native_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_7cbce6aaaa2d4be8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7cbce6aaaa2d4be8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7CBCE6AAAA2D4BE8,
        GROUP_NAME,
        "count_rust_a_za_z_2_7cbce6aaaa2d4be8"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7cbce6aaaa2d4be8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7cbce6aaaa2d4be8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7cbce6aaaa2d4be8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7cbce6aaaa2d4be8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7cbce6aaaa2d4be8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7cbce6aaaa2d4be8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7cbce6aaaa2d4be8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7cbce6aaaa2d4be8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7cbce6aaaa2d4be8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7cbce6aaaa2d4be8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7cbce6aaaa2d4be8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7cbce6aaaa2d4be8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7cbce6aaaa2d4be8)]
    fn rust_7cbce6aaaa2d4be8(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7cbce6aaaa2d4be8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7cbce6aaaa2d4be8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7CBCE6AAAA2D4BE8,
        GROUP_NAME,
        "count_rust_a_za_z_2_7cbce6aaaa2d4be8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7cbce6aaaa2d4be8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7cbce6aaaa2d4be8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7cbce6aaaa2d4be8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7cbce6aaaa2d4be8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7cbce6aaaa2d4be8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7cbce6aaaa2d4be8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7cbce6aaaa2d4be8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7cbce6aaaa2d4be8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7cbce6aaaa2d4be8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7cbce6aaaa2d4be8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7cbce6aaaa2d4be8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7cbce6aaaa2d4be8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7cbce6aaaa2d4be8)]
    fn reference_7cbce6aaaa2d4be8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7cbce6aaaa2d4be8"
        );
        std::hint::black_box(result)
    }
    fn setup_native_98ba772884cba0cf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_98BA772884CBA0CF,
        GROUP_NAME,
        "count_pcre_0_9_1_10_98ba772884cba0cf"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_98ba772884cba0cf)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_98ba772884cba0cf)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_98ba772884cba0cf)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_98ba772884cba0cf)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_98ba772884cba0cf)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_98ba772884cba0cf)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_98ba772884cba0cf)]
    #[bench::zero_run(args = (7usize), setup = setup_native_98ba772884cba0cf)]
    #[bench::space_run(args = (8usize), setup = setup_native_98ba772884cba0cf)]
    #[bench::newline_run(args = (9usize), setup = setup_native_98ba772884cba0cf)]
    #[bench::alternating(args = (10usize), setup = setup_native_98ba772884cba0cf)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_98ba772884cba0cf)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_98ba772884cba0cf)]
    fn native_98ba772884cba0cf(input: support::Input) -> usize {
        let result = native_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_98ba772884cba0cf"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_98ba772884cba0cf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_98BA772884CBA0CF,
        GROUP_NAME,
        "count_rust_0_9_1_10_98ba772884cba0cf"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_98ba772884cba0cf)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_98ba772884cba0cf)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_98ba772884cba0cf)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_98ba772884cba0cf)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_98ba772884cba0cf)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_98ba772884cba0cf)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_98ba772884cba0cf)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_98ba772884cba0cf)]
    #[bench::space_run(args = (8usize), setup = setup_rust_98ba772884cba0cf)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_98ba772884cba0cf)]
    #[bench::alternating(args = (10usize), setup = setup_rust_98ba772884cba0cf)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_98ba772884cba0cf)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_98ba772884cba0cf)]
    fn rust_98ba772884cba0cf(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_98ba772884cba0cf"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_98ba772884cba0cf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_98BA772884CBA0CF,
        GROUP_NAME,
        "count_rust_0_9_1_10_98ba772884cba0cf"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_98ba772884cba0cf)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_98ba772884cba0cf)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_98ba772884cba0cf)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_98ba772884cba0cf)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_98ba772884cba0cf)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_98ba772884cba0cf)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_98ba772884cba0cf)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_98ba772884cba0cf)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_98ba772884cba0cf)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_98ba772884cba0cf)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_98ba772884cba0cf)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_98ba772884cba0cf)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_98ba772884cba0cf)]
    fn reference_98ba772884cba0cf(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_98ba772884cba0cf"
        );
        std::hint::black_box(result)
    }
    fn setup_native_347339062a8c6c73(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_347339062A8C6C73,
        GROUP_NAME,
        "count_pcre_a_za_z_2_347339062a8c6c73"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_347339062a8c6c73)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_347339062a8c6c73)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_347339062a8c6c73)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_347339062a8c6c73)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_347339062a8c6c73)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_347339062a8c6c73)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_347339062a8c6c73)]
    #[bench::zero_run(args = (7usize), setup = setup_native_347339062a8c6c73)]
    #[bench::space_run(args = (8usize), setup = setup_native_347339062a8c6c73)]
    #[bench::newline_run(args = (9usize), setup = setup_native_347339062a8c6c73)]
    #[bench::alternating(args = (10usize), setup = setup_native_347339062a8c6c73)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_347339062a8c6c73)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_347339062a8c6c73)]
    fn native_347339062a8c6c73(input: support::Input) -> usize {
        let result = native_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_347339062a8c6c73"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_347339062a8c6c73(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_347339062A8C6C73,
        GROUP_NAME,
        "count_rust_a_za_z_2_347339062a8c6c73"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_347339062a8c6c73)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_347339062a8c6c73)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_347339062a8c6c73)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_347339062a8c6c73)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_347339062a8c6c73)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_347339062a8c6c73)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_347339062a8c6c73)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_347339062a8c6c73)]
    #[bench::space_run(args = (8usize), setup = setup_rust_347339062a8c6c73)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_347339062a8c6c73)]
    #[bench::alternating(args = (10usize), setup = setup_rust_347339062a8c6c73)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_347339062a8c6c73)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_347339062a8c6c73)]
    fn rust_347339062a8c6c73(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_347339062a8c6c73"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_347339062a8c6c73(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_347339062A8C6C73,
        GROUP_NAME,
        "count_rust_a_za_z_2_347339062a8c6c73"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_347339062a8c6c73)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_347339062a8c6c73)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_347339062a8c6c73)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_347339062a8c6c73)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_347339062a8c6c73)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_347339062a8c6c73)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_347339062a8c6c73)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_347339062a8c6c73)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_347339062a8c6c73)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_347339062a8c6c73)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_347339062a8c6c73)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_347339062a8c6c73)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_347339062a8c6c73)]
    fn reference_347339062a8c6c73(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_347339062a8c6c73"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_777be2cb4bd12347(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_777BE2CB4BD12347,
        GROUP_NAME,
        "count_rust_a_za_z0_9_777be2cb4bd12347"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_777be2cb4bd12347)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_777be2cb4bd12347)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_777be2cb4bd12347)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_777be2cb4bd12347)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_777be2cb4bd12347)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_777be2cb4bd12347)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_777be2cb4bd12347)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_777be2cb4bd12347)]
    #[bench::space_run(args = (8usize), setup = setup_rust_777be2cb4bd12347)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_777be2cb4bd12347)]
    #[bench::alternating(args = (10usize), setup = setup_rust_777be2cb4bd12347)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_777be2cb4bd12347)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_777be2cb4bd12347)]
    fn rust_777be2cb4bd12347(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_777be2cb4bd12347"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_777be2cb4bd12347(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_777BE2CB4BD12347,
        GROUP_NAME,
        "count_rust_a_za_z0_9_777be2cb4bd12347"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_777be2cb4bd12347)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_777be2cb4bd12347)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_777be2cb4bd12347)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_777be2cb4bd12347)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_777be2cb4bd12347)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_777be2cb4bd12347)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_777be2cb4bd12347)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_777be2cb4bd12347)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_777be2cb4bd12347)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_777be2cb4bd12347)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_777be2cb4bd12347)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_777be2cb4bd12347)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_777be2cb4bd12347)]
    fn reference_777be2cb4bd12347(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_777be2cb4bd12347"
        );
        std::hint::black_box(result)
    }
    fn setup_native_0fcfc005ca80fef2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_0FCFC005CA80FEF2,
        GROUP_NAME,
        "count_pcre_a_z0_9_a_0fcfc005ca80fef2"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_0fcfc005ca80fef2)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_0fcfc005ca80fef2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_0fcfc005ca80fef2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_0fcfc005ca80fef2)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_0fcfc005ca80fef2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_0fcfc005ca80fef2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_0fcfc005ca80fef2)]
    #[bench::zero_run(args = (7usize), setup = setup_native_0fcfc005ca80fef2)]
    #[bench::space_run(args = (8usize), setup = setup_native_0fcfc005ca80fef2)]
    #[bench::newline_run(args = (9usize), setup = setup_native_0fcfc005ca80fef2)]
    #[bench::alternating(args = (10usize), setup = setup_native_0fcfc005ca80fef2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_0fcfc005ca80fef2)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_0fcfc005ca80fef2)]
    fn native_0fcfc005ca80fef2(input: support::Input) -> usize {
        let result = native_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_0fcfc005ca80fef2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0fcfc005ca80fef2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0FCFC005CA80FEF2,
        GROUP_NAME,
        "count_rust_a_z0_9_a_0fcfc005ca80fef2"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0fcfc005ca80fef2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0fcfc005ca80fef2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0fcfc005ca80fef2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0fcfc005ca80fef2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0fcfc005ca80fef2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0fcfc005ca80fef2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0fcfc005ca80fef2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0fcfc005ca80fef2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0fcfc005ca80fef2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0fcfc005ca80fef2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0fcfc005ca80fef2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0fcfc005ca80fef2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0fcfc005ca80fef2)]
    fn rust_0fcfc005ca80fef2(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0fcfc005ca80fef2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0fcfc005ca80fef2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0FCFC005CA80FEF2,
        GROUP_NAME,
        "count_rust_a_z0_9_a_0fcfc005ca80fef2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0fcfc005ca80fef2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0fcfc005ca80fef2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0fcfc005ca80fef2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0fcfc005ca80fef2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0fcfc005ca80fef2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0fcfc005ca80fef2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0fcfc005ca80fef2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0fcfc005ca80fef2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0fcfc005ca80fef2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0fcfc005ca80fef2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0fcfc005ca80fef2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0fcfc005ca80fef2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0fcfc005ca80fef2)]
    fn reference_0fcfc005ca80fef2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0fcfc005ca80fef2"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a565ea1f2ac5e14f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A565EA1F2AC5E14F,
        GROUP_NAME,
        "count_pcre_v_0_9_0_a565ea1f2ac5e14f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a565ea1f2ac5e14f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a565ea1f2ac5e14f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a565ea1f2ac5e14f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a565ea1f2ac5e14f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a565ea1f2ac5e14f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a565ea1f2ac5e14f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a565ea1f2ac5e14f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a565ea1f2ac5e14f)]
    #[bench::space_run(args = (8usize), setup = setup_native_a565ea1f2ac5e14f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a565ea1f2ac5e14f)]
    #[bench::alternating(args = (10usize), setup = setup_native_a565ea1f2ac5e14f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a565ea1f2ac5e14f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a565ea1f2ac5e14f)]
    fn native_a565ea1f2ac5e14f(input: support::Input) -> usize {
        let result = native_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a565ea1f2ac5e14f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a565ea1f2ac5e14f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A565EA1F2AC5E14F,
        GROUP_NAME,
        "count_rust_v_0_9_0_a565ea1f2ac5e14f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a565ea1f2ac5e14f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a565ea1f2ac5e14f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a565ea1f2ac5e14f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a565ea1f2ac5e14f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a565ea1f2ac5e14f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a565ea1f2ac5e14f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a565ea1f2ac5e14f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a565ea1f2ac5e14f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a565ea1f2ac5e14f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a565ea1f2ac5e14f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a565ea1f2ac5e14f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a565ea1f2ac5e14f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a565ea1f2ac5e14f)]
    fn rust_a565ea1f2ac5e14f(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a565ea1f2ac5e14f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a565ea1f2ac5e14f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A565EA1F2AC5E14F,
        GROUP_NAME,
        "count_rust_v_0_9_0_a565ea1f2ac5e14f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a565ea1f2ac5e14f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a565ea1f2ac5e14f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a565ea1f2ac5e14f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a565ea1f2ac5e14f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a565ea1f2ac5e14f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a565ea1f2ac5e14f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a565ea1f2ac5e14f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a565ea1f2ac5e14f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a565ea1f2ac5e14f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a565ea1f2ac5e14f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a565ea1f2ac5e14f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a565ea1f2ac5e14f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a565ea1f2ac5e14f)]
    fn reference_a565ea1f2ac5e14f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a565ea1f2ac5e14f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_59f79fc274fb36ae(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_59F79FC274FB36AE,
        GROUP_NAME,
        "count_pcre_a_z_a_za_59f79fc274fb36ae"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_59f79fc274fb36ae)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_59f79fc274fb36ae)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_59f79fc274fb36ae)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_59f79fc274fb36ae)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_59f79fc274fb36ae)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_59f79fc274fb36ae)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_59f79fc274fb36ae)]
    #[bench::zero_run(args = (7usize), setup = setup_native_59f79fc274fb36ae)]
    #[bench::space_run(args = (8usize), setup = setup_native_59f79fc274fb36ae)]
    #[bench::newline_run(args = (9usize), setup = setup_native_59f79fc274fb36ae)]
    #[bench::alternating(args = (10usize), setup = setup_native_59f79fc274fb36ae)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_59f79fc274fb36ae)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_59f79fc274fb36ae)]
    fn native_59f79fc274fb36ae(input: support::Input) -> usize {
        let result = native_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_59f79fc274fb36ae"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_59f79fc274fb36ae(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_59F79FC274FB36AE,
        GROUP_NAME,
        "count_rust_a_z_a_za_59f79fc274fb36ae"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_59f79fc274fb36ae)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_59f79fc274fb36ae)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_59f79fc274fb36ae)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_59f79fc274fb36ae)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_59f79fc274fb36ae)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_59f79fc274fb36ae)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_59f79fc274fb36ae)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_59f79fc274fb36ae)]
    #[bench::space_run(args = (8usize), setup = setup_rust_59f79fc274fb36ae)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_59f79fc274fb36ae)]
    #[bench::alternating(args = (10usize), setup = setup_rust_59f79fc274fb36ae)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_59f79fc274fb36ae)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_59f79fc274fb36ae)]
    fn rust_59f79fc274fb36ae(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_59f79fc274fb36ae"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_59f79fc274fb36ae(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_59F79FC274FB36AE,
        GROUP_NAME,
        "count_rust_a_z_a_za_59f79fc274fb36ae"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_59f79fc274fb36ae)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_59f79fc274fb36ae)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_59f79fc274fb36ae)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_59f79fc274fb36ae)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_59f79fc274fb36ae)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_59f79fc274fb36ae)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_59f79fc274fb36ae)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_59f79fc274fb36ae)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_59f79fc274fb36ae)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_59f79fc274fb36ae)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_59f79fc274fb36ae)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_59f79fc274fb36ae)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_59f79fc274fb36ae)]
    fn reference_59f79fc274fb36ae(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_59f79fc274fb36ae"
        );
        std::hint::black_box(result)
    }
    fn setup_native_6be6729902e4d6bb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_6BE6729902E4D6BB,
        GROUP_NAME,
        "count_pcre_a_za_z0_9_6be6729902e4d6bb"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_6be6729902e4d6bb)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_6be6729902e4d6bb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_6be6729902e4d6bb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_6be6729902e4d6bb)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_6be6729902e4d6bb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_6be6729902e4d6bb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_6be6729902e4d6bb)]
    #[bench::zero_run(args = (7usize), setup = setup_native_6be6729902e4d6bb)]
    #[bench::space_run(args = (8usize), setup = setup_native_6be6729902e4d6bb)]
    #[bench::newline_run(args = (9usize), setup = setup_native_6be6729902e4d6bb)]
    #[bench::alternating(args = (10usize), setup = setup_native_6be6729902e4d6bb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_6be6729902e4d6bb)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_6be6729902e4d6bb)]
    fn native_6be6729902e4d6bb(input: support::Input) -> usize {
        let result = native_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_6be6729902e4d6bb"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6be6729902e4d6bb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6BE6729902E4D6BB,
        GROUP_NAME,
        "count_rust_a_za_z0_9_6be6729902e4d6bb"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6be6729902e4d6bb)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6be6729902e4d6bb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6be6729902e4d6bb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6be6729902e4d6bb)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6be6729902e4d6bb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6be6729902e4d6bb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6be6729902e4d6bb)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6be6729902e4d6bb)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6be6729902e4d6bb)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6be6729902e4d6bb)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6be6729902e4d6bb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6be6729902e4d6bb)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6be6729902e4d6bb)]
    fn rust_6be6729902e4d6bb(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6be6729902e4d6bb"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6be6729902e4d6bb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6BE6729902E4D6BB,
        GROUP_NAME,
        "count_rust_a_za_z0_9_6be6729902e4d6bb"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6be6729902e4d6bb)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6be6729902e4d6bb)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6be6729902e4d6bb)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6be6729902e4d6bb)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6be6729902e4d6bb)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6be6729902e4d6bb)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6be6729902e4d6bb)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6be6729902e4d6bb)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6be6729902e4d6bb)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6be6729902e4d6bb)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6be6729902e4d6bb)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6be6729902e4d6bb)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6be6729902e4d6bb)]
    fn reference_6be6729902e4d6bb(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6be6729902e4d6bb"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4b6cd163a5817618(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_4B6CD163A5817618, GROUP_NAME, "count_rust_a_z_4b6cd163a5817618")]
    #[bench::empty(args = (0usize), setup = setup_rust_4b6cd163a5817618)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4b6cd163a5817618)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4b6cd163a5817618)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4b6cd163a5817618)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4b6cd163a5817618)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4b6cd163a5817618)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4b6cd163a5817618)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4b6cd163a5817618)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4b6cd163a5817618)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4b6cd163a5817618)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4b6cd163a5817618)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4b6cd163a5817618)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4b6cd163a5817618)]
    fn rust_4b6cd163a5817618(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4b6cd163a5817618"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4b6cd163a5817618(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4B6CD163A5817618,
        GROUP_NAME,
        "count_rust_a_z_4b6cd163a5817618"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4b6cd163a5817618)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4b6cd163a5817618)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4b6cd163a5817618)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4b6cd163a5817618)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4b6cd163a5817618)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4b6cd163a5817618)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4b6cd163a5817618)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4b6cd163a5817618)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4b6cd163a5817618)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4b6cd163a5817618)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4b6cd163a5817618)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4b6cd163a5817618)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4b6cd163a5817618)]
    fn reference_4b6cd163a5817618(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4b6cd163a5817618"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b651b3436f2e9bf2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B651B3436F2E9BF2,
        GROUP_NAME,
        "count_rust_a_z0_9_b651b3436f2e9bf2"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b651b3436f2e9bf2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b651b3436f2e9bf2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b651b3436f2e9bf2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b651b3436f2e9bf2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b651b3436f2e9bf2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b651b3436f2e9bf2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b651b3436f2e9bf2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b651b3436f2e9bf2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b651b3436f2e9bf2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b651b3436f2e9bf2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b651b3436f2e9bf2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b651b3436f2e9bf2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b651b3436f2e9bf2)]
    fn rust_b651b3436f2e9bf2(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b651b3436f2e9bf2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b651b3436f2e9bf2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B651B3436F2E9BF2,
        GROUP_NAME,
        "count_rust_a_z0_9_b651b3436f2e9bf2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b651b3436f2e9bf2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b651b3436f2e9bf2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b651b3436f2e9bf2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b651b3436f2e9bf2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b651b3436f2e9bf2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b651b3436f2e9bf2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b651b3436f2e9bf2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b651b3436f2e9bf2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b651b3436f2e9bf2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b651b3436f2e9bf2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b651b3436f2e9bf2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b651b3436f2e9bf2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b651b3436f2e9bf2)]
    fn reference_b651b3436f2e9bf2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b651b3436f2e9bf2"
        );
        std::hint::black_box(result)
    }
    fn setup_native_bd788f75ac1d1e00(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_BD788F75AC1D1E00,
        GROUP_NAME,
        "count_pcre_a_z0_9_a_bd788f75ac1d1e00"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_bd788f75ac1d1e00)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_bd788f75ac1d1e00)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_bd788f75ac1d1e00)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_bd788f75ac1d1e00)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_bd788f75ac1d1e00)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_bd788f75ac1d1e00)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_bd788f75ac1d1e00)]
    #[bench::zero_run(args = (7usize), setup = setup_native_bd788f75ac1d1e00)]
    #[bench::space_run(args = (8usize), setup = setup_native_bd788f75ac1d1e00)]
    #[bench::newline_run(args = (9usize), setup = setup_native_bd788f75ac1d1e00)]
    #[bench::alternating(args = (10usize), setup = setup_native_bd788f75ac1d1e00)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_bd788f75ac1d1e00)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_bd788f75ac1d1e00)]
    fn native_bd788f75ac1d1e00(input: support::Input) -> usize {
        let result = native_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_bd788f75ac1d1e00"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_bd788f75ac1d1e00(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_BD788F75AC1D1E00,
        GROUP_NAME,
        "count_rust_a_z0_9_a_bd788f75ac1d1e00"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_bd788f75ac1d1e00)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_bd788f75ac1d1e00)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_bd788f75ac1d1e00)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_bd788f75ac1d1e00)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_bd788f75ac1d1e00)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_bd788f75ac1d1e00)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_bd788f75ac1d1e00)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_bd788f75ac1d1e00)]
    #[bench::space_run(args = (8usize), setup = setup_rust_bd788f75ac1d1e00)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_bd788f75ac1d1e00)]
    #[bench::alternating(args = (10usize), setup = setup_rust_bd788f75ac1d1e00)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_bd788f75ac1d1e00)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_bd788f75ac1d1e00)]
    fn rust_bd788f75ac1d1e00(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_bd788f75ac1d1e00"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_bd788f75ac1d1e00(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BD788F75AC1D1E00,
        GROUP_NAME,
        "count_rust_a_z0_9_a_bd788f75ac1d1e00"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_bd788f75ac1d1e00)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_bd788f75ac1d1e00)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_bd788f75ac1d1e00)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_bd788f75ac1d1e00)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_bd788f75ac1d1e00)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_bd788f75ac1d1e00)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_bd788f75ac1d1e00)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_bd788f75ac1d1e00)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_bd788f75ac1d1e00)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_bd788f75ac1d1e00)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_bd788f75ac1d1e00)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_bd788f75ac1d1e00)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_bd788f75ac1d1e00)]
    fn reference_bd788f75ac1d1e00(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_bd788f75ac1d1e00"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d11403e20d0b993e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D11403E20D0B993E,
        GROUP_NAME,
        "count_pcre_https_www_d11403e20d0b993e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d11403e20d0b993e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d11403e20d0b993e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d11403e20d0b993e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d11403e20d0b993e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d11403e20d0b993e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d11403e20d0b993e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d11403e20d0b993e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d11403e20d0b993e)]
    #[bench::space_run(args = (8usize), setup = setup_native_d11403e20d0b993e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d11403e20d0b993e)]
    #[bench::alternating(args = (10usize), setup = setup_native_d11403e20d0b993e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d11403e20d0b993e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d11403e20d0b993e)]
    fn native_d11403e20d0b993e(input: support::Input) -> usize {
        let result = native_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d11403e20d0b993e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d11403e20d0b993e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D11403E20D0B993E,
        GROUP_NAME,
        "count_rust_https_www_d11403e20d0b993e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d11403e20d0b993e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d11403e20d0b993e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d11403e20d0b993e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d11403e20d0b993e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d11403e20d0b993e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d11403e20d0b993e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d11403e20d0b993e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d11403e20d0b993e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d11403e20d0b993e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d11403e20d0b993e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d11403e20d0b993e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d11403e20d0b993e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d11403e20d0b993e)]
    fn rust_d11403e20d0b993e(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d11403e20d0b993e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d11403e20d0b993e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D11403E20D0B993E,
        GROUP_NAME,
        "count_rust_https_www_d11403e20d0b993e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d11403e20d0b993e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d11403e20d0b993e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d11403e20d0b993e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d11403e20d0b993e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d11403e20d0b993e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d11403e20d0b993e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d11403e20d0b993e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d11403e20d0b993e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d11403e20d0b993e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d11403e20d0b993e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d11403e20d0b993e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d11403e20d0b993e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d11403e20d0b993e)]
    fn reference_d11403e20d0b993e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d11403e20d0b993e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_78cf7cb385898eb7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_78CF7CB385898EB7, GROUP_NAME, "count_rust_https_78cf7cb385898eb7")]
    #[bench::empty(args = (0usize), setup = setup_rust_78cf7cb385898eb7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_78cf7cb385898eb7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_78cf7cb385898eb7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_78cf7cb385898eb7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_78cf7cb385898eb7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_78cf7cb385898eb7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_78cf7cb385898eb7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_78cf7cb385898eb7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_78cf7cb385898eb7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_78cf7cb385898eb7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_78cf7cb385898eb7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_78cf7cb385898eb7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_78cf7cb385898eb7)]
    fn rust_78cf7cb385898eb7(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_78cf7cb385898eb7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_78cf7cb385898eb7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_78CF7CB385898EB7,
        GROUP_NAME,
        "count_rust_https_78cf7cb385898eb7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_78cf7cb385898eb7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_78cf7cb385898eb7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_78cf7cb385898eb7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_78cf7cb385898eb7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_78cf7cb385898eb7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_78cf7cb385898eb7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_78cf7cb385898eb7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_78cf7cb385898eb7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_78cf7cb385898eb7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_78cf7cb385898eb7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_78cf7cb385898eb7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_78cf7cb385898eb7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_78cf7cb385898eb7)]
    fn reference_78cf7cb385898eb7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_78cf7cb385898eb7"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a6306f86d1200574(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A6306F86D1200574,
        GROUP_NAME,
        "count_rust_https_goo_gl_maps_a6306f86d1200574"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a6306f86d1200574)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a6306f86d1200574)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a6306f86d1200574)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a6306f86d1200574)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a6306f86d1200574)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a6306f86d1200574)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a6306f86d1200574)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a6306f86d1200574)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a6306f86d1200574)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a6306f86d1200574)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a6306f86d1200574)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a6306f86d1200574)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a6306f86d1200574)]
    fn rust_a6306f86d1200574(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a6306f86d1200574"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a6306f86d1200574(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A6306F86D1200574,
        GROUP_NAME,
        "count_rust_https_goo_gl_maps_a6306f86d1200574"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a6306f86d1200574)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a6306f86d1200574)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a6306f86d1200574)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a6306f86d1200574)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a6306f86d1200574)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a6306f86d1200574)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a6306f86d1200574)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a6306f86d1200574)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a6306f86d1200574)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a6306f86d1200574)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a6306f86d1200574)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a6306f86d1200574)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a6306f86d1200574)]
    fn reference_a6306f86d1200574(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a6306f86d1200574"
        );
        std::hint::black_box(result)
    }
    fn setup_native_1fac3ee154ae4164(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_1FAC3EE154AE4164,
        GROUP_NAME,
        "count_pcre_https_a_za_z0_1fac3ee154ae4164"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_1fac3ee154ae4164)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_1fac3ee154ae4164)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_1fac3ee154ae4164)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_1fac3ee154ae4164)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_1fac3ee154ae4164)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_1fac3ee154ae4164)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_1fac3ee154ae4164)]
    #[bench::zero_run(args = (7usize), setup = setup_native_1fac3ee154ae4164)]
    #[bench::space_run(args = (8usize), setup = setup_native_1fac3ee154ae4164)]
    #[bench::newline_run(args = (9usize), setup = setup_native_1fac3ee154ae4164)]
    #[bench::alternating(args = (10usize), setup = setup_native_1fac3ee154ae4164)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_1fac3ee154ae4164)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_1fac3ee154ae4164)]
    fn native_1fac3ee154ae4164(input: support::Input) -> usize {
        let result = native_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_1fac3ee154ae4164"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1fac3ee154ae4164(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1FAC3EE154AE4164,
        GROUP_NAME,
        "count_rust_https_a_za_z0_1fac3ee154ae4164"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1fac3ee154ae4164)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1fac3ee154ae4164)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1fac3ee154ae4164)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1fac3ee154ae4164)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1fac3ee154ae4164)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1fac3ee154ae4164)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1fac3ee154ae4164)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1fac3ee154ae4164)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1fac3ee154ae4164)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1fac3ee154ae4164)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1fac3ee154ae4164)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1fac3ee154ae4164)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1fac3ee154ae4164)]
    fn rust_1fac3ee154ae4164(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1fac3ee154ae4164"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1fac3ee154ae4164(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1FAC3EE154AE4164,
        GROUP_NAME,
        "count_rust_https_a_za_z0_1fac3ee154ae4164"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1fac3ee154ae4164)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1fac3ee154ae4164)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1fac3ee154ae4164)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1fac3ee154ae4164)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1fac3ee154ae4164)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1fac3ee154ae4164)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1fac3ee154ae4164)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1fac3ee154ae4164)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1fac3ee154ae4164)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1fac3ee154ae4164)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1fac3ee154ae4164)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1fac3ee154ae4164)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1fac3ee154ae4164)]
    fn reference_1fac3ee154ae4164(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1fac3ee154ae4164"
        );
        std::hint::black_box(result)
    }
    fn setup_native_59d8fb930963f4ee(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_59D8FB930963F4EE,
        GROUP_NAME,
        "count_pcre_0_9_1_3_59d8fb930963f4ee"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_59d8fb930963f4ee)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_59d8fb930963f4ee)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_59d8fb930963f4ee)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_59d8fb930963f4ee)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_59d8fb930963f4ee)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_59d8fb930963f4ee)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_59d8fb930963f4ee)]
    #[bench::zero_run(args = (7usize), setup = setup_native_59d8fb930963f4ee)]
    #[bench::space_run(args = (8usize), setup = setup_native_59d8fb930963f4ee)]
    #[bench::newline_run(args = (9usize), setup = setup_native_59d8fb930963f4ee)]
    #[bench::alternating(args = (10usize), setup = setup_native_59d8fb930963f4ee)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_59d8fb930963f4ee)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_59d8fb930963f4ee)]
    fn native_59d8fb930963f4ee(input: support::Input) -> usize {
        let result = native_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_59d8fb930963f4ee"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_59d8fb930963f4ee(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_59D8FB930963F4EE,
        GROUP_NAME,
        "count_rust_0_9_1_3_59d8fb930963f4ee"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_59d8fb930963f4ee)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_59d8fb930963f4ee)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_59d8fb930963f4ee)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_59d8fb930963f4ee)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_59d8fb930963f4ee)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_59d8fb930963f4ee)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_59d8fb930963f4ee)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_59d8fb930963f4ee)]
    #[bench::space_run(args = (8usize), setup = setup_rust_59d8fb930963f4ee)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_59d8fb930963f4ee)]
    #[bench::alternating(args = (10usize), setup = setup_rust_59d8fb930963f4ee)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_59d8fb930963f4ee)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_59d8fb930963f4ee)]
    fn rust_59d8fb930963f4ee(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_59d8fb930963f4ee"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_59d8fb930963f4ee(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_59D8FB930963F4EE,
        GROUP_NAME,
        "count_rust_0_9_1_3_59d8fb930963f4ee"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_59d8fb930963f4ee)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_59d8fb930963f4ee)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_59d8fb930963f4ee)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_59d8fb930963f4ee)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_59d8fb930963f4ee)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_59d8fb930963f4ee)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_59d8fb930963f4ee)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_59d8fb930963f4ee)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_59d8fb930963f4ee)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_59d8fb930963f4ee)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_59d8fb930963f4ee)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_59d8fb930963f4ee)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_59d8fb930963f4ee)]
    fn reference_59d8fb930963f4ee(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_59d8fb930963f4ee"
        );
        std::hint::black_box(result)
    }
    fn setup_native_3b1dc5c75d513701(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_3B1DC5C75D513701,
        GROUP_NAME,
        "count_pcre_https_feed_3b1dc5c75d513701"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_3b1dc5c75d513701)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_3b1dc5c75d513701)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_3b1dc5c75d513701)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_3b1dc5c75d513701)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_3b1dc5c75d513701)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_3b1dc5c75d513701)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_3b1dc5c75d513701)]
    #[bench::zero_run(args = (7usize), setup = setup_native_3b1dc5c75d513701)]
    #[bench::space_run(args = (8usize), setup = setup_native_3b1dc5c75d513701)]
    #[bench::newline_run(args = (9usize), setup = setup_native_3b1dc5c75d513701)]
    #[bench::alternating(args = (10usize), setup = setup_native_3b1dc5c75d513701)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_3b1dc5c75d513701)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_3b1dc5c75d513701)]
    fn native_3b1dc5c75d513701(input: support::Input) -> usize {
        let result = native_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_3b1dc5c75d513701"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3b1dc5c75d513701(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3B1DC5C75D513701,
        GROUP_NAME,
        "count_rust_https_feed_3b1dc5c75d513701"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3b1dc5c75d513701)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3b1dc5c75d513701)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3b1dc5c75d513701)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3b1dc5c75d513701)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3b1dc5c75d513701)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3b1dc5c75d513701)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3b1dc5c75d513701)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3b1dc5c75d513701)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3b1dc5c75d513701)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3b1dc5c75d513701)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3b1dc5c75d513701)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3b1dc5c75d513701)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3b1dc5c75d513701)]
    fn rust_3b1dc5c75d513701(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3b1dc5c75d513701"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3b1dc5c75d513701(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3B1DC5C75D513701,
        GROUP_NAME,
        "count_rust_https_feed_3b1dc5c75d513701"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3b1dc5c75d513701)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3b1dc5c75d513701)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3b1dc5c75d513701)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3b1dc5c75d513701)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3b1dc5c75d513701)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3b1dc5c75d513701)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3b1dc5c75d513701)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3b1dc5c75d513701)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3b1dc5c75d513701)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3b1dc5c75d513701)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3b1dc5c75d513701)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3b1dc5c75d513701)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3b1dc5c75d513701)]
    fn reference_3b1dc5c75d513701(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3b1dc5c75d513701"
        );
        std::hint::black_box(result)
    }
    fn setup_native_117e7c02eb0b0916(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_117E7C02EB0B0916,
        GROUP_NAME,
        "count_pcre_0_9_0_9_117e7c02eb0b0916"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_117e7c02eb0b0916)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_117e7c02eb0b0916)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_117e7c02eb0b0916)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_117e7c02eb0b0916)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_117e7c02eb0b0916)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_117e7c02eb0b0916)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_117e7c02eb0b0916)]
    #[bench::zero_run(args = (7usize), setup = setup_native_117e7c02eb0b0916)]
    #[bench::space_run(args = (8usize), setup = setup_native_117e7c02eb0b0916)]
    #[bench::newline_run(args = (9usize), setup = setup_native_117e7c02eb0b0916)]
    #[bench::alternating(args = (10usize), setup = setup_native_117e7c02eb0b0916)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_117e7c02eb0b0916)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_117e7c02eb0b0916)]
    fn native_117e7c02eb0b0916(input: support::Input) -> usize {
        let result = native_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_117e7c02eb0b0916"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_117e7c02eb0b0916(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_117E7C02EB0B0916,
        GROUP_NAME,
        "count_rust_0_9_0_9_117e7c02eb0b0916"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_117e7c02eb0b0916)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_117e7c02eb0b0916)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_117e7c02eb0b0916)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_117e7c02eb0b0916)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_117e7c02eb0b0916)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_117e7c02eb0b0916)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_117e7c02eb0b0916)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_117e7c02eb0b0916)]
    #[bench::space_run(args = (8usize), setup = setup_rust_117e7c02eb0b0916)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_117e7c02eb0b0916)]
    #[bench::alternating(args = (10usize), setup = setup_rust_117e7c02eb0b0916)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_117e7c02eb0b0916)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_117e7c02eb0b0916)]
    fn rust_117e7c02eb0b0916(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_117e7c02eb0b0916"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_117e7c02eb0b0916(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_117E7C02EB0B0916,
        GROUP_NAME,
        "count_rust_0_9_0_9_117e7c02eb0b0916"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_117e7c02eb0b0916)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_117e7c02eb0b0916)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_117e7c02eb0b0916)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_117e7c02eb0b0916)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_117e7c02eb0b0916)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_117e7c02eb0b0916)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_117e7c02eb0b0916)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_117e7c02eb0b0916)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_117e7c02eb0b0916)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_117e7c02eb0b0916)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_117e7c02eb0b0916)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_117e7c02eb0b0916)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_117e7c02eb0b0916)]
    fn reference_117e7c02eb0b0916(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_117e7c02eb0b0916"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ce1a6bc919360418(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_CE1A6BC919360418,
        GROUP_NAME,
        "count_pcre_0_1_9_0_ce1a6bc919360418"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ce1a6bc919360418)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ce1a6bc919360418)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ce1a6bc919360418)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ce1a6bc919360418)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ce1a6bc919360418)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ce1a6bc919360418)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ce1a6bc919360418)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ce1a6bc919360418)]
    #[bench::space_run(args = (8usize), setup = setup_native_ce1a6bc919360418)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ce1a6bc919360418)]
    #[bench::alternating(args = (10usize), setup = setup_native_ce1a6bc919360418)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ce1a6bc919360418)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ce1a6bc919360418)]
    fn native_ce1a6bc919360418(input: support::Input) -> usize {
        let result = native_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ce1a6bc919360418"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ce1a6bc919360418(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_CE1A6BC919360418,
        GROUP_NAME,
        "count_rust_0_1_9_0_ce1a6bc919360418"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ce1a6bc919360418)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ce1a6bc919360418)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ce1a6bc919360418)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ce1a6bc919360418)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ce1a6bc919360418)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ce1a6bc919360418)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ce1a6bc919360418)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ce1a6bc919360418)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ce1a6bc919360418)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ce1a6bc919360418)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ce1a6bc919360418)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ce1a6bc919360418)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ce1a6bc919360418)]
    fn rust_ce1a6bc919360418(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ce1a6bc919360418"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ce1a6bc919360418(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CE1A6BC919360418,
        GROUP_NAME,
        "count_rust_0_1_9_0_ce1a6bc919360418"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ce1a6bc919360418)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ce1a6bc919360418)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ce1a6bc919360418)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ce1a6bc919360418)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ce1a6bc919360418)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ce1a6bc919360418)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ce1a6bc919360418)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ce1a6bc919360418)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ce1a6bc919360418)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ce1a6bc919360418)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ce1a6bc919360418)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ce1a6bc919360418)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ce1a6bc919360418)]
    fn reference_ce1a6bc919360418(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ce1a6bc919360418"
        );
        std::hint::black_box(result)
    }
    fn setup_native_5ee76cc1ca0c3f28(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_5EE76CC1CA0C3F28,
        GROUP_NAME,
        "count_pcre_0_9a_fa_f_5ee76cc1ca0c3f28"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_5ee76cc1ca0c3f28)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_5ee76cc1ca0c3f28)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_5ee76cc1ca0c3f28)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_5ee76cc1ca0c3f28)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_5ee76cc1ca0c3f28)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_5ee76cc1ca0c3f28)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_5ee76cc1ca0c3f28)]
    #[bench::zero_run(args = (7usize), setup = setup_native_5ee76cc1ca0c3f28)]
    #[bench::space_run(args = (8usize), setup = setup_native_5ee76cc1ca0c3f28)]
    #[bench::newline_run(args = (9usize), setup = setup_native_5ee76cc1ca0c3f28)]
    #[bench::alternating(args = (10usize), setup = setup_native_5ee76cc1ca0c3f28)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_5ee76cc1ca0c3f28)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_5ee76cc1ca0c3f28)]
    fn native_5ee76cc1ca0c3f28(input: support::Input) -> usize {
        let result = native_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_5ee76cc1ca0c3f28"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5ee76cc1ca0c3f28(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5EE76CC1CA0C3F28,
        GROUP_NAME,
        "count_rust_0_9a_fa_f_5ee76cc1ca0c3f28"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5ee76cc1ca0c3f28)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5ee76cc1ca0c3f28)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5ee76cc1ca0c3f28)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5ee76cc1ca0c3f28)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5ee76cc1ca0c3f28)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5ee76cc1ca0c3f28)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5ee76cc1ca0c3f28)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5ee76cc1ca0c3f28)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5ee76cc1ca0c3f28)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5ee76cc1ca0c3f28)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5ee76cc1ca0c3f28)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5ee76cc1ca0c3f28)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5ee76cc1ca0c3f28)]
    fn rust_5ee76cc1ca0c3f28(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5ee76cc1ca0c3f28"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5ee76cc1ca0c3f28(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5EE76CC1CA0C3F28,
        GROUP_NAME,
        "count_rust_0_9a_fa_f_5ee76cc1ca0c3f28"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5ee76cc1ca0c3f28)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5ee76cc1ca0c3f28)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5ee76cc1ca0c3f28)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5ee76cc1ca0c3f28)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5ee76cc1ca0c3f28)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5ee76cc1ca0c3f28)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5ee76cc1ca0c3f28)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5ee76cc1ca0c3f28)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5ee76cc1ca0c3f28)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5ee76cc1ca0c3f28)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5ee76cc1ca0c3f28)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5ee76cc1ca0c3f28)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5ee76cc1ca0c3f28)]
    fn reference_5ee76cc1ca0c3f28(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5ee76cc1ca0c3f28"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6c29705cace8abe0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6C29705CACE8ABE0,
        GROUP_NAME,
        "count_rust_a_a_f0_9_6c29705cace8abe0"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6c29705cace8abe0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6c29705cace8abe0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6c29705cace8abe0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6c29705cace8abe0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6c29705cace8abe0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6c29705cace8abe0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6c29705cace8abe0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6c29705cace8abe0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6c29705cace8abe0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6c29705cace8abe0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6c29705cace8abe0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6c29705cace8abe0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6c29705cace8abe0)]
    fn rust_6c29705cace8abe0(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6c29705cace8abe0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6c29705cace8abe0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6C29705CACE8ABE0,
        GROUP_NAME,
        "count_rust_a_a_f0_9_6c29705cace8abe0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6c29705cace8abe0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6c29705cace8abe0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6c29705cace8abe0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6c29705cace8abe0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6c29705cace8abe0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6c29705cace8abe0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6c29705cace8abe0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6c29705cace8abe0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6c29705cace8abe0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6c29705cace8abe0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6c29705cace8abe0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6c29705cace8abe0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6c29705cace8abe0)]
    fn reference_6c29705cace8abe0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6c29705cace8abe0"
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
                criterion::BenchmarkId::new(NATIVE_639CDA04841E0AC3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_639cda04841e0ac3(regime);
                    bencher.iter(|| native_639cda04841e0ac3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_639CDA04841E0AC3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_639cda04841e0ac3(regime);
                    bencher.iter(|| rust_639cda04841e0ac3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_639CDA04841E0AC3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_639cda04841e0ac3(regime);
                    bencher.iter(|| reference_639cda04841e0ac3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_863ADD79AD6AC6A3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_863add79ad6ac6a3(regime);
                    bencher.iter(|| rust_863add79ad6ac6a3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_863ADD79AD6AC6A3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_863add79ad6ac6a3(regime);
                    bencher.iter(|| reference_863add79ad6ac6a3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_AC86EBCAE5F097A3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ac86ebcae5f097a3(regime);
                    bencher.iter(|| native_ac86ebcae5f097a3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_AC86EBCAE5F097A3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ac86ebcae5f097a3(regime);
                    bencher.iter(|| rust_ac86ebcae5f097a3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_AC86EBCAE5F097A3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ac86ebcae5f097a3(regime);
                    bencher.iter(|| reference_ac86ebcae5f097a3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_71C3F0349F81D732.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_71c3f0349f81d732(regime);
                    bencher.iter(|| native_71c3f0349f81d732(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_71C3F0349F81D732.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_71c3f0349f81d732(regime);
                    bencher.iter(|| rust_71c3f0349f81d732(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_71C3F0349F81D732.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_71c3f0349f81d732(regime);
                    bencher.iter(|| reference_71c3f0349f81d732(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_9492D3F725EAC0C2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_9492d3f725eac0c2(regime);
                    bencher.iter(|| native_9492d3f725eac0c2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9492D3F725EAC0C2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9492d3f725eac0c2(regime);
                    bencher.iter(|| rust_9492d3f725eac0c2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9492D3F725EAC0C2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9492d3f725eac0c2(regime);
                    bencher.iter(|| reference_9492d3f725eac0c2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5A0373AB56AB7E29.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5a0373ab56ab7e29(regime);
                    bencher.iter(|| rust_5a0373ab56ab7e29(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5A0373AB56AB7E29.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5a0373ab56ab7e29(regime);
                    bencher.iter(|| reference_5a0373ab56ab7e29(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_8894FE8BEA9C8FA8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_8894fe8bea9c8fa8(regime);
                    bencher.iter(|| native_8894fe8bea9c8fa8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8894FE8BEA9C8FA8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8894fe8bea9c8fa8(regime);
                    bencher.iter(|| rust_8894fe8bea9c8fa8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8894FE8BEA9C8FA8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8894fe8bea9c8fa8(regime);
                    bencher.iter(|| reference_8894fe8bea9c8fa8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_02A2D761A05A0D56.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_02a2d761a05a0d56(regime);
                    bencher.iter(|| native_02a2d761a05a0d56(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_02A2D761A05A0D56.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_02a2d761a05a0d56(regime);
                    bencher.iter(|| rust_02a2d761a05a0d56(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_02A2D761A05A0D56.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_02a2d761a05a0d56(regime);
                    bencher.iter(|| reference_02a2d761a05a0d56(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_330895691D45DB0A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_330895691d45db0a(regime);
                    bencher.iter(|| native_330895691d45db0a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_330895691D45DB0A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_330895691d45db0a(regime);
                    bencher.iter(|| rust_330895691d45db0a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_330895691D45DB0A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_330895691d45db0a(regime);
                    bencher.iter(|| reference_330895691d45db0a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F4A5F8D2BDB10925.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f4a5f8d2bdb10925(regime);
                    bencher.iter(|| native_f4a5f8d2bdb10925(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F4A5F8D2BDB10925.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f4a5f8d2bdb10925(regime);
                    bencher.iter(|| rust_f4a5f8d2bdb10925(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F4A5F8D2BDB10925.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f4a5f8d2bdb10925(regime);
                    bencher.iter(|| reference_f4a5f8d2bdb10925(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_53713295F7F7039D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_53713295f7f7039d(regime);
                    bencher.iter(|| native_53713295f7f7039d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_53713295F7F7039D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_53713295f7f7039d(regime);
                    bencher.iter(|| rust_53713295f7f7039d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_53713295F7F7039D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_53713295f7f7039d(regime);
                    bencher.iter(|| reference_53713295f7f7039d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_7CBCE6AAAA2D4BE8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_7cbce6aaaa2d4be8(regime);
                    bencher.iter(|| native_7cbce6aaaa2d4be8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7CBCE6AAAA2D4BE8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7cbce6aaaa2d4be8(regime);
                    bencher.iter(|| rust_7cbce6aaaa2d4be8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7CBCE6AAAA2D4BE8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7cbce6aaaa2d4be8(regime);
                    bencher.iter(|| reference_7cbce6aaaa2d4be8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_98BA772884CBA0CF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_98ba772884cba0cf(regime);
                    bencher.iter(|| native_98ba772884cba0cf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_98BA772884CBA0CF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_98ba772884cba0cf(regime);
                    bencher.iter(|| rust_98ba772884cba0cf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_98BA772884CBA0CF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_98ba772884cba0cf(regime);
                    bencher.iter(|| reference_98ba772884cba0cf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_347339062A8C6C73.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_347339062a8c6c73(regime);
                    bencher.iter(|| native_347339062a8c6c73(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_347339062A8C6C73.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_347339062a8c6c73(regime);
                    bencher.iter(|| rust_347339062a8c6c73(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_347339062A8C6C73.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_347339062a8c6c73(regime);
                    bencher.iter(|| reference_347339062a8c6c73(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_777BE2CB4BD12347.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_777be2cb4bd12347(regime);
                    bencher.iter(|| rust_777be2cb4bd12347(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_777BE2CB4BD12347.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_777be2cb4bd12347(regime);
                    bencher.iter(|| reference_777be2cb4bd12347(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_0FCFC005CA80FEF2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_0fcfc005ca80fef2(regime);
                    bencher.iter(|| native_0fcfc005ca80fef2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0FCFC005CA80FEF2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0fcfc005ca80fef2(regime);
                    bencher.iter(|| rust_0fcfc005ca80fef2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0FCFC005CA80FEF2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0fcfc005ca80fef2(regime);
                    bencher.iter(|| reference_0fcfc005ca80fef2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A565EA1F2AC5E14F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a565ea1f2ac5e14f(regime);
                    bencher.iter(|| native_a565ea1f2ac5e14f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A565EA1F2AC5E14F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a565ea1f2ac5e14f(regime);
                    bencher.iter(|| rust_a565ea1f2ac5e14f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A565EA1F2AC5E14F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a565ea1f2ac5e14f(regime);
                    bencher.iter(|| reference_a565ea1f2ac5e14f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_59F79FC274FB36AE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_59f79fc274fb36ae(regime);
                    bencher.iter(|| native_59f79fc274fb36ae(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_59F79FC274FB36AE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_59f79fc274fb36ae(regime);
                    bencher.iter(|| rust_59f79fc274fb36ae(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_59F79FC274FB36AE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_59f79fc274fb36ae(regime);
                    bencher.iter(|| reference_59f79fc274fb36ae(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_6BE6729902E4D6BB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_6be6729902e4d6bb(regime);
                    bencher.iter(|| native_6be6729902e4d6bb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6BE6729902E4D6BB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6be6729902e4d6bb(regime);
                    bencher.iter(|| rust_6be6729902e4d6bb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6BE6729902E4D6BB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6be6729902e4d6bb(regime);
                    bencher.iter(|| reference_6be6729902e4d6bb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4B6CD163A5817618.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4b6cd163a5817618(regime);
                    bencher.iter(|| rust_4b6cd163a5817618(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4B6CD163A5817618.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4b6cd163a5817618(regime);
                    bencher.iter(|| reference_4b6cd163a5817618(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B651B3436F2E9BF2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b651b3436f2e9bf2(regime);
                    bencher.iter(|| rust_b651b3436f2e9bf2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B651B3436F2E9BF2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b651b3436f2e9bf2(regime);
                    bencher.iter(|| reference_b651b3436f2e9bf2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_BD788F75AC1D1E00.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_bd788f75ac1d1e00(regime);
                    bencher.iter(|| native_bd788f75ac1d1e00(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BD788F75AC1D1E00.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_bd788f75ac1d1e00(regime);
                    bencher.iter(|| rust_bd788f75ac1d1e00(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BD788F75AC1D1E00.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_bd788f75ac1d1e00(regime);
                    bencher.iter(|| reference_bd788f75ac1d1e00(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D11403E20D0B993E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d11403e20d0b993e(regime);
                    bencher.iter(|| native_d11403e20d0b993e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D11403E20D0B993E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d11403e20d0b993e(regime);
                    bencher.iter(|| rust_d11403e20d0b993e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D11403E20D0B993E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d11403e20d0b993e(regime);
                    bencher.iter(|| reference_d11403e20d0b993e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_78CF7CB385898EB7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_78cf7cb385898eb7(regime);
                    bencher.iter(|| rust_78cf7cb385898eb7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_78CF7CB385898EB7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_78cf7cb385898eb7(regime);
                    bencher.iter(|| reference_78cf7cb385898eb7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A6306F86D1200574.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a6306f86d1200574(regime);
                    bencher.iter(|| rust_a6306f86d1200574(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A6306F86D1200574.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a6306f86d1200574(regime);
                    bencher.iter(|| reference_a6306f86d1200574(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_1FAC3EE154AE4164.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_1fac3ee154ae4164(regime);
                    bencher.iter(|| native_1fac3ee154ae4164(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1FAC3EE154AE4164.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1fac3ee154ae4164(regime);
                    bencher.iter(|| rust_1fac3ee154ae4164(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1FAC3EE154AE4164.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1fac3ee154ae4164(regime);
                    bencher.iter(|| reference_1fac3ee154ae4164(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_59D8FB930963F4EE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_59d8fb930963f4ee(regime);
                    bencher.iter(|| native_59d8fb930963f4ee(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_59D8FB930963F4EE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_59d8fb930963f4ee(regime);
                    bencher.iter(|| rust_59d8fb930963f4ee(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_59D8FB930963F4EE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_59d8fb930963f4ee(regime);
                    bencher.iter(|| reference_59d8fb930963f4ee(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_3B1DC5C75D513701.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_3b1dc5c75d513701(regime);
                    bencher.iter(|| native_3b1dc5c75d513701(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3B1DC5C75D513701.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3b1dc5c75d513701(regime);
                    bencher.iter(|| rust_3b1dc5c75d513701(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3B1DC5C75D513701.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3b1dc5c75d513701(regime);
                    bencher.iter(|| reference_3b1dc5c75d513701(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_117E7C02EB0B0916.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_117e7c02eb0b0916(regime);
                    bencher.iter(|| native_117e7c02eb0b0916(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_117E7C02EB0B0916.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_117e7c02eb0b0916(regime);
                    bencher.iter(|| rust_117e7c02eb0b0916(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_117E7C02EB0B0916.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_117e7c02eb0b0916(regime);
                    bencher.iter(|| reference_117e7c02eb0b0916(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_CE1A6BC919360418.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ce1a6bc919360418(regime);
                    bencher.iter(|| native_ce1a6bc919360418(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CE1A6BC919360418.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ce1a6bc919360418(regime);
                    bencher.iter(|| rust_ce1a6bc919360418(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CE1A6BC919360418.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ce1a6bc919360418(regime);
                    bencher.iter(|| reference_ce1a6bc919360418(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_5EE76CC1CA0C3F28.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_5ee76cc1ca0c3f28(regime);
                    bencher.iter(|| native_5ee76cc1ca0c3f28(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5EE76CC1CA0C3F28.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5ee76cc1ca0c3f28(regime);
                    bencher.iter(|| rust_5ee76cc1ca0c3f28(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5EE76CC1CA0C3F28.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5ee76cc1ca0c3f28(regime);
                    bencher.iter(|| reference_5ee76cc1ca0c3f28(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6C29705CACE8ABE0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6c29705cace8abe0(regime);
                    bencher.iter(|| rust_6c29705cace8abe0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6C29705CACE8ABE0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6c29705cace8abe0(regime);
                    bencher.iter(|| reference_6c29705cace8abe0(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_639CDA04841E0AC3 , RUST_639CDA04841E0AC3 , REFERENCE_639CDA04841E0AC3 , RUST_863ADD79AD6AC6A3 , REFERENCE_863ADD79AD6AC6A3 , NATIVE_AC86EBCAE5F097A3 , RUST_AC86EBCAE5F097A3 , REFERENCE_AC86EBCAE5F097A3 , NATIVE_71C3F0349F81D732 , RUST_71C3F0349F81D732 , REFERENCE_71C3F0349F81D732 , NATIVE_9492D3F725EAC0C2 , RUST_9492D3F725EAC0C2 , REFERENCE_9492D3F725EAC0C2 , RUST_5A0373AB56AB7E29 , REFERENCE_5A0373AB56AB7E29 , NATIVE_8894FE8BEA9C8FA8 , RUST_8894FE8BEA9C8FA8 , REFERENCE_8894FE8BEA9C8FA8 , NATIVE_02A2D761A05A0D56 , RUST_02A2D761A05A0D56 , REFERENCE_02A2D761A05A0D56 , NATIVE_330895691D45DB0A , RUST_330895691D45DB0A , REFERENCE_330895691D45DB0A , NATIVE_F4A5F8D2BDB10925 , RUST_F4A5F8D2BDB10925 , REFERENCE_F4A5F8D2BDB10925 , NATIVE_53713295F7F7039D , RUST_53713295F7F7039D , REFERENCE_53713295F7F7039D , NATIVE_7CBCE6AAAA2D4BE8 , RUST_7CBCE6AAAA2D4BE8 , REFERENCE_7CBCE6AAAA2D4BE8 , NATIVE_98BA772884CBA0CF , RUST_98BA772884CBA0CF , REFERENCE_98BA772884CBA0CF , NATIVE_347339062A8C6C73 , RUST_347339062A8C6C73 , REFERENCE_347339062A8C6C73 , RUST_777BE2CB4BD12347 , REFERENCE_777BE2CB4BD12347 , NATIVE_0FCFC005CA80FEF2 , RUST_0FCFC005CA80FEF2 , REFERENCE_0FCFC005CA80FEF2 , NATIVE_A565EA1F2AC5E14F , RUST_A565EA1F2AC5E14F , REFERENCE_A565EA1F2AC5E14F , NATIVE_59F79FC274FB36AE , RUST_59F79FC274FB36AE , REFERENCE_59F79FC274FB36AE , NATIVE_6BE6729902E4D6BB , RUST_6BE6729902E4D6BB , REFERENCE_6BE6729902E4D6BB , RUST_4B6CD163A5817618 , REFERENCE_4B6CD163A5817618 , RUST_B651B3436F2E9BF2 , REFERENCE_B651B3436F2E9BF2 , NATIVE_BD788F75AC1D1E00 , RUST_BD788F75AC1D1E00 , REFERENCE_BD788F75AC1D1E00 , NATIVE_D11403E20D0B993E , RUST_D11403E20D0B993E , REFERENCE_D11403E20D0B993E , RUST_78CF7CB385898EB7 , REFERENCE_78CF7CB385898EB7 , RUST_A6306F86D1200574 , REFERENCE_A6306F86D1200574 , NATIVE_1FAC3EE154AE4164 , RUST_1FAC3EE154AE4164 , REFERENCE_1FAC3EE154AE4164 , NATIVE_59D8FB930963F4EE , RUST_59D8FB930963F4EE , REFERENCE_59D8FB930963F4EE , NATIVE_3B1DC5C75D513701 , RUST_3B1DC5C75D513701 , REFERENCE_3B1DC5C75D513701 , NATIVE_117E7C02EB0B0916 , RUST_117E7C02EB0B0916 , REFERENCE_117E7C02EB0B0916 , NATIVE_CE1A6BC919360418 , RUST_CE1A6BC919360418 , REFERENCE_CE1A6BC919360418 , NATIVE_5EE76CC1CA0C3F28 , RUST_5EE76CC1CA0C3F28 , REFERENCE_5EE76CC1CA0C3F28 , RUST_6C29705CACE8ABE0 , REFERENCE_6C29705CACE8ABE0] , } , } ,);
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
