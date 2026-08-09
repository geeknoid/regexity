//! Count workloads for related pcre expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_pcre_repeat_ascii_anchored_004";
regexity::regex!(
    Native0,
    "^[A-Z0-9.\\-_]+\\.[A-Z0-9\\-]{2,}$",
    dialect = Pcre
);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "^[A-Z0-9.\\-_]+\\.[A-Z0-9\\-]{2,}$", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(
    Native1,
    "^[0-9]+:[0-9a-zA-Z/+]+:[0-9a-zA-Z/+]+$",
    dialect = Pcre
);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(
    Rust1,
    "^[0-9]+:[0-9a-zA-Z/+]+:[0-9a-zA-Z/+]+$",
    dialect = Rust
);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(Native2, "^[A-Z0-9.-]+\\.[A-Z]{2,4}$", dialect = Pcre);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, "^[A-Z0-9.-]+\\.[A-Z]{2,4}$", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(
    Native3,
    "\\A[a-z0-9._+-]+@[a-z0-9.-]{1,253}\\z",
    dialect = Pcre
);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(
    Rust3,
    "\\A[a-z0-9._+-]+@[a-z0-9.-]{1,253}\\z",
    dialect = Rust
);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(Native4, "^[0-9]+e-?[0-9]+$", dialect = Pcre);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Rust4, "^[0-9]+e-?[0-9]+$", dialect = Rust);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(Native5, "^[+]+[1-9][0-9]{9,14}$", dialect = Pcre);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Rust5, "^[+]+[1-9][0-9]{9,14}$", dialect = Rust);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(Native6, "^[A-F-0-9]{32}", dialect = Pcre);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Rust6, "^[A-F-0-9]{32}", dialect = Rust);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(Native7, "^[a-f0-9]{8}$", dialect = Pcre);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Rust7, "^[a-f0-9]{8}$", dialect = Rust);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(Native8, "^[a-z0-9_]{2,8}$", dialect = Pcre);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Rust8, "^[a-z0-9_]{2,8}$", dialect = Rust);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(Native9, "^[a-f0-9A-F]{32}$", dialect = Pcre);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Rust9, "^[a-f0-9A-F]{32}$", dialect = Rust);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(Native10, "^[a-zA-Z0-9]{40}$", dialect = Pcre);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Rust10, "^[a-zA-Z0-9]{40}$", dialect = Rust);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(Native11, "^[A-Za-z0-9,_-]{1,64}$", dialect = Pcre);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Rust11, "^[A-Za-z0-9,_-]{1,64}$", dialect = Rust);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(Native12, "^[0-9A-Fa-f]{4}$", dialect = Pcre);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Rust12, "^[0-9A-Fa-f]{4}$", dialect = Rust);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(Native13, "^[a-zA-Z0-9]{12}$", dialect = Pcre);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(Rust13, "^[a-zA-Z0-9]{12}$", dialect = Rust);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(Native14, "^[-,a-zA-Z0-9]{1,128}$", dialect = Pcre);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(Rust14, "^[-,a-zA-Z0-9]{1,128}$", dialect = Rust);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(Native15, "^[0-9a-fA-F-]{36}$", dialect = Pcre);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Rust15, "^[0-9a-fA-F-]{36}$", dialect = Rust);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(Native16, "\\A[0-9a-f]{64}\\z", dialect = Pcre);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(Rust16, "\\A[0-9a-f]{64}\\z", dialect = Rust);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(Native17, "^[a-zA-Z]{2,3}$", dialect = Pcre);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(Rust17, "^[a-zA-Z]{2,3}$", dialect = Rust);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(Native18, "^[a-zA-Z0-9_./:#-]{2,32}$", dialect = Pcre);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(Rust18, "^[a-zA-Z0-9_./:#-]{2,32}$", dialect = Rust);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(Native19, "^[0-9a-f]{8}$", dialect = Pcre);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(Rust19, "^[0-9a-f]{8}$", dialect = Rust);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(Native20, "^[0-9a-f]{64}$", dialect = Pcre);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(Rust20, "^[0-9a-f]{64}$", dialect = Rust);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(Native21, "^[0-9]{1,4}$", dialect = Pcre);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(Rust21, "^[0-9]{1,4}$", dialect = Rust);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(Native22, "^[a-f0-9]{32}$", dialect = Pcre);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(Rust22, "^[a-f0-9]{32}$", dialect = Rust);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(Native23, "^[0-9A-Za-z-.]{1,16}$", dialect = Pcre);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(Rust23, "^[0-9A-Za-z-.]{1,16}$", dialect = Rust);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(Native24, "^[0-9]{9}[0-9X]$", dialect = Pcre);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(Rust24, "^[0-9]{9}[0-9X]$", dialect = Rust);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(Native25, "^[A-Z]{2}[0-9]{2}[A-Z0-9]{1,30}$", dialect = Pcre);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(Rust25, "^[A-Z]{2}[0-9]{2}[A-Z0-9]{1,30}$", dialect = Rust);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(Native26, "^[0-9A-F]{16,32}\\x00", dialect = Pcre);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(Rust26, "^[0-9A-F]{16,32}\\x00", dialect = Rust);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(Native27, "^[0-9a-f]{12}\\r\\n", dialect = Pcre);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(Rust27, "^[0-9a-f]{12}\\r\\n", dialect = Rust);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(
    Native28,
    "^[a-z]{8,14}\\x22\\r\\nContent-Type: application",
    dialect = Pcre
);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(
    Rust28,
    "^[a-z]{8,14}\\x22\\r\\nContent-Type: application",
    dialect = Rust
);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(Native29, "^[0-9]{3},[0-9]{3}$", dialect = Pcre);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(Rust29, "^[0-9]{3},[0-9]{3}$", dialect = Rust);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(Native30, "^[0-9]{4}_[0-9]{2}$", dialect = Pcre);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(Rust30, "^[0-9]{4}_[0-9]{2}$", dialect = Rust);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(Native31, "^[0-9]{4}-[0-9]{2}-[0-9]{2}$", dialect = Pcre);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(Rust31, "^[0-9]{4}-[0-9]{2}-[0-9]{2}$", dialect = Rust);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 11146usize,
        id: "ae4e97aca1d5519f",
        pattern: "^[A-Z0-9.\\-_]+\\.[A-Z0-9\\-]{2,}$",
        engine: "PHP PCRE2",
        url: "https://github.com/MISP/MISP/blob/843b67445060e4da71ebf75cc4a9646c301f749d/app/Lib/Tools/AttributeValidationTool.php",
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
        index: 11049usize,
        id: "cb2e3dc4fbafcdb2",
        pattern: "^[0-9]+:[0-9a-zA-Z/+]+:[0-9a-zA-Z/+]+$",
        engine: "PHP PCRE2",
        url: "https://github.com/MISP/MISP/blob/843b67445060e4da71ebf75cc4a9646c301f749d/app/Lib/Tools/ComplexTypeTool.php",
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
        index: 11145usize,
        id: "3651eb7241da1c6f",
        pattern: "^[A-Z0-9.-]+\\.[A-Z]{2,4}$",
        engine: "PHP PCRE2",
        url: "https://github.com/MISP/MISP/blob/843b67445060e4da71ebf75cc4a9646c301f749d/app/Lib/Tools/ComplexTypeTool.php",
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
        index: 7138usize,
        id: "64dc6aedad2a34f6",
        pattern: "\\A[a-z0-9._+-]+@[a-z0-9.-]{1,253}\\z",
        engine: "PHP PCRE2",
        url: "https://github.com/bcit-ci/CodeIgniter/blob/3658d731eaabe6117298a105ffb5b9dd59e190ce/system/libraries/Email.php",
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
        index: 11058usize,
        id: "ecbf7770235aa36a",
        pattern: "^[0-9]+e-?[0-9]+$",
        engine: "PHP PCRE2",
        url: "https://github.com/vimeo/psalm/blob/7385c402699026d000ccce5f96415257c0ccc0d0/src/Psalm/Type/Atomic/TKeyedArray.php",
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
        index: 10981usize,
        id: "cc87dbb6817393dc",
        pattern: "^[+]+[1-9][0-9]{9,14}$",
        engine: "PHP PCRE2",
        url: "https://github.com/symfony/symfony/blob/93fcc92c8bf9b9e444da19e2e24d801d39634bde/src/Symfony/Component/Notifier/Bridge/Telnyx/TelnyxTransport.php",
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
        index: 11141usize,
        id: "f571fc2b2612b11b",
        pattern: "^[A-F-0-9]{32}",
        engine: "Suricata PCRE",
        url: "https://github.com/ptresearch/AttackDetection/blob/c97fab325bba4baaf7a80d1c2e398ffe7161a163/APT31/apt31.rules",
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
        index: 11427usize,
        id: "0dbeae2101119d25",
        pattern: "^[a-f0-9]{8}$",
        engine: "PHP PCRE2",
        url: "https://github.com/getgrav/grav/blob/893845561609a74f92cc08a2dd6ed458bcf3734c/system/src/Grav/Console/Cli/CacheCleanupCommand.php",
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
        index: 11478usize,
        id: "17dc1747aa294000",
        pattern: "^[a-z0-9_]{2,8}$",
        engine: "PHP PCRE2",
        url: "https://github.com/roundcube/roundcubemail/blob/3283b0e9e86f38e73d8f3736857d48ab9c175867/program/include/rcmail_oauth.php",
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
        index: 11421usize,
        id: "19249b4377224df8",
        pattern: "^[a-f0-9A-F]{32}$",
        engine: "PHP PCRE2",
        url: "https://github.com/PrestaShop/PrestaShop/blob/240824bcc7d68af4651202816394296651ab013d/classes/Validate.php",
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
        index: 11525usize,
        id: "1d1fde169635a36d",
        pattern: "^[a-zA-Z0-9]{40}$",
        engine: "PHP PCRE2",
        url: "https://github.com/MISP/MISP/blob/843b67445060e4da71ebf75cc4a9646c301f749d/app/Controller/AppController.php",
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
        index: 11171usize,
        id: "2dfaacb521391b7a",
        pattern: "^[A-Za-z0-9,_-]{1,64}$",
        engine: "PHP PCRE2",
        url: "https://github.com/getgrav/grav/blob/893845561609a74f92cc08a2dd6ed458bcf3734c/system/src/Grav/Framework/Form/FormFlash.php",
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
        index: 11030usize,
        id: "343066c901386275",
        pattern: "^[0-9A-Fa-f]{4}$",
        engine: "PHP PCRE2",
        url: "https://github.com/symfony/symfony/blob/93fcc92c8bf9b9e444da19e2e24d801d39634bde/src/Symfony/Component/JsonPath/Tokenizer/JsonPathTokenizer.php",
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
        index: 11524usize,
        id: "4120a7fe26d598ba",
        pattern: "^[a-zA-Z0-9]{12}$",
        engine: "PHP PCRE2",
        url: "https://github.com/MISP/MISP/blob/843b67445060e4da71ebf75cc4a9646c301f749d/app/Model/AdminSetting.php",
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
        index: 10995usize,
        id: "51d85f864263feca",
        pattern: "^[-,a-zA-Z0-9]{1,128}$",
        engine: "PHP PCRE2",
        url: "https://github.com/getgrav/grav/blob/893845561609a74f92cc08a2dd6ed458bcf3734c/system/src/Grav/Framework/Session/Session.php",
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
        index: 11079usize,
        id: "54c76e73b85087a3",
        pattern: "^[0-9a-fA-F-]{36}$",
        engine: "PHP PCRE2",
        url: "https://github.com/MISP/MISP/blob/843b67445060e4da71ebf75cc4a9646c301f749d/app/Lib/Tools/EventTemplateImporter.php",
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
        index: 7106usize,
        id: "711e368a81531f78",
        pattern: "\\A[0-9a-f]{64}\\z",
        engine: "Ruby Onigmo",
        url: "https://github.com/Homebrew/brew/blob/129222b69eba9db6099742c4d1fd3ff49866b452/Library/Homebrew/cask/audit.rb",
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
        index: 11583usize,
        id: "a558d22857a51ae8",
        pattern: "^[a-zA-Z]{2,3}$",
        engine: "PHP PCRE2",
        url: "https://github.com/PrestaShop/PrestaShop/blob/240824bcc7d68af4651202816394296651ab013d/classes/Validate.php",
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
        index: 11534usize,
        id: "bdc94de6424da49a",
        pattern: "^[a-zA-Z0-9_./:#-]{2,32}$",
        engine: "PHP PCRE2",
        url: "https://github.com/roundcube/roundcubemail/blob/3283b0e9e86f38e73d8f3736857d48ab9c175867/program/lib/Roundcube/rcube_charset.php",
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
        index: 11105usize,
        id: "c725149ce1ea3bfd",
        pattern: "^[0-9a-f]{8}$",
        engine: "PHP PCRE2",
        url: "https://github.com/guzzle/guzzle/blob/7b7b04a0f5a548bfe9ced4b56f5661deee229ac3/src/Auth/DigestAuth.php",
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
        index: 11102usize,
        id: "ecc9a24192652f5f",
        pattern: "^[0-9a-f]{64}$",
        engine: "PHP PCRE2",
        url: "https://github.com/MISP/MISP/blob/843b67445060e4da71ebf75cc4a9646c301f749d/app/Controller/AttributesController.php",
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
        index: 11066usize,
        id: "f42b0fa592634bb2",
        pattern: "^[0-9]{1,4}$",
        engine: "PHP PCRE2",
        url: "https://github.com/PrestaShop/PrestaShop/blob/240824bcc7d68af4651202816394296651ab013d/classes/Validate.php",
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
        index: 11424usize,
        id: "fc1d88729ba5170c",
        pattern: "^[a-f0-9]{32}$",
        engine: "PHP PCRE2",
        url: "https://github.com/matomo-org/matomo/blob/0dc026007b69a7da2294e3f8ae51270937ec9206/plugins/JsTrackerInstallCheck/API.php",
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
        index: 11034usize,
        id: "fe9a0953b219b374",
        pattern: "^[0-9A-Za-z-.]{1,16}$",
        engine: "PHP PCRE2",
        url: "https://github.com/PrestaShop/PrestaShop/blob/240824bcc7d68af4651202816394296651ab013d/classes/Validate.php",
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
        index: 11075usize,
        id: "fafc3634d43533fc",
        pattern: "^[0-9]{9}[0-9X]$",
        engine: "PHP PCRE2",
        url: "https://github.com/laminas/laminas-validator/blob/2642e9c0d4d6bee64e87370992ddabe89ea131d7/src/Isbn.php",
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
        index: 11165usize,
        id: "ba5d3df9c562d6d1",
        pattern: "^[A-Z]{2}[0-9]{2}[A-Z0-9]{1,30}$",
        engine: "PHP PCRE2",
        url: "https://github.com/cakephp/cakephp/blob/df4da586b88909ae6929a3eba69d7aba5b6e21dc/src/Validation/Validation.php",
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
        index: 11027usize,
        id: "14e3aadb0541de33",
        pattern: "^[0-9A-F]{16,32}\\x00",
        engine: "Suricata PCRE",
        url: "https://github.com/ptresearch/AttackDetection/blob/c97fab325bba4baaf7a80d1c2e398ffe7161a163/carbanak_pegasus/carbanak_pegasus.rules",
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
        index: 11095usize,
        id: "866c2f4babb3ae9a",
        pattern: "^[0-9a-f]{12}\\r\\n",
        engine: "Suricata PCRE",
        url: "https://github.com/ptresearch/AttackDetection/blob/c97fab325bba4baaf7a80d1c2e398ffe7161a163/carbanak_pegasus/carbanak_pegasus.rules",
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
        index: 11659usize,
        id: "b3c1d0766f2e10ee",
        pattern: "^[a-z]{8,14}\\x22\\r\\nContent-Type: application",
        engine: "Suricata PCRE",
        url: "https://github.com/ptresearch/AttackDetection/blob/c97fab325bba4baaf7a80d1c2e398ffe7161a163/carbanak_pegasus/carbanak_pegasus.rules",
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
        index: 11071usize,
        id: "55c4a6b4b93a5a1b",
        pattern: "^[0-9]{3},[0-9]{3}$",
        engine: "PHP PCRE2",
        url: "https://github.com/WordPress/wordpress-develop/blob/3f5fdc537810c3b11f8084f3d35398edad5f8f35/src/wp-includes/ID3/module.tag.apetag.php",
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
        index: 11073usize,
        id: "5bbaf6b053b99970",
        pattern: "^[0-9]{4}_[0-9]{2}$",
        engine: "PHP PCRE2",
        url: "https://github.com/matomo-org/matomo/blob/0dc026007b69a7da2294e3f8ae51270937ec9206/plugins/CoreAdminHome/Tasks/ArchivesToPurgeDistributedList.php",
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
        index: 11072usize,
        id: "08c64b7308893f8f",
        pattern: "^[0-9]{4}-[0-9]{2}-[0-9]{2}$",
        engine: "PHP PCRE2",
        url: "https://github.com/MISP/MISP/blob/843b67445060e4da71ebf75cc4a9646c301f749d/app/Lib/Tools/ComplexTypeTool.php",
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
    fn setup_native_ae4e97aca1d5519f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_AE4E97ACA1D5519F,
        GROUP_NAME,
        "count_pcre_a_z0_9_a_ae4e97aca1d5519f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ae4e97aca1d5519f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ae4e97aca1d5519f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ae4e97aca1d5519f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ae4e97aca1d5519f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ae4e97aca1d5519f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ae4e97aca1d5519f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ae4e97aca1d5519f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ae4e97aca1d5519f)]
    #[bench::space_run(args = (8usize), setup = setup_native_ae4e97aca1d5519f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ae4e97aca1d5519f)]
    #[bench::alternating(args = (10usize), setup = setup_native_ae4e97aca1d5519f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ae4e97aca1d5519f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ae4e97aca1d5519f)]
    fn native_ae4e97aca1d5519f(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ae4e97aca1d5519f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ae4e97aca1d5519f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_AE4E97ACA1D5519F,
        GROUP_NAME,
        "count_rust_a_z0_9_a_ae4e97aca1d5519f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ae4e97aca1d5519f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ae4e97aca1d5519f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ae4e97aca1d5519f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ae4e97aca1d5519f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ae4e97aca1d5519f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ae4e97aca1d5519f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ae4e97aca1d5519f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ae4e97aca1d5519f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ae4e97aca1d5519f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ae4e97aca1d5519f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ae4e97aca1d5519f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ae4e97aca1d5519f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ae4e97aca1d5519f)]
    fn rust_ae4e97aca1d5519f(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ae4e97aca1d5519f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ae4e97aca1d5519f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_AE4E97ACA1D5519F,
        GROUP_NAME,
        "count_rust_a_z0_9_a_ae4e97aca1d5519f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ae4e97aca1d5519f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ae4e97aca1d5519f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ae4e97aca1d5519f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ae4e97aca1d5519f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ae4e97aca1d5519f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ae4e97aca1d5519f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ae4e97aca1d5519f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ae4e97aca1d5519f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ae4e97aca1d5519f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ae4e97aca1d5519f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ae4e97aca1d5519f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ae4e97aca1d5519f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ae4e97aca1d5519f)]
    fn reference_ae4e97aca1d5519f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ae4e97aca1d5519f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_cb2e3dc4fbafcdb2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_CB2E3DC4FBAFCDB2,
        GROUP_NAME,
        "count_pcre_0_9_0_9a_cb2e3dc4fbafcdb2"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_cb2e3dc4fbafcdb2)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_cb2e3dc4fbafcdb2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_cb2e3dc4fbafcdb2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_cb2e3dc4fbafcdb2)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_cb2e3dc4fbafcdb2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_cb2e3dc4fbafcdb2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_cb2e3dc4fbafcdb2)]
    #[bench::zero_run(args = (7usize), setup = setup_native_cb2e3dc4fbafcdb2)]
    #[bench::space_run(args = (8usize), setup = setup_native_cb2e3dc4fbafcdb2)]
    #[bench::newline_run(args = (9usize), setup = setup_native_cb2e3dc4fbafcdb2)]
    #[bench::alternating(args = (10usize), setup = setup_native_cb2e3dc4fbafcdb2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_cb2e3dc4fbafcdb2)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_cb2e3dc4fbafcdb2)]
    fn native_cb2e3dc4fbafcdb2(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_cb2e3dc4fbafcdb2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_cb2e3dc4fbafcdb2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_CB2E3DC4FBAFCDB2,
        GROUP_NAME,
        "count_rust_0_9_0_9a_cb2e3dc4fbafcdb2"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_cb2e3dc4fbafcdb2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_cb2e3dc4fbafcdb2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_cb2e3dc4fbafcdb2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_cb2e3dc4fbafcdb2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_cb2e3dc4fbafcdb2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_cb2e3dc4fbafcdb2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_cb2e3dc4fbafcdb2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_cb2e3dc4fbafcdb2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_cb2e3dc4fbafcdb2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_cb2e3dc4fbafcdb2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_cb2e3dc4fbafcdb2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_cb2e3dc4fbafcdb2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_cb2e3dc4fbafcdb2)]
    fn rust_cb2e3dc4fbafcdb2(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_cb2e3dc4fbafcdb2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_cb2e3dc4fbafcdb2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CB2E3DC4FBAFCDB2,
        GROUP_NAME,
        "count_rust_0_9_0_9a_cb2e3dc4fbafcdb2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_cb2e3dc4fbafcdb2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_cb2e3dc4fbafcdb2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_cb2e3dc4fbafcdb2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_cb2e3dc4fbafcdb2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_cb2e3dc4fbafcdb2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_cb2e3dc4fbafcdb2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_cb2e3dc4fbafcdb2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_cb2e3dc4fbafcdb2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_cb2e3dc4fbafcdb2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_cb2e3dc4fbafcdb2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_cb2e3dc4fbafcdb2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_cb2e3dc4fbafcdb2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_cb2e3dc4fbafcdb2)]
    fn reference_cb2e3dc4fbafcdb2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_cb2e3dc4fbafcdb2"
        );
        std::hint::black_box(result)
    }
    fn setup_native_3651eb7241da1c6f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_3651EB7241DA1C6F,
        GROUP_NAME,
        "count_pcre_a_z0_9_a_3651eb7241da1c6f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_3651eb7241da1c6f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_3651eb7241da1c6f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_3651eb7241da1c6f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_3651eb7241da1c6f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_3651eb7241da1c6f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_3651eb7241da1c6f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_3651eb7241da1c6f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_3651eb7241da1c6f)]
    #[bench::space_run(args = (8usize), setup = setup_native_3651eb7241da1c6f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_3651eb7241da1c6f)]
    #[bench::alternating(args = (10usize), setup = setup_native_3651eb7241da1c6f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_3651eb7241da1c6f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_3651eb7241da1c6f)]
    fn native_3651eb7241da1c6f(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_3651eb7241da1c6f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3651eb7241da1c6f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3651EB7241DA1C6F,
        GROUP_NAME,
        "count_rust_a_z0_9_a_3651eb7241da1c6f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3651eb7241da1c6f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3651eb7241da1c6f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3651eb7241da1c6f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3651eb7241da1c6f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3651eb7241da1c6f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3651eb7241da1c6f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3651eb7241da1c6f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3651eb7241da1c6f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3651eb7241da1c6f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3651eb7241da1c6f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3651eb7241da1c6f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3651eb7241da1c6f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3651eb7241da1c6f)]
    fn rust_3651eb7241da1c6f(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3651eb7241da1c6f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3651eb7241da1c6f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3651EB7241DA1C6F,
        GROUP_NAME,
        "count_rust_a_z0_9_a_3651eb7241da1c6f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3651eb7241da1c6f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3651eb7241da1c6f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3651eb7241da1c6f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3651eb7241da1c6f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3651eb7241da1c6f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3651eb7241da1c6f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3651eb7241da1c6f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3651eb7241da1c6f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3651eb7241da1c6f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3651eb7241da1c6f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3651eb7241da1c6f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3651eb7241da1c6f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3651eb7241da1c6f)]
    fn reference_3651eb7241da1c6f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3651eb7241da1c6f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_64dc6aedad2a34f6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_64DC6AEDAD2A34F6,
        GROUP_NAME,
        "count_rust_a_a_z0_9_64dc6aedad2a34f6"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_64dc6aedad2a34f6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_64dc6aedad2a34f6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_64dc6aedad2a34f6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_64dc6aedad2a34f6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_64dc6aedad2a34f6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_64dc6aedad2a34f6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_64dc6aedad2a34f6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_64dc6aedad2a34f6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_64dc6aedad2a34f6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_64dc6aedad2a34f6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_64dc6aedad2a34f6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_64dc6aedad2a34f6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_64dc6aedad2a34f6)]
    fn rust_64dc6aedad2a34f6(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_64dc6aedad2a34f6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_64dc6aedad2a34f6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_64DC6AEDAD2A34F6,
        GROUP_NAME,
        "count_rust_a_a_z0_9_64dc6aedad2a34f6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_64dc6aedad2a34f6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_64dc6aedad2a34f6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_64dc6aedad2a34f6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_64dc6aedad2a34f6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_64dc6aedad2a34f6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_64dc6aedad2a34f6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_64dc6aedad2a34f6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_64dc6aedad2a34f6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_64dc6aedad2a34f6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_64dc6aedad2a34f6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_64dc6aedad2a34f6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_64dc6aedad2a34f6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_64dc6aedad2a34f6)]
    fn reference_64dc6aedad2a34f6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_64dc6aedad2a34f6"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ecbf7770235aa36a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_ECBF7770235AA36A,
        GROUP_NAME,
        "count_pcre_0_9_e_0_ecbf7770235aa36a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ecbf7770235aa36a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ecbf7770235aa36a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ecbf7770235aa36a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ecbf7770235aa36a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ecbf7770235aa36a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ecbf7770235aa36a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ecbf7770235aa36a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ecbf7770235aa36a)]
    #[bench::space_run(args = (8usize), setup = setup_native_ecbf7770235aa36a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ecbf7770235aa36a)]
    #[bench::alternating(args = (10usize), setup = setup_native_ecbf7770235aa36a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ecbf7770235aa36a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ecbf7770235aa36a)]
    fn native_ecbf7770235aa36a(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ecbf7770235aa36a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ecbf7770235aa36a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_ECBF7770235AA36A,
        GROUP_NAME,
        "count_rust_0_9_e_0_ecbf7770235aa36a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ecbf7770235aa36a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ecbf7770235aa36a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ecbf7770235aa36a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ecbf7770235aa36a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ecbf7770235aa36a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ecbf7770235aa36a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ecbf7770235aa36a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ecbf7770235aa36a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ecbf7770235aa36a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ecbf7770235aa36a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ecbf7770235aa36a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ecbf7770235aa36a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ecbf7770235aa36a)]
    fn rust_ecbf7770235aa36a(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ecbf7770235aa36a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ecbf7770235aa36a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_ECBF7770235AA36A,
        GROUP_NAME,
        "count_rust_0_9_e_0_ecbf7770235aa36a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ecbf7770235aa36a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ecbf7770235aa36a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ecbf7770235aa36a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ecbf7770235aa36a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ecbf7770235aa36a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ecbf7770235aa36a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ecbf7770235aa36a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ecbf7770235aa36a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ecbf7770235aa36a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ecbf7770235aa36a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ecbf7770235aa36a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ecbf7770235aa36a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ecbf7770235aa36a)]
    fn reference_ecbf7770235aa36a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ecbf7770235aa36a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_cc87dbb6817393dc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_CC87DBB6817393DC,
        GROUP_NAME,
        "count_pcre_1_9_0_9_cc87dbb6817393dc"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_cc87dbb6817393dc)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_cc87dbb6817393dc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_cc87dbb6817393dc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_cc87dbb6817393dc)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_cc87dbb6817393dc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_cc87dbb6817393dc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_cc87dbb6817393dc)]
    #[bench::zero_run(args = (7usize), setup = setup_native_cc87dbb6817393dc)]
    #[bench::space_run(args = (8usize), setup = setup_native_cc87dbb6817393dc)]
    #[bench::newline_run(args = (9usize), setup = setup_native_cc87dbb6817393dc)]
    #[bench::alternating(args = (10usize), setup = setup_native_cc87dbb6817393dc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_cc87dbb6817393dc)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_cc87dbb6817393dc)]
    fn native_cc87dbb6817393dc(input: support::Input) -> usize {
        let result = native_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_cc87dbb6817393dc"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_cc87dbb6817393dc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_CC87DBB6817393DC,
        GROUP_NAME,
        "count_rust_1_9_0_9_cc87dbb6817393dc"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_cc87dbb6817393dc)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_cc87dbb6817393dc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_cc87dbb6817393dc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_cc87dbb6817393dc)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_cc87dbb6817393dc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_cc87dbb6817393dc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_cc87dbb6817393dc)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_cc87dbb6817393dc)]
    #[bench::space_run(args = (8usize), setup = setup_rust_cc87dbb6817393dc)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_cc87dbb6817393dc)]
    #[bench::alternating(args = (10usize), setup = setup_rust_cc87dbb6817393dc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_cc87dbb6817393dc)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_cc87dbb6817393dc)]
    fn rust_cc87dbb6817393dc(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_cc87dbb6817393dc"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_cc87dbb6817393dc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CC87DBB6817393DC,
        GROUP_NAME,
        "count_rust_1_9_0_9_cc87dbb6817393dc"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_cc87dbb6817393dc)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_cc87dbb6817393dc)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_cc87dbb6817393dc)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_cc87dbb6817393dc)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_cc87dbb6817393dc)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_cc87dbb6817393dc)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_cc87dbb6817393dc)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_cc87dbb6817393dc)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_cc87dbb6817393dc)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_cc87dbb6817393dc)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_cc87dbb6817393dc)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_cc87dbb6817393dc)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_cc87dbb6817393dc)]
    fn reference_cc87dbb6817393dc(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_cc87dbb6817393dc"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f571fc2b2612b11b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F571FC2B2612B11B,
        GROUP_NAME,
        "count_rust_a_f_0_9_f571fc2b2612b11b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f571fc2b2612b11b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f571fc2b2612b11b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f571fc2b2612b11b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f571fc2b2612b11b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f571fc2b2612b11b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f571fc2b2612b11b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f571fc2b2612b11b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f571fc2b2612b11b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f571fc2b2612b11b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f571fc2b2612b11b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f571fc2b2612b11b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f571fc2b2612b11b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f571fc2b2612b11b)]
    fn rust_f571fc2b2612b11b(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f571fc2b2612b11b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f571fc2b2612b11b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F571FC2B2612B11B,
        GROUP_NAME,
        "count_rust_a_f_0_9_f571fc2b2612b11b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f571fc2b2612b11b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f571fc2b2612b11b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f571fc2b2612b11b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f571fc2b2612b11b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f571fc2b2612b11b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f571fc2b2612b11b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f571fc2b2612b11b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f571fc2b2612b11b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f571fc2b2612b11b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f571fc2b2612b11b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f571fc2b2612b11b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f571fc2b2612b11b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f571fc2b2612b11b)]
    fn reference_f571fc2b2612b11b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f571fc2b2612b11b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_0dbeae2101119d25(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_0DBEAE2101119D25,
        GROUP_NAME,
        "count_pcre_a_f0_9_8_0dbeae2101119d25"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_0dbeae2101119d25)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_0dbeae2101119d25)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_0dbeae2101119d25)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_0dbeae2101119d25)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_0dbeae2101119d25)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_0dbeae2101119d25)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_0dbeae2101119d25)]
    #[bench::zero_run(args = (7usize), setup = setup_native_0dbeae2101119d25)]
    #[bench::space_run(args = (8usize), setup = setup_native_0dbeae2101119d25)]
    #[bench::newline_run(args = (9usize), setup = setup_native_0dbeae2101119d25)]
    #[bench::alternating(args = (10usize), setup = setup_native_0dbeae2101119d25)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_0dbeae2101119d25)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_0dbeae2101119d25)]
    fn native_0dbeae2101119d25(input: support::Input) -> usize {
        let result = native_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_0dbeae2101119d25"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0dbeae2101119d25(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0DBEAE2101119D25,
        GROUP_NAME,
        "count_rust_a_f0_9_8_0dbeae2101119d25"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0dbeae2101119d25)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0dbeae2101119d25)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0dbeae2101119d25)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0dbeae2101119d25)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0dbeae2101119d25)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0dbeae2101119d25)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0dbeae2101119d25)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0dbeae2101119d25)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0dbeae2101119d25)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0dbeae2101119d25)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0dbeae2101119d25)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0dbeae2101119d25)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0dbeae2101119d25)]
    fn rust_0dbeae2101119d25(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0dbeae2101119d25"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0dbeae2101119d25(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0DBEAE2101119D25,
        GROUP_NAME,
        "count_rust_a_f0_9_8_0dbeae2101119d25"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0dbeae2101119d25)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0dbeae2101119d25)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0dbeae2101119d25)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0dbeae2101119d25)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0dbeae2101119d25)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0dbeae2101119d25)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0dbeae2101119d25)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0dbeae2101119d25)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0dbeae2101119d25)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0dbeae2101119d25)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0dbeae2101119d25)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0dbeae2101119d25)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0dbeae2101119d25)]
    fn reference_0dbeae2101119d25(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0dbeae2101119d25"
        );
        std::hint::black_box(result)
    }
    fn setup_native_17dc1747aa294000(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_17DC1747AA294000,
        GROUP_NAME,
        "count_pcre_a_z0_9_2_17dc1747aa294000"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_17dc1747aa294000)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_17dc1747aa294000)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_17dc1747aa294000)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_17dc1747aa294000)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_17dc1747aa294000)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_17dc1747aa294000)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_17dc1747aa294000)]
    #[bench::zero_run(args = (7usize), setup = setup_native_17dc1747aa294000)]
    #[bench::space_run(args = (8usize), setup = setup_native_17dc1747aa294000)]
    #[bench::newline_run(args = (9usize), setup = setup_native_17dc1747aa294000)]
    #[bench::alternating(args = (10usize), setup = setup_native_17dc1747aa294000)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_17dc1747aa294000)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_17dc1747aa294000)]
    fn native_17dc1747aa294000(input: support::Input) -> usize {
        let result = native_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_17dc1747aa294000"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_17dc1747aa294000(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_17DC1747AA294000,
        GROUP_NAME,
        "count_rust_a_z0_9_2_17dc1747aa294000"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_17dc1747aa294000)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_17dc1747aa294000)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_17dc1747aa294000)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_17dc1747aa294000)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_17dc1747aa294000)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_17dc1747aa294000)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_17dc1747aa294000)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_17dc1747aa294000)]
    #[bench::space_run(args = (8usize), setup = setup_rust_17dc1747aa294000)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_17dc1747aa294000)]
    #[bench::alternating(args = (10usize), setup = setup_rust_17dc1747aa294000)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_17dc1747aa294000)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_17dc1747aa294000)]
    fn rust_17dc1747aa294000(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_17dc1747aa294000"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_17dc1747aa294000(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_17DC1747AA294000,
        GROUP_NAME,
        "count_rust_a_z0_9_2_17dc1747aa294000"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_17dc1747aa294000)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_17dc1747aa294000)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_17dc1747aa294000)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_17dc1747aa294000)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_17dc1747aa294000)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_17dc1747aa294000)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_17dc1747aa294000)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_17dc1747aa294000)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_17dc1747aa294000)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_17dc1747aa294000)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_17dc1747aa294000)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_17dc1747aa294000)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_17dc1747aa294000)]
    fn reference_17dc1747aa294000(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_17dc1747aa294000"
        );
        std::hint::black_box(result)
    }
    fn setup_native_19249b4377224df8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_19249B4377224DF8,
        GROUP_NAME,
        "count_pcre_a_f0_9a_f_19249b4377224df8"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_19249b4377224df8)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_19249b4377224df8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_19249b4377224df8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_19249b4377224df8)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_19249b4377224df8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_19249b4377224df8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_19249b4377224df8)]
    #[bench::zero_run(args = (7usize), setup = setup_native_19249b4377224df8)]
    #[bench::space_run(args = (8usize), setup = setup_native_19249b4377224df8)]
    #[bench::newline_run(args = (9usize), setup = setup_native_19249b4377224df8)]
    #[bench::alternating(args = (10usize), setup = setup_native_19249b4377224df8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_19249b4377224df8)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_19249b4377224df8)]
    fn native_19249b4377224df8(input: support::Input) -> usize {
        let result = native_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_19249b4377224df8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_19249b4377224df8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_19249B4377224DF8,
        GROUP_NAME,
        "count_rust_a_f0_9a_f_19249b4377224df8"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_19249b4377224df8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_19249b4377224df8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_19249b4377224df8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_19249b4377224df8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_19249b4377224df8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_19249b4377224df8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_19249b4377224df8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_19249b4377224df8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_19249b4377224df8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_19249b4377224df8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_19249b4377224df8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_19249b4377224df8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_19249b4377224df8)]
    fn rust_19249b4377224df8(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_19249b4377224df8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_19249b4377224df8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_19249B4377224DF8,
        GROUP_NAME,
        "count_rust_a_f0_9a_f_19249b4377224df8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_19249b4377224df8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_19249b4377224df8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_19249b4377224df8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_19249b4377224df8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_19249b4377224df8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_19249b4377224df8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_19249b4377224df8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_19249b4377224df8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_19249b4377224df8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_19249b4377224df8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_19249b4377224df8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_19249b4377224df8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_19249b4377224df8)]
    fn reference_19249b4377224df8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_19249b4377224df8"
        );
        std::hint::black_box(result)
    }
    fn setup_native_1d1fde169635a36d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_1D1FDE169635A36D,
        GROUP_NAME,
        "count_pcre_a_za_z0_9_1d1fde169635a36d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_1d1fde169635a36d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_1d1fde169635a36d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_1d1fde169635a36d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_1d1fde169635a36d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_1d1fde169635a36d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_1d1fde169635a36d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_1d1fde169635a36d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_1d1fde169635a36d)]
    #[bench::space_run(args = (8usize), setup = setup_native_1d1fde169635a36d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_1d1fde169635a36d)]
    #[bench::alternating(args = (10usize), setup = setup_native_1d1fde169635a36d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_1d1fde169635a36d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_1d1fde169635a36d)]
    fn native_1d1fde169635a36d(input: support::Input) -> usize {
        let result = native_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_1d1fde169635a36d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1d1fde169635a36d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1D1FDE169635A36D,
        GROUP_NAME,
        "count_rust_a_za_z0_9_1d1fde169635a36d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1d1fde169635a36d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1d1fde169635a36d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1d1fde169635a36d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1d1fde169635a36d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1d1fde169635a36d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1d1fde169635a36d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1d1fde169635a36d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1d1fde169635a36d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1d1fde169635a36d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1d1fde169635a36d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1d1fde169635a36d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1d1fde169635a36d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1d1fde169635a36d)]
    fn rust_1d1fde169635a36d(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1d1fde169635a36d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1d1fde169635a36d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1D1FDE169635A36D,
        GROUP_NAME,
        "count_rust_a_za_z0_9_1d1fde169635a36d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1d1fde169635a36d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1d1fde169635a36d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1d1fde169635a36d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1d1fde169635a36d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1d1fde169635a36d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1d1fde169635a36d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1d1fde169635a36d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1d1fde169635a36d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1d1fde169635a36d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1d1fde169635a36d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1d1fde169635a36d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1d1fde169635a36d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1d1fde169635a36d)]
    fn reference_1d1fde169635a36d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1d1fde169635a36d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_2dfaacb521391b7a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_2DFAACB521391B7A,
        GROUP_NAME,
        "count_pcre_a_za_z0_9_2dfaacb521391b7a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_2dfaacb521391b7a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_2dfaacb521391b7a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_2dfaacb521391b7a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_2dfaacb521391b7a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_2dfaacb521391b7a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_2dfaacb521391b7a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_2dfaacb521391b7a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_2dfaacb521391b7a)]
    #[bench::space_run(args = (8usize), setup = setup_native_2dfaacb521391b7a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_2dfaacb521391b7a)]
    #[bench::alternating(args = (10usize), setup = setup_native_2dfaacb521391b7a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_2dfaacb521391b7a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_2dfaacb521391b7a)]
    fn native_2dfaacb521391b7a(input: support::Input) -> usize {
        let result = native_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_2dfaacb521391b7a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2dfaacb521391b7a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2DFAACB521391B7A,
        GROUP_NAME,
        "count_rust_a_za_z0_9_2dfaacb521391b7a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2dfaacb521391b7a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2dfaacb521391b7a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2dfaacb521391b7a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2dfaacb521391b7a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2dfaacb521391b7a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2dfaacb521391b7a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2dfaacb521391b7a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2dfaacb521391b7a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2dfaacb521391b7a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2dfaacb521391b7a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2dfaacb521391b7a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2dfaacb521391b7a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2dfaacb521391b7a)]
    fn rust_2dfaacb521391b7a(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2dfaacb521391b7a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2dfaacb521391b7a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2DFAACB521391B7A,
        GROUP_NAME,
        "count_rust_a_za_z0_9_2dfaacb521391b7a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2dfaacb521391b7a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2dfaacb521391b7a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2dfaacb521391b7a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2dfaacb521391b7a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2dfaacb521391b7a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2dfaacb521391b7a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2dfaacb521391b7a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2dfaacb521391b7a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2dfaacb521391b7a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2dfaacb521391b7a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2dfaacb521391b7a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2dfaacb521391b7a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2dfaacb521391b7a)]
    fn reference_2dfaacb521391b7a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2dfaacb521391b7a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_343066c901386275(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_343066C901386275,
        GROUP_NAME,
        "count_pcre_0_9a_fa_f_343066c901386275"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_343066c901386275)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_343066c901386275)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_343066c901386275)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_343066c901386275)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_343066c901386275)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_343066c901386275)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_343066c901386275)]
    #[bench::zero_run(args = (7usize), setup = setup_native_343066c901386275)]
    #[bench::space_run(args = (8usize), setup = setup_native_343066c901386275)]
    #[bench::newline_run(args = (9usize), setup = setup_native_343066c901386275)]
    #[bench::alternating(args = (10usize), setup = setup_native_343066c901386275)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_343066c901386275)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_343066c901386275)]
    fn native_343066c901386275(input: support::Input) -> usize {
        let result = native_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_343066c901386275"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_343066c901386275(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_343066C901386275,
        GROUP_NAME,
        "count_rust_0_9a_fa_f_343066c901386275"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_343066c901386275)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_343066c901386275)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_343066c901386275)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_343066c901386275)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_343066c901386275)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_343066c901386275)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_343066c901386275)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_343066c901386275)]
    #[bench::space_run(args = (8usize), setup = setup_rust_343066c901386275)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_343066c901386275)]
    #[bench::alternating(args = (10usize), setup = setup_rust_343066c901386275)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_343066c901386275)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_343066c901386275)]
    fn rust_343066c901386275(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_343066c901386275"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_343066c901386275(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_343066C901386275,
        GROUP_NAME,
        "count_rust_0_9a_fa_f_343066c901386275"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_343066c901386275)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_343066c901386275)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_343066c901386275)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_343066c901386275)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_343066c901386275)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_343066c901386275)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_343066c901386275)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_343066c901386275)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_343066c901386275)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_343066c901386275)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_343066c901386275)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_343066c901386275)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_343066c901386275)]
    fn reference_343066c901386275(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_343066c901386275"
        );
        std::hint::black_box(result)
    }
    fn setup_native_4120a7fe26d598ba(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_4120A7FE26D598BA,
        GROUP_NAME,
        "count_pcre_a_za_z0_9_4120a7fe26d598ba"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_4120a7fe26d598ba)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_4120a7fe26d598ba)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_4120a7fe26d598ba)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_4120a7fe26d598ba)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_4120a7fe26d598ba)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_4120a7fe26d598ba)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_4120a7fe26d598ba)]
    #[bench::zero_run(args = (7usize), setup = setup_native_4120a7fe26d598ba)]
    #[bench::space_run(args = (8usize), setup = setup_native_4120a7fe26d598ba)]
    #[bench::newline_run(args = (9usize), setup = setup_native_4120a7fe26d598ba)]
    #[bench::alternating(args = (10usize), setup = setup_native_4120a7fe26d598ba)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_4120a7fe26d598ba)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_4120a7fe26d598ba)]
    fn native_4120a7fe26d598ba(input: support::Input) -> usize {
        let result = native_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_4120a7fe26d598ba"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4120a7fe26d598ba(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4120A7FE26D598BA,
        GROUP_NAME,
        "count_rust_a_za_z0_9_4120a7fe26d598ba"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4120a7fe26d598ba)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4120a7fe26d598ba)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4120a7fe26d598ba)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4120a7fe26d598ba)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4120a7fe26d598ba)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4120a7fe26d598ba)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4120a7fe26d598ba)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4120a7fe26d598ba)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4120a7fe26d598ba)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4120a7fe26d598ba)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4120a7fe26d598ba)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4120a7fe26d598ba)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4120a7fe26d598ba)]
    fn rust_4120a7fe26d598ba(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4120a7fe26d598ba"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4120a7fe26d598ba(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4120A7FE26D598BA,
        GROUP_NAME,
        "count_rust_a_za_z0_9_4120a7fe26d598ba"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4120a7fe26d598ba)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4120a7fe26d598ba)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4120a7fe26d598ba)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4120a7fe26d598ba)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4120a7fe26d598ba)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4120a7fe26d598ba)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4120a7fe26d598ba)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4120a7fe26d598ba)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4120a7fe26d598ba)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4120a7fe26d598ba)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4120a7fe26d598ba)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4120a7fe26d598ba)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4120a7fe26d598ba)]
    fn reference_4120a7fe26d598ba(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4120a7fe26d598ba"
        );
        std::hint::black_box(result)
    }
    fn setup_native_51d85f864263feca(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_51D85F864263FECA,
        GROUP_NAME,
        "count_pcre_a_za_z0_9_51d85f864263feca"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_51d85f864263feca)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_51d85f864263feca)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_51d85f864263feca)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_51d85f864263feca)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_51d85f864263feca)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_51d85f864263feca)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_51d85f864263feca)]
    #[bench::zero_run(args = (7usize), setup = setup_native_51d85f864263feca)]
    #[bench::space_run(args = (8usize), setup = setup_native_51d85f864263feca)]
    #[bench::newline_run(args = (9usize), setup = setup_native_51d85f864263feca)]
    #[bench::alternating(args = (10usize), setup = setup_native_51d85f864263feca)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_51d85f864263feca)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_51d85f864263feca)]
    fn native_51d85f864263feca(input: support::Input) -> usize {
        let result = native_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_51d85f864263feca"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_51d85f864263feca(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_51D85F864263FECA,
        GROUP_NAME,
        "count_rust_a_za_z0_9_51d85f864263feca"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_51d85f864263feca)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_51d85f864263feca)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_51d85f864263feca)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_51d85f864263feca)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_51d85f864263feca)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_51d85f864263feca)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_51d85f864263feca)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_51d85f864263feca)]
    #[bench::space_run(args = (8usize), setup = setup_rust_51d85f864263feca)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_51d85f864263feca)]
    #[bench::alternating(args = (10usize), setup = setup_rust_51d85f864263feca)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_51d85f864263feca)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_51d85f864263feca)]
    fn rust_51d85f864263feca(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_51d85f864263feca"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_51d85f864263feca(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_51D85F864263FECA,
        GROUP_NAME,
        "count_rust_a_za_z0_9_51d85f864263feca"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_51d85f864263feca)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_51d85f864263feca)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_51d85f864263feca)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_51d85f864263feca)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_51d85f864263feca)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_51d85f864263feca)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_51d85f864263feca)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_51d85f864263feca)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_51d85f864263feca)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_51d85f864263feca)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_51d85f864263feca)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_51d85f864263feca)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_51d85f864263feca)]
    fn reference_51d85f864263feca(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_51d85f864263feca"
        );
        std::hint::black_box(result)
    }
    fn setup_native_54c76e73b85087a3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_54C76E73B85087A3,
        GROUP_NAME,
        "count_pcre_0_9a_fa_f_54c76e73b85087a3"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_54c76e73b85087a3)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_54c76e73b85087a3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_54c76e73b85087a3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_54c76e73b85087a3)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_54c76e73b85087a3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_54c76e73b85087a3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_54c76e73b85087a3)]
    #[bench::zero_run(args = (7usize), setup = setup_native_54c76e73b85087a3)]
    #[bench::space_run(args = (8usize), setup = setup_native_54c76e73b85087a3)]
    #[bench::newline_run(args = (9usize), setup = setup_native_54c76e73b85087a3)]
    #[bench::alternating(args = (10usize), setup = setup_native_54c76e73b85087a3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_54c76e73b85087a3)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_54c76e73b85087a3)]
    fn native_54c76e73b85087a3(input: support::Input) -> usize {
        let result = native_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_54c76e73b85087a3"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_54c76e73b85087a3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_54C76E73B85087A3,
        GROUP_NAME,
        "count_rust_0_9a_fa_f_54c76e73b85087a3"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_54c76e73b85087a3)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_54c76e73b85087a3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_54c76e73b85087a3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_54c76e73b85087a3)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_54c76e73b85087a3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_54c76e73b85087a3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_54c76e73b85087a3)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_54c76e73b85087a3)]
    #[bench::space_run(args = (8usize), setup = setup_rust_54c76e73b85087a3)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_54c76e73b85087a3)]
    #[bench::alternating(args = (10usize), setup = setup_rust_54c76e73b85087a3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_54c76e73b85087a3)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_54c76e73b85087a3)]
    fn rust_54c76e73b85087a3(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_54c76e73b85087a3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_54c76e73b85087a3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_54C76E73B85087A3,
        GROUP_NAME,
        "count_rust_0_9a_fa_f_54c76e73b85087a3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_54c76e73b85087a3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_54c76e73b85087a3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_54c76e73b85087a3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_54c76e73b85087a3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_54c76e73b85087a3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_54c76e73b85087a3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_54c76e73b85087a3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_54c76e73b85087a3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_54c76e73b85087a3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_54c76e73b85087a3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_54c76e73b85087a3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_54c76e73b85087a3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_54c76e73b85087a3)]
    fn reference_54c76e73b85087a3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_54c76e73b85087a3"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_711e368a81531f78(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_711E368A81531F78,
        GROUP_NAME,
        "count_rust_a_0_9a_f_711e368a81531f78"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_711e368a81531f78)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_711e368a81531f78)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_711e368a81531f78)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_711e368a81531f78)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_711e368a81531f78)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_711e368a81531f78)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_711e368a81531f78)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_711e368a81531f78)]
    #[bench::space_run(args = (8usize), setup = setup_rust_711e368a81531f78)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_711e368a81531f78)]
    #[bench::alternating(args = (10usize), setup = setup_rust_711e368a81531f78)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_711e368a81531f78)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_711e368a81531f78)]
    fn rust_711e368a81531f78(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_711e368a81531f78"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_711e368a81531f78(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_711E368A81531F78,
        GROUP_NAME,
        "count_rust_a_0_9a_f_711e368a81531f78"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_711e368a81531f78)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_711e368a81531f78)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_711e368a81531f78)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_711e368a81531f78)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_711e368a81531f78)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_711e368a81531f78)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_711e368a81531f78)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_711e368a81531f78)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_711e368a81531f78)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_711e368a81531f78)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_711e368a81531f78)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_711e368a81531f78)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_711e368a81531f78)]
    fn reference_711e368a81531f78(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_711e368a81531f78"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a558d22857a51ae8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A558D22857A51AE8,
        GROUP_NAME,
        "count_pcre_a_za_z_2_a558d22857a51ae8"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a558d22857a51ae8)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a558d22857a51ae8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a558d22857a51ae8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a558d22857a51ae8)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a558d22857a51ae8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a558d22857a51ae8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a558d22857a51ae8)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a558d22857a51ae8)]
    #[bench::space_run(args = (8usize), setup = setup_native_a558d22857a51ae8)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a558d22857a51ae8)]
    #[bench::alternating(args = (10usize), setup = setup_native_a558d22857a51ae8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a558d22857a51ae8)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a558d22857a51ae8)]
    fn native_a558d22857a51ae8(input: support::Input) -> usize {
        let result = native_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a558d22857a51ae8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a558d22857a51ae8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A558D22857A51AE8,
        GROUP_NAME,
        "count_rust_a_za_z_2_a558d22857a51ae8"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a558d22857a51ae8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a558d22857a51ae8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a558d22857a51ae8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a558d22857a51ae8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a558d22857a51ae8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a558d22857a51ae8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a558d22857a51ae8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a558d22857a51ae8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a558d22857a51ae8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a558d22857a51ae8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a558d22857a51ae8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a558d22857a51ae8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a558d22857a51ae8)]
    fn rust_a558d22857a51ae8(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a558d22857a51ae8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a558d22857a51ae8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A558D22857A51AE8,
        GROUP_NAME,
        "count_rust_a_za_z_2_a558d22857a51ae8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a558d22857a51ae8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a558d22857a51ae8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a558d22857a51ae8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a558d22857a51ae8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a558d22857a51ae8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a558d22857a51ae8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a558d22857a51ae8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a558d22857a51ae8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a558d22857a51ae8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a558d22857a51ae8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a558d22857a51ae8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a558d22857a51ae8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a558d22857a51ae8)]
    fn reference_a558d22857a51ae8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a558d22857a51ae8"
        );
        std::hint::black_box(result)
    }
    fn setup_native_bdc94de6424da49a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_BDC94DE6424DA49A,
        GROUP_NAME,
        "count_pcre_a_za_z0_9_bdc94de6424da49a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_bdc94de6424da49a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_bdc94de6424da49a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_bdc94de6424da49a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_bdc94de6424da49a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_bdc94de6424da49a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_bdc94de6424da49a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_bdc94de6424da49a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_bdc94de6424da49a)]
    #[bench::space_run(args = (8usize), setup = setup_native_bdc94de6424da49a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_bdc94de6424da49a)]
    #[bench::alternating(args = (10usize), setup = setup_native_bdc94de6424da49a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_bdc94de6424da49a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_bdc94de6424da49a)]
    fn native_bdc94de6424da49a(input: support::Input) -> usize {
        let result = native_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_bdc94de6424da49a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_bdc94de6424da49a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_BDC94DE6424DA49A,
        GROUP_NAME,
        "count_rust_a_za_z0_9_bdc94de6424da49a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_bdc94de6424da49a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_bdc94de6424da49a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_bdc94de6424da49a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_bdc94de6424da49a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_bdc94de6424da49a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_bdc94de6424da49a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_bdc94de6424da49a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_bdc94de6424da49a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_bdc94de6424da49a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_bdc94de6424da49a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_bdc94de6424da49a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_bdc94de6424da49a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_bdc94de6424da49a)]
    fn rust_bdc94de6424da49a(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_bdc94de6424da49a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_bdc94de6424da49a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BDC94DE6424DA49A,
        GROUP_NAME,
        "count_rust_a_za_z0_9_bdc94de6424da49a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_bdc94de6424da49a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_bdc94de6424da49a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_bdc94de6424da49a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_bdc94de6424da49a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_bdc94de6424da49a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_bdc94de6424da49a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_bdc94de6424da49a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_bdc94de6424da49a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_bdc94de6424da49a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_bdc94de6424da49a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_bdc94de6424da49a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_bdc94de6424da49a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_bdc94de6424da49a)]
    fn reference_bdc94de6424da49a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_bdc94de6424da49a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c725149ce1ea3bfd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_C725149CE1EA3BFD,
        GROUP_NAME,
        "count_pcre_0_9a_f_8_c725149ce1ea3bfd"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_c725149ce1ea3bfd)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c725149ce1ea3bfd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c725149ce1ea3bfd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c725149ce1ea3bfd)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c725149ce1ea3bfd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c725149ce1ea3bfd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c725149ce1ea3bfd)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c725149ce1ea3bfd)]
    #[bench::space_run(args = (8usize), setup = setup_native_c725149ce1ea3bfd)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c725149ce1ea3bfd)]
    #[bench::alternating(args = (10usize), setup = setup_native_c725149ce1ea3bfd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c725149ce1ea3bfd)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c725149ce1ea3bfd)]
    fn native_c725149ce1ea3bfd(input: support::Input) -> usize {
        let result = native_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c725149ce1ea3bfd"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c725149ce1ea3bfd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C725149CE1EA3BFD,
        GROUP_NAME,
        "count_rust_0_9a_f_8_c725149ce1ea3bfd"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c725149ce1ea3bfd)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c725149ce1ea3bfd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c725149ce1ea3bfd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c725149ce1ea3bfd)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c725149ce1ea3bfd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c725149ce1ea3bfd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c725149ce1ea3bfd)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c725149ce1ea3bfd)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c725149ce1ea3bfd)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c725149ce1ea3bfd)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c725149ce1ea3bfd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c725149ce1ea3bfd)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c725149ce1ea3bfd)]
    fn rust_c725149ce1ea3bfd(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c725149ce1ea3bfd"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c725149ce1ea3bfd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C725149CE1EA3BFD,
        GROUP_NAME,
        "count_rust_0_9a_f_8_c725149ce1ea3bfd"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c725149ce1ea3bfd)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c725149ce1ea3bfd)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c725149ce1ea3bfd)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c725149ce1ea3bfd)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c725149ce1ea3bfd)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c725149ce1ea3bfd)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c725149ce1ea3bfd)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c725149ce1ea3bfd)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c725149ce1ea3bfd)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c725149ce1ea3bfd)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c725149ce1ea3bfd)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c725149ce1ea3bfd)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c725149ce1ea3bfd)]
    fn reference_c725149ce1ea3bfd(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c725149ce1ea3bfd"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ecc9a24192652f5f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_ECC9A24192652F5F,
        GROUP_NAME,
        "count_pcre_0_9a_f_64_ecc9a24192652f5f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ecc9a24192652f5f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ecc9a24192652f5f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ecc9a24192652f5f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ecc9a24192652f5f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ecc9a24192652f5f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ecc9a24192652f5f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ecc9a24192652f5f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ecc9a24192652f5f)]
    #[bench::space_run(args = (8usize), setup = setup_native_ecc9a24192652f5f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ecc9a24192652f5f)]
    #[bench::alternating(args = (10usize), setup = setup_native_ecc9a24192652f5f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ecc9a24192652f5f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ecc9a24192652f5f)]
    fn native_ecc9a24192652f5f(input: support::Input) -> usize {
        let result = native_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ecc9a24192652f5f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ecc9a24192652f5f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_ECC9A24192652F5F,
        GROUP_NAME,
        "count_rust_0_9a_f_64_ecc9a24192652f5f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ecc9a24192652f5f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ecc9a24192652f5f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ecc9a24192652f5f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ecc9a24192652f5f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ecc9a24192652f5f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ecc9a24192652f5f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ecc9a24192652f5f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ecc9a24192652f5f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ecc9a24192652f5f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ecc9a24192652f5f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ecc9a24192652f5f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ecc9a24192652f5f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ecc9a24192652f5f)]
    fn rust_ecc9a24192652f5f(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ecc9a24192652f5f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ecc9a24192652f5f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_ECC9A24192652F5F,
        GROUP_NAME,
        "count_rust_0_9a_f_64_ecc9a24192652f5f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ecc9a24192652f5f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ecc9a24192652f5f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ecc9a24192652f5f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ecc9a24192652f5f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ecc9a24192652f5f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ecc9a24192652f5f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ecc9a24192652f5f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ecc9a24192652f5f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ecc9a24192652f5f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ecc9a24192652f5f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ecc9a24192652f5f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ecc9a24192652f5f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ecc9a24192652f5f)]
    fn reference_ecc9a24192652f5f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ecc9a24192652f5f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f42b0fa592634bb2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F42B0FA592634BB2,
        GROUP_NAME,
        "count_pcre_0_9_1_4_f42b0fa592634bb2"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f42b0fa592634bb2)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f42b0fa592634bb2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f42b0fa592634bb2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f42b0fa592634bb2)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f42b0fa592634bb2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f42b0fa592634bb2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f42b0fa592634bb2)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f42b0fa592634bb2)]
    #[bench::space_run(args = (8usize), setup = setup_native_f42b0fa592634bb2)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f42b0fa592634bb2)]
    #[bench::alternating(args = (10usize), setup = setup_native_f42b0fa592634bb2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f42b0fa592634bb2)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f42b0fa592634bb2)]
    fn native_f42b0fa592634bb2(input: support::Input) -> usize {
        let result = native_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f42b0fa592634bb2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f42b0fa592634bb2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F42B0FA592634BB2,
        GROUP_NAME,
        "count_rust_0_9_1_4_f42b0fa592634bb2"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f42b0fa592634bb2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f42b0fa592634bb2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f42b0fa592634bb2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f42b0fa592634bb2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f42b0fa592634bb2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f42b0fa592634bb2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f42b0fa592634bb2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f42b0fa592634bb2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f42b0fa592634bb2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f42b0fa592634bb2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f42b0fa592634bb2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f42b0fa592634bb2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f42b0fa592634bb2)]
    fn rust_f42b0fa592634bb2(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f42b0fa592634bb2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f42b0fa592634bb2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F42B0FA592634BB2,
        GROUP_NAME,
        "count_rust_0_9_1_4_f42b0fa592634bb2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f42b0fa592634bb2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f42b0fa592634bb2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f42b0fa592634bb2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f42b0fa592634bb2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f42b0fa592634bb2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f42b0fa592634bb2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f42b0fa592634bb2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f42b0fa592634bb2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f42b0fa592634bb2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f42b0fa592634bb2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f42b0fa592634bb2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f42b0fa592634bb2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f42b0fa592634bb2)]
    fn reference_f42b0fa592634bb2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f42b0fa592634bb2"
        );
        std::hint::black_box(result)
    }
    fn setup_native_fc1d88729ba5170c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_FC1D88729BA5170C,
        GROUP_NAME,
        "count_pcre_a_f0_9_32_fc1d88729ba5170c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_fc1d88729ba5170c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_fc1d88729ba5170c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_fc1d88729ba5170c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_fc1d88729ba5170c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_fc1d88729ba5170c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_fc1d88729ba5170c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_fc1d88729ba5170c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_fc1d88729ba5170c)]
    #[bench::space_run(args = (8usize), setup = setup_native_fc1d88729ba5170c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_fc1d88729ba5170c)]
    #[bench::alternating(args = (10usize), setup = setup_native_fc1d88729ba5170c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_fc1d88729ba5170c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_fc1d88729ba5170c)]
    fn native_fc1d88729ba5170c(input: support::Input) -> usize {
        let result = native_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_fc1d88729ba5170c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_fc1d88729ba5170c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_FC1D88729BA5170C,
        GROUP_NAME,
        "count_rust_a_f0_9_32_fc1d88729ba5170c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_fc1d88729ba5170c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_fc1d88729ba5170c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_fc1d88729ba5170c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_fc1d88729ba5170c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_fc1d88729ba5170c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_fc1d88729ba5170c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_fc1d88729ba5170c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_fc1d88729ba5170c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_fc1d88729ba5170c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_fc1d88729ba5170c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_fc1d88729ba5170c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_fc1d88729ba5170c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_fc1d88729ba5170c)]
    fn rust_fc1d88729ba5170c(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_fc1d88729ba5170c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_fc1d88729ba5170c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FC1D88729BA5170C,
        GROUP_NAME,
        "count_rust_a_f0_9_32_fc1d88729ba5170c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_fc1d88729ba5170c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_fc1d88729ba5170c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_fc1d88729ba5170c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_fc1d88729ba5170c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_fc1d88729ba5170c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_fc1d88729ba5170c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_fc1d88729ba5170c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_fc1d88729ba5170c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_fc1d88729ba5170c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_fc1d88729ba5170c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_fc1d88729ba5170c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_fc1d88729ba5170c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_fc1d88729ba5170c)]
    fn reference_fc1d88729ba5170c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_fc1d88729ba5170c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_fe9a0953b219b374(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_FE9A0953B219B374,
        GROUP_NAME,
        "count_pcre_0_9a_za_z_fe9a0953b219b374"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_fe9a0953b219b374)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_fe9a0953b219b374)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_fe9a0953b219b374)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_fe9a0953b219b374)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_fe9a0953b219b374)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_fe9a0953b219b374)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_fe9a0953b219b374)]
    #[bench::zero_run(args = (7usize), setup = setup_native_fe9a0953b219b374)]
    #[bench::space_run(args = (8usize), setup = setup_native_fe9a0953b219b374)]
    #[bench::newline_run(args = (9usize), setup = setup_native_fe9a0953b219b374)]
    #[bench::alternating(args = (10usize), setup = setup_native_fe9a0953b219b374)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_fe9a0953b219b374)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_fe9a0953b219b374)]
    fn native_fe9a0953b219b374(input: support::Input) -> usize {
        let result = native_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_fe9a0953b219b374"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_fe9a0953b219b374(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_FE9A0953B219B374,
        GROUP_NAME,
        "count_rust_0_9a_za_z_fe9a0953b219b374"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_fe9a0953b219b374)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_fe9a0953b219b374)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_fe9a0953b219b374)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_fe9a0953b219b374)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_fe9a0953b219b374)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_fe9a0953b219b374)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_fe9a0953b219b374)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_fe9a0953b219b374)]
    #[bench::space_run(args = (8usize), setup = setup_rust_fe9a0953b219b374)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_fe9a0953b219b374)]
    #[bench::alternating(args = (10usize), setup = setup_rust_fe9a0953b219b374)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_fe9a0953b219b374)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_fe9a0953b219b374)]
    fn rust_fe9a0953b219b374(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_fe9a0953b219b374"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_fe9a0953b219b374(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FE9A0953B219B374,
        GROUP_NAME,
        "count_rust_0_9a_za_z_fe9a0953b219b374"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_fe9a0953b219b374)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_fe9a0953b219b374)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_fe9a0953b219b374)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_fe9a0953b219b374)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_fe9a0953b219b374)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_fe9a0953b219b374)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_fe9a0953b219b374)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_fe9a0953b219b374)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_fe9a0953b219b374)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_fe9a0953b219b374)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_fe9a0953b219b374)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_fe9a0953b219b374)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_fe9a0953b219b374)]
    fn reference_fe9a0953b219b374(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_fe9a0953b219b374"
        );
        std::hint::black_box(result)
    }
    fn setup_native_fafc3634d43533fc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_FAFC3634D43533FC,
        GROUP_NAME,
        "count_pcre_0_9_9_0_fafc3634d43533fc"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_fafc3634d43533fc)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_fafc3634d43533fc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_fafc3634d43533fc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_fafc3634d43533fc)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_fafc3634d43533fc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_fafc3634d43533fc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_fafc3634d43533fc)]
    #[bench::zero_run(args = (7usize), setup = setup_native_fafc3634d43533fc)]
    #[bench::space_run(args = (8usize), setup = setup_native_fafc3634d43533fc)]
    #[bench::newline_run(args = (9usize), setup = setup_native_fafc3634d43533fc)]
    #[bench::alternating(args = (10usize), setup = setup_native_fafc3634d43533fc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_fafc3634d43533fc)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_fafc3634d43533fc)]
    fn native_fafc3634d43533fc(input: support::Input) -> usize {
        let result = native_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_fafc3634d43533fc"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_fafc3634d43533fc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_FAFC3634D43533FC,
        GROUP_NAME,
        "count_rust_0_9_9_0_fafc3634d43533fc"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_fafc3634d43533fc)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_fafc3634d43533fc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_fafc3634d43533fc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_fafc3634d43533fc)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_fafc3634d43533fc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_fafc3634d43533fc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_fafc3634d43533fc)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_fafc3634d43533fc)]
    #[bench::space_run(args = (8usize), setup = setup_rust_fafc3634d43533fc)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_fafc3634d43533fc)]
    #[bench::alternating(args = (10usize), setup = setup_rust_fafc3634d43533fc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_fafc3634d43533fc)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_fafc3634d43533fc)]
    fn rust_fafc3634d43533fc(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_fafc3634d43533fc"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_fafc3634d43533fc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FAFC3634D43533FC,
        GROUP_NAME,
        "count_rust_0_9_9_0_fafc3634d43533fc"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_fafc3634d43533fc)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_fafc3634d43533fc)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_fafc3634d43533fc)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_fafc3634d43533fc)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_fafc3634d43533fc)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_fafc3634d43533fc)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_fafc3634d43533fc)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_fafc3634d43533fc)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_fafc3634d43533fc)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_fafc3634d43533fc)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_fafc3634d43533fc)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_fafc3634d43533fc)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_fafc3634d43533fc)]
    fn reference_fafc3634d43533fc(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_fafc3634d43533fc"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ba5d3df9c562d6d1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_BA5D3DF9C562D6D1,
        GROUP_NAME,
        "count_pcre_a_z_2_0_ba5d3df9c562d6d1"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ba5d3df9c562d6d1)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ba5d3df9c562d6d1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ba5d3df9c562d6d1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ba5d3df9c562d6d1)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ba5d3df9c562d6d1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ba5d3df9c562d6d1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ba5d3df9c562d6d1)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ba5d3df9c562d6d1)]
    #[bench::space_run(args = (8usize), setup = setup_native_ba5d3df9c562d6d1)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ba5d3df9c562d6d1)]
    #[bench::alternating(args = (10usize), setup = setup_native_ba5d3df9c562d6d1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ba5d3df9c562d6d1)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ba5d3df9c562d6d1)]
    fn native_ba5d3df9c562d6d1(input: support::Input) -> usize {
        let result = native_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ba5d3df9c562d6d1"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ba5d3df9c562d6d1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_BA5D3DF9C562D6D1,
        GROUP_NAME,
        "count_rust_a_z_2_0_ba5d3df9c562d6d1"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ba5d3df9c562d6d1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ba5d3df9c562d6d1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ba5d3df9c562d6d1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ba5d3df9c562d6d1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ba5d3df9c562d6d1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ba5d3df9c562d6d1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ba5d3df9c562d6d1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ba5d3df9c562d6d1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ba5d3df9c562d6d1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ba5d3df9c562d6d1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ba5d3df9c562d6d1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ba5d3df9c562d6d1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ba5d3df9c562d6d1)]
    fn rust_ba5d3df9c562d6d1(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ba5d3df9c562d6d1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ba5d3df9c562d6d1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BA5D3DF9C562D6D1,
        GROUP_NAME,
        "count_rust_a_z_2_0_ba5d3df9c562d6d1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ba5d3df9c562d6d1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ba5d3df9c562d6d1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ba5d3df9c562d6d1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ba5d3df9c562d6d1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ba5d3df9c562d6d1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ba5d3df9c562d6d1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ba5d3df9c562d6d1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ba5d3df9c562d6d1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ba5d3df9c562d6d1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ba5d3df9c562d6d1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ba5d3df9c562d6d1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ba5d3df9c562d6d1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ba5d3df9c562d6d1)]
    fn reference_ba5d3df9c562d6d1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ba5d3df9c562d6d1"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_14e3aadb0541de33(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_14E3AADB0541DE33,
        GROUP_NAME,
        "count_rust_0_9a_f_16_14e3aadb0541de33"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_14e3aadb0541de33)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_14e3aadb0541de33)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_14e3aadb0541de33)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_14e3aadb0541de33)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_14e3aadb0541de33)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_14e3aadb0541de33)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_14e3aadb0541de33)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_14e3aadb0541de33)]
    #[bench::space_run(args = (8usize), setup = setup_rust_14e3aadb0541de33)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_14e3aadb0541de33)]
    #[bench::alternating(args = (10usize), setup = setup_rust_14e3aadb0541de33)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_14e3aadb0541de33)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_14e3aadb0541de33)]
    fn rust_14e3aadb0541de33(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_14e3aadb0541de33"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_14e3aadb0541de33(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_14E3AADB0541DE33,
        GROUP_NAME,
        "count_rust_0_9a_f_16_14e3aadb0541de33"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_14e3aadb0541de33)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_14e3aadb0541de33)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_14e3aadb0541de33)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_14e3aadb0541de33)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_14e3aadb0541de33)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_14e3aadb0541de33)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_14e3aadb0541de33)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_14e3aadb0541de33)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_14e3aadb0541de33)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_14e3aadb0541de33)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_14e3aadb0541de33)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_14e3aadb0541de33)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_14e3aadb0541de33)]
    fn reference_14e3aadb0541de33(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_14e3aadb0541de33"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_866c2f4babb3ae9a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_866C2F4BABB3AE9A,
        GROUP_NAME,
        "count_rust_0_9a_f_12_866c2f4babb3ae9a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_866c2f4babb3ae9a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_866c2f4babb3ae9a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_866c2f4babb3ae9a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_866c2f4babb3ae9a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_866c2f4babb3ae9a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_866c2f4babb3ae9a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_866c2f4babb3ae9a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_866c2f4babb3ae9a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_866c2f4babb3ae9a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_866c2f4babb3ae9a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_866c2f4babb3ae9a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_866c2f4babb3ae9a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_866c2f4babb3ae9a)]
    fn rust_866c2f4babb3ae9a(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_866c2f4babb3ae9a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_866c2f4babb3ae9a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_866C2F4BABB3AE9A,
        GROUP_NAME,
        "count_rust_0_9a_f_12_866c2f4babb3ae9a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_866c2f4babb3ae9a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_866c2f4babb3ae9a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_866c2f4babb3ae9a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_866c2f4babb3ae9a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_866c2f4babb3ae9a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_866c2f4babb3ae9a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_866c2f4babb3ae9a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_866c2f4babb3ae9a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_866c2f4babb3ae9a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_866c2f4babb3ae9a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_866c2f4babb3ae9a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_866c2f4babb3ae9a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_866c2f4babb3ae9a)]
    fn reference_866c2f4babb3ae9a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_866c2f4babb3ae9a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b3c1d0766f2e10ee(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B3C1D0766F2E10EE,
        GROUP_NAME,
        "count_rust_a_z_8_14_b3c1d0766f2e10ee"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b3c1d0766f2e10ee)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b3c1d0766f2e10ee)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b3c1d0766f2e10ee)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b3c1d0766f2e10ee)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b3c1d0766f2e10ee)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b3c1d0766f2e10ee)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b3c1d0766f2e10ee)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b3c1d0766f2e10ee)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b3c1d0766f2e10ee)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b3c1d0766f2e10ee)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b3c1d0766f2e10ee)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b3c1d0766f2e10ee)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b3c1d0766f2e10ee)]
    fn rust_b3c1d0766f2e10ee(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b3c1d0766f2e10ee"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b3c1d0766f2e10ee(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B3C1D0766F2E10EE,
        GROUP_NAME,
        "count_rust_a_z_8_14_b3c1d0766f2e10ee"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b3c1d0766f2e10ee)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b3c1d0766f2e10ee)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b3c1d0766f2e10ee)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b3c1d0766f2e10ee)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b3c1d0766f2e10ee)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b3c1d0766f2e10ee)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b3c1d0766f2e10ee)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b3c1d0766f2e10ee)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b3c1d0766f2e10ee)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b3c1d0766f2e10ee)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b3c1d0766f2e10ee)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b3c1d0766f2e10ee)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b3c1d0766f2e10ee)]
    fn reference_b3c1d0766f2e10ee(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b3c1d0766f2e10ee"
        );
        std::hint::black_box(result)
    }
    fn setup_native_55c4a6b4b93a5a1b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_55C4A6B4B93A5A1B,
        GROUP_NAME,
        "count_pcre_0_9_3_0_55c4a6b4b93a5a1b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_55c4a6b4b93a5a1b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_55c4a6b4b93a5a1b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_55c4a6b4b93a5a1b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_55c4a6b4b93a5a1b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_55c4a6b4b93a5a1b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_55c4a6b4b93a5a1b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_55c4a6b4b93a5a1b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_55c4a6b4b93a5a1b)]
    #[bench::space_run(args = (8usize), setup = setup_native_55c4a6b4b93a5a1b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_55c4a6b4b93a5a1b)]
    #[bench::alternating(args = (10usize), setup = setup_native_55c4a6b4b93a5a1b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_55c4a6b4b93a5a1b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_55c4a6b4b93a5a1b)]
    fn native_55c4a6b4b93a5a1b(input: support::Input) -> usize {
        let result = native_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_55c4a6b4b93a5a1b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_55c4a6b4b93a5a1b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_55C4A6B4B93A5A1B,
        GROUP_NAME,
        "count_rust_0_9_3_0_55c4a6b4b93a5a1b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_55c4a6b4b93a5a1b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_55c4a6b4b93a5a1b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_55c4a6b4b93a5a1b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_55c4a6b4b93a5a1b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_55c4a6b4b93a5a1b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_55c4a6b4b93a5a1b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_55c4a6b4b93a5a1b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_55c4a6b4b93a5a1b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_55c4a6b4b93a5a1b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_55c4a6b4b93a5a1b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_55c4a6b4b93a5a1b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_55c4a6b4b93a5a1b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_55c4a6b4b93a5a1b)]
    fn rust_55c4a6b4b93a5a1b(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_55c4a6b4b93a5a1b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_55c4a6b4b93a5a1b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_55C4A6B4B93A5A1B,
        GROUP_NAME,
        "count_rust_0_9_3_0_55c4a6b4b93a5a1b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_55c4a6b4b93a5a1b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_55c4a6b4b93a5a1b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_55c4a6b4b93a5a1b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_55c4a6b4b93a5a1b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_55c4a6b4b93a5a1b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_55c4a6b4b93a5a1b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_55c4a6b4b93a5a1b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_55c4a6b4b93a5a1b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_55c4a6b4b93a5a1b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_55c4a6b4b93a5a1b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_55c4a6b4b93a5a1b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_55c4a6b4b93a5a1b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_55c4a6b4b93a5a1b)]
    fn reference_55c4a6b4b93a5a1b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_55c4a6b4b93a5a1b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_5bbaf6b053b99970(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_5BBAF6B053B99970,
        GROUP_NAME,
        "count_pcre_0_9_4_0_5bbaf6b053b99970"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_5bbaf6b053b99970)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_5bbaf6b053b99970)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_5bbaf6b053b99970)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_5bbaf6b053b99970)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_5bbaf6b053b99970)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_5bbaf6b053b99970)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_5bbaf6b053b99970)]
    #[bench::zero_run(args = (7usize), setup = setup_native_5bbaf6b053b99970)]
    #[bench::space_run(args = (8usize), setup = setup_native_5bbaf6b053b99970)]
    #[bench::newline_run(args = (9usize), setup = setup_native_5bbaf6b053b99970)]
    #[bench::alternating(args = (10usize), setup = setup_native_5bbaf6b053b99970)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_5bbaf6b053b99970)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_5bbaf6b053b99970)]
    fn native_5bbaf6b053b99970(input: support::Input) -> usize {
        let result = native_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_5bbaf6b053b99970"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5bbaf6b053b99970(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5BBAF6B053B99970,
        GROUP_NAME,
        "count_rust_0_9_4_0_5bbaf6b053b99970"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5bbaf6b053b99970)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5bbaf6b053b99970)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5bbaf6b053b99970)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5bbaf6b053b99970)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5bbaf6b053b99970)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5bbaf6b053b99970)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5bbaf6b053b99970)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5bbaf6b053b99970)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5bbaf6b053b99970)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5bbaf6b053b99970)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5bbaf6b053b99970)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5bbaf6b053b99970)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5bbaf6b053b99970)]
    fn rust_5bbaf6b053b99970(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5bbaf6b053b99970"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5bbaf6b053b99970(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5BBAF6B053B99970,
        GROUP_NAME,
        "count_rust_0_9_4_0_5bbaf6b053b99970"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5bbaf6b053b99970)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5bbaf6b053b99970)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5bbaf6b053b99970)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5bbaf6b053b99970)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5bbaf6b053b99970)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5bbaf6b053b99970)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5bbaf6b053b99970)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5bbaf6b053b99970)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5bbaf6b053b99970)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5bbaf6b053b99970)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5bbaf6b053b99970)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5bbaf6b053b99970)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5bbaf6b053b99970)]
    fn reference_5bbaf6b053b99970(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5bbaf6b053b99970"
        );
        std::hint::black_box(result)
    }
    fn setup_native_08c64b7308893f8f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_08C64B7308893F8F,
        GROUP_NAME,
        "count_pcre_0_9_4_0_08c64b7308893f8f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_08c64b7308893f8f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_08c64b7308893f8f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_08c64b7308893f8f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_08c64b7308893f8f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_08c64b7308893f8f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_08c64b7308893f8f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_08c64b7308893f8f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_08c64b7308893f8f)]
    #[bench::space_run(args = (8usize), setup = setup_native_08c64b7308893f8f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_08c64b7308893f8f)]
    #[bench::alternating(args = (10usize), setup = setup_native_08c64b7308893f8f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_08c64b7308893f8f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_08c64b7308893f8f)]
    fn native_08c64b7308893f8f(input: support::Input) -> usize {
        let result = native_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_08c64b7308893f8f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_08c64b7308893f8f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_08C64B7308893F8F,
        GROUP_NAME,
        "count_rust_0_9_4_0_08c64b7308893f8f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_08c64b7308893f8f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_08c64b7308893f8f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_08c64b7308893f8f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_08c64b7308893f8f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_08c64b7308893f8f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_08c64b7308893f8f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_08c64b7308893f8f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_08c64b7308893f8f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_08c64b7308893f8f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_08c64b7308893f8f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_08c64b7308893f8f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_08c64b7308893f8f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_08c64b7308893f8f)]
    fn rust_08c64b7308893f8f(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_08c64b7308893f8f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_08c64b7308893f8f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_08C64B7308893F8F,
        GROUP_NAME,
        "count_rust_0_9_4_0_08c64b7308893f8f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_08c64b7308893f8f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_08c64b7308893f8f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_08c64b7308893f8f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_08c64b7308893f8f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_08c64b7308893f8f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_08c64b7308893f8f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_08c64b7308893f8f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_08c64b7308893f8f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_08c64b7308893f8f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_08c64b7308893f8f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_08c64b7308893f8f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_08c64b7308893f8f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_08c64b7308893f8f)]
    fn reference_08c64b7308893f8f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_08c64b7308893f8f"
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
                criterion::BenchmarkId::new(NATIVE_AE4E97ACA1D5519F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ae4e97aca1d5519f(regime);
                    bencher.iter(|| native_ae4e97aca1d5519f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_AE4E97ACA1D5519F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ae4e97aca1d5519f(regime);
                    bencher.iter(|| rust_ae4e97aca1d5519f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_AE4E97ACA1D5519F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ae4e97aca1d5519f(regime);
                    bencher.iter(|| reference_ae4e97aca1d5519f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_CB2E3DC4FBAFCDB2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_cb2e3dc4fbafcdb2(regime);
                    bencher.iter(|| native_cb2e3dc4fbafcdb2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CB2E3DC4FBAFCDB2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_cb2e3dc4fbafcdb2(regime);
                    bencher.iter(|| rust_cb2e3dc4fbafcdb2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CB2E3DC4FBAFCDB2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_cb2e3dc4fbafcdb2(regime);
                    bencher.iter(|| reference_cb2e3dc4fbafcdb2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_3651EB7241DA1C6F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_3651eb7241da1c6f(regime);
                    bencher.iter(|| native_3651eb7241da1c6f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3651EB7241DA1C6F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3651eb7241da1c6f(regime);
                    bencher.iter(|| rust_3651eb7241da1c6f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3651EB7241DA1C6F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3651eb7241da1c6f(regime);
                    bencher.iter(|| reference_3651eb7241da1c6f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_64DC6AEDAD2A34F6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_64dc6aedad2a34f6(regime);
                    bencher.iter(|| rust_64dc6aedad2a34f6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_64DC6AEDAD2A34F6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_64dc6aedad2a34f6(regime);
                    bencher.iter(|| reference_64dc6aedad2a34f6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_ECBF7770235AA36A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ecbf7770235aa36a(regime);
                    bencher.iter(|| native_ecbf7770235aa36a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_ECBF7770235AA36A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ecbf7770235aa36a(regime);
                    bencher.iter(|| rust_ecbf7770235aa36a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_ECBF7770235AA36A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ecbf7770235aa36a(regime);
                    bencher.iter(|| reference_ecbf7770235aa36a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_CC87DBB6817393DC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_cc87dbb6817393dc(regime);
                    bencher.iter(|| native_cc87dbb6817393dc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CC87DBB6817393DC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_cc87dbb6817393dc(regime);
                    bencher.iter(|| rust_cc87dbb6817393dc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CC87DBB6817393DC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_cc87dbb6817393dc(regime);
                    bencher.iter(|| reference_cc87dbb6817393dc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F571FC2B2612B11B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f571fc2b2612b11b(regime);
                    bencher.iter(|| rust_f571fc2b2612b11b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F571FC2B2612B11B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f571fc2b2612b11b(regime);
                    bencher.iter(|| reference_f571fc2b2612b11b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_0DBEAE2101119D25.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_0dbeae2101119d25(regime);
                    bencher.iter(|| native_0dbeae2101119d25(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0DBEAE2101119D25.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0dbeae2101119d25(regime);
                    bencher.iter(|| rust_0dbeae2101119d25(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0DBEAE2101119D25.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0dbeae2101119d25(regime);
                    bencher.iter(|| reference_0dbeae2101119d25(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_17DC1747AA294000.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_17dc1747aa294000(regime);
                    bencher.iter(|| native_17dc1747aa294000(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_17DC1747AA294000.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_17dc1747aa294000(regime);
                    bencher.iter(|| rust_17dc1747aa294000(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_17DC1747AA294000.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_17dc1747aa294000(regime);
                    bencher.iter(|| reference_17dc1747aa294000(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_19249B4377224DF8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_19249b4377224df8(regime);
                    bencher.iter(|| native_19249b4377224df8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_19249B4377224DF8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_19249b4377224df8(regime);
                    bencher.iter(|| rust_19249b4377224df8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_19249B4377224DF8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_19249b4377224df8(regime);
                    bencher.iter(|| reference_19249b4377224df8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_1D1FDE169635A36D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_1d1fde169635a36d(regime);
                    bencher.iter(|| native_1d1fde169635a36d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1D1FDE169635A36D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1d1fde169635a36d(regime);
                    bencher.iter(|| rust_1d1fde169635a36d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1D1FDE169635A36D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1d1fde169635a36d(regime);
                    bencher.iter(|| reference_1d1fde169635a36d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_2DFAACB521391B7A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_2dfaacb521391b7a(regime);
                    bencher.iter(|| native_2dfaacb521391b7a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2DFAACB521391B7A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2dfaacb521391b7a(regime);
                    bencher.iter(|| rust_2dfaacb521391b7a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2DFAACB521391B7A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2dfaacb521391b7a(regime);
                    bencher.iter(|| reference_2dfaacb521391b7a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_343066C901386275.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_343066c901386275(regime);
                    bencher.iter(|| native_343066c901386275(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_343066C901386275.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_343066c901386275(regime);
                    bencher.iter(|| rust_343066c901386275(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_343066C901386275.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_343066c901386275(regime);
                    bencher.iter(|| reference_343066c901386275(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_4120A7FE26D598BA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_4120a7fe26d598ba(regime);
                    bencher.iter(|| native_4120a7fe26d598ba(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4120A7FE26D598BA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4120a7fe26d598ba(regime);
                    bencher.iter(|| rust_4120a7fe26d598ba(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4120A7FE26D598BA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4120a7fe26d598ba(regime);
                    bencher.iter(|| reference_4120a7fe26d598ba(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_51D85F864263FECA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_51d85f864263feca(regime);
                    bencher.iter(|| native_51d85f864263feca(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_51D85F864263FECA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_51d85f864263feca(regime);
                    bencher.iter(|| rust_51d85f864263feca(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_51D85F864263FECA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_51d85f864263feca(regime);
                    bencher.iter(|| reference_51d85f864263feca(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_54C76E73B85087A3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_54c76e73b85087a3(regime);
                    bencher.iter(|| native_54c76e73b85087a3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_54C76E73B85087A3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_54c76e73b85087a3(regime);
                    bencher.iter(|| rust_54c76e73b85087a3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_54C76E73B85087A3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_54c76e73b85087a3(regime);
                    bencher.iter(|| reference_54c76e73b85087a3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_711E368A81531F78.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_711e368a81531f78(regime);
                    bencher.iter(|| rust_711e368a81531f78(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_711E368A81531F78.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_711e368a81531f78(regime);
                    bencher.iter(|| reference_711e368a81531f78(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A558D22857A51AE8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a558d22857a51ae8(regime);
                    bencher.iter(|| native_a558d22857a51ae8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A558D22857A51AE8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a558d22857a51ae8(regime);
                    bencher.iter(|| rust_a558d22857a51ae8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A558D22857A51AE8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a558d22857a51ae8(regime);
                    bencher.iter(|| reference_a558d22857a51ae8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_BDC94DE6424DA49A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_bdc94de6424da49a(regime);
                    bencher.iter(|| native_bdc94de6424da49a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BDC94DE6424DA49A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_bdc94de6424da49a(regime);
                    bencher.iter(|| rust_bdc94de6424da49a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BDC94DE6424DA49A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_bdc94de6424da49a(regime);
                    bencher.iter(|| reference_bdc94de6424da49a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C725149CE1EA3BFD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c725149ce1ea3bfd(regime);
                    bencher.iter(|| native_c725149ce1ea3bfd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C725149CE1EA3BFD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c725149ce1ea3bfd(regime);
                    bencher.iter(|| rust_c725149ce1ea3bfd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C725149CE1EA3BFD.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c725149ce1ea3bfd(regime);
                    bencher.iter(|| reference_c725149ce1ea3bfd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_ECC9A24192652F5F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ecc9a24192652f5f(regime);
                    bencher.iter(|| native_ecc9a24192652f5f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_ECC9A24192652F5F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ecc9a24192652f5f(regime);
                    bencher.iter(|| rust_ecc9a24192652f5f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_ECC9A24192652F5F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ecc9a24192652f5f(regime);
                    bencher.iter(|| reference_ecc9a24192652f5f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F42B0FA592634BB2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f42b0fa592634bb2(regime);
                    bencher.iter(|| native_f42b0fa592634bb2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F42B0FA592634BB2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f42b0fa592634bb2(regime);
                    bencher.iter(|| rust_f42b0fa592634bb2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F42B0FA592634BB2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f42b0fa592634bb2(regime);
                    bencher.iter(|| reference_f42b0fa592634bb2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_FC1D88729BA5170C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_fc1d88729ba5170c(regime);
                    bencher.iter(|| native_fc1d88729ba5170c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FC1D88729BA5170C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_fc1d88729ba5170c(regime);
                    bencher.iter(|| rust_fc1d88729ba5170c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FC1D88729BA5170C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_fc1d88729ba5170c(regime);
                    bencher.iter(|| reference_fc1d88729ba5170c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_FE9A0953B219B374.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_fe9a0953b219b374(regime);
                    bencher.iter(|| native_fe9a0953b219b374(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FE9A0953B219B374.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_fe9a0953b219b374(regime);
                    bencher.iter(|| rust_fe9a0953b219b374(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FE9A0953B219B374.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_fe9a0953b219b374(regime);
                    bencher.iter(|| reference_fe9a0953b219b374(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_FAFC3634D43533FC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_fafc3634d43533fc(regime);
                    bencher.iter(|| native_fafc3634d43533fc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FAFC3634D43533FC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_fafc3634d43533fc(regime);
                    bencher.iter(|| rust_fafc3634d43533fc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FAFC3634D43533FC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_fafc3634d43533fc(regime);
                    bencher.iter(|| reference_fafc3634d43533fc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_BA5D3DF9C562D6D1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ba5d3df9c562d6d1(regime);
                    bencher.iter(|| native_ba5d3df9c562d6d1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BA5D3DF9C562D6D1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ba5d3df9c562d6d1(regime);
                    bencher.iter(|| rust_ba5d3df9c562d6d1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BA5D3DF9C562D6D1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ba5d3df9c562d6d1(regime);
                    bencher.iter(|| reference_ba5d3df9c562d6d1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_14E3AADB0541DE33.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_14e3aadb0541de33(regime);
                    bencher.iter(|| rust_14e3aadb0541de33(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_14E3AADB0541DE33.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_14e3aadb0541de33(regime);
                    bencher.iter(|| reference_14e3aadb0541de33(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_866C2F4BABB3AE9A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_866c2f4babb3ae9a(regime);
                    bencher.iter(|| rust_866c2f4babb3ae9a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_866C2F4BABB3AE9A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_866c2f4babb3ae9a(regime);
                    bencher.iter(|| reference_866c2f4babb3ae9a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B3C1D0766F2E10EE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b3c1d0766f2e10ee(regime);
                    bencher.iter(|| rust_b3c1d0766f2e10ee(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B3C1D0766F2E10EE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b3c1d0766f2e10ee(regime);
                    bencher.iter(|| reference_b3c1d0766f2e10ee(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_55C4A6B4B93A5A1B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_55c4a6b4b93a5a1b(regime);
                    bencher.iter(|| native_55c4a6b4b93a5a1b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_55C4A6B4B93A5A1B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_55c4a6b4b93a5a1b(regime);
                    bencher.iter(|| rust_55c4a6b4b93a5a1b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_55C4A6B4B93A5A1B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_55c4a6b4b93a5a1b(regime);
                    bencher.iter(|| reference_55c4a6b4b93a5a1b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_5BBAF6B053B99970.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_5bbaf6b053b99970(regime);
                    bencher.iter(|| native_5bbaf6b053b99970(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5BBAF6B053B99970.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5bbaf6b053b99970(regime);
                    bencher.iter(|| rust_5bbaf6b053b99970(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5BBAF6B053B99970.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5bbaf6b053b99970(regime);
                    bencher.iter(|| reference_5bbaf6b053b99970(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_08C64B7308893F8F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_08c64b7308893f8f(regime);
                    bencher.iter(|| native_08c64b7308893f8f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_08C64B7308893F8F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_08c64b7308893f8f(regime);
                    bencher.iter(|| rust_08c64b7308893f8f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_08C64B7308893F8F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_08c64b7308893f8f(regime);
                    bencher.iter(|| reference_08c64b7308893f8f(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_AE4E97ACA1D5519F , RUST_AE4E97ACA1D5519F , REFERENCE_AE4E97ACA1D5519F , NATIVE_CB2E3DC4FBAFCDB2 , RUST_CB2E3DC4FBAFCDB2 , REFERENCE_CB2E3DC4FBAFCDB2 , NATIVE_3651EB7241DA1C6F , RUST_3651EB7241DA1C6F , REFERENCE_3651EB7241DA1C6F , RUST_64DC6AEDAD2A34F6 , REFERENCE_64DC6AEDAD2A34F6 , NATIVE_ECBF7770235AA36A , RUST_ECBF7770235AA36A , REFERENCE_ECBF7770235AA36A , NATIVE_CC87DBB6817393DC , RUST_CC87DBB6817393DC , REFERENCE_CC87DBB6817393DC , RUST_F571FC2B2612B11B , REFERENCE_F571FC2B2612B11B , NATIVE_0DBEAE2101119D25 , RUST_0DBEAE2101119D25 , REFERENCE_0DBEAE2101119D25 , NATIVE_17DC1747AA294000 , RUST_17DC1747AA294000 , REFERENCE_17DC1747AA294000 , NATIVE_19249B4377224DF8 , RUST_19249B4377224DF8 , REFERENCE_19249B4377224DF8 , NATIVE_1D1FDE169635A36D , RUST_1D1FDE169635A36D , REFERENCE_1D1FDE169635A36D , NATIVE_2DFAACB521391B7A , RUST_2DFAACB521391B7A , REFERENCE_2DFAACB521391B7A , NATIVE_343066C901386275 , RUST_343066C901386275 , REFERENCE_343066C901386275 , NATIVE_4120A7FE26D598BA , RUST_4120A7FE26D598BA , REFERENCE_4120A7FE26D598BA , NATIVE_51D85F864263FECA , RUST_51D85F864263FECA , REFERENCE_51D85F864263FECA , NATIVE_54C76E73B85087A3 , RUST_54C76E73B85087A3 , REFERENCE_54C76E73B85087A3 , RUST_711E368A81531F78 , REFERENCE_711E368A81531F78 , NATIVE_A558D22857A51AE8 , RUST_A558D22857A51AE8 , REFERENCE_A558D22857A51AE8 , NATIVE_BDC94DE6424DA49A , RUST_BDC94DE6424DA49A , REFERENCE_BDC94DE6424DA49A , NATIVE_C725149CE1EA3BFD , RUST_C725149CE1EA3BFD , REFERENCE_C725149CE1EA3BFD , NATIVE_ECC9A24192652F5F , RUST_ECC9A24192652F5F , REFERENCE_ECC9A24192652F5F , NATIVE_F42B0FA592634BB2 , RUST_F42B0FA592634BB2 , REFERENCE_F42B0FA592634BB2 , NATIVE_FC1D88729BA5170C , RUST_FC1D88729BA5170C , REFERENCE_FC1D88729BA5170C , NATIVE_FE9A0953B219B374 , RUST_FE9A0953B219B374 , REFERENCE_FE9A0953B219B374 , NATIVE_FAFC3634D43533FC , RUST_FAFC3634D43533FC , REFERENCE_FAFC3634D43533FC , NATIVE_BA5D3DF9C562D6D1 , RUST_BA5D3DF9C562D6D1 , REFERENCE_BA5D3DF9C562D6D1 , RUST_14E3AADB0541DE33 , REFERENCE_14E3AADB0541DE33 , RUST_866C2F4BABB3AE9A , REFERENCE_866C2F4BABB3AE9A , RUST_B3C1D0766F2E10EE , REFERENCE_B3C1D0766F2E10EE , NATIVE_55C4A6B4B93A5A1B , RUST_55C4A6B4B93A5A1B , REFERENCE_55C4A6B4B93A5A1B , NATIVE_5BBAF6B053B99970 , RUST_5BBAF6B053B99970 , REFERENCE_5BBAF6B053B99970 , NATIVE_08C64B7308893F8F , RUST_08C64B7308893F8F , REFERENCE_08C64B7308893F8F] , } , } ,);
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
