//! Count workloads for related pcre expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_pcre_repeat_ascii_anchored_006";
regexity::regex!(Native0, "^[+-]?[0-9\\t ]+$", dialect = Pcre);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "^[+-]?[0-9\\t ]+$", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(Native1, "^[\\-+]?[0-9]+\\.[0-9]+$", dialect = Pcre);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "^[\\-+]?[0-9]+\\.[0-9]+$", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(Native2, "^[\\-+]?[0-9]*\\.?[0-9]+$", dialect = Pcre);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, "^[\\-+]?[0-9]*\\.?[0-9]+$", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(
    Native3,
    "^#?([A-F0-9]{2})([A-F0-9]{2})([A-F0-9]{2})",
    dialect = Pcre
);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(
    Rust3,
    "^#?([A-F0-9]{2})([A-F0-9]{2})([A-F0-9]{2})",
    dialect = Rust
);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(Native4, "^-?[a-z][a-z-]*$", dialect = Pcre);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Rust4, "^-?[a-z][a-z-]*$", dialect = Rust);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(Native5, "^-?[1-9][0-9]*$", dialect = Pcre);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Rust5, "^-?[1-9][0-9]*$", dialect = Rust);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(Native6, "^#?[0-9a-f]{6}$", dialect = Pcre);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Rust6, "^#?[0-9a-f]{6}$", dialect = Rust);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(Native7, "^\\-?[0-9]{1,8}\\.[0-9]{1,8}$", dialect = Pcre);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Rust7, "^\\-?[0-9]{1,8}\\.[0-9]{1,8}$", dialect = Rust);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(Native8, "^\\[?[0-9a-f:]*:", dialect = Pcre);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Rust8, "^\\[?[0-9a-f:]*:", dialect = Rust);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(
    Native9,
    "^&?(\\.\\.\\.)?&?\\$[A-Za-z0-9_]+,?$",
    dialect = Pcre
);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(
    Rust9,
    "^&?(\\.\\.\\.)?&?\\$[A-Za-z0-9_]+,?$",
    dialect = Rust
);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(Native10, "^\\\\?Traversable$", dialect = Pcre);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Rust10, "^\\\\?Traversable$", dialect = Rust);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(Native11, "^\\\\?Iterator$", dialect = Pcre);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Rust11, "^\\\\?Iterator$", dialect = Rust);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(Native12, "^\\\\?IteratorAggregate$", dialect = Pcre);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Rust12, "^\\\\?IteratorAggregate$", dialect = Rust);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(Native13, "^&?\\$[A-Za-z0-9_]+,?$", dialect = Pcre);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(Rust13, "^&?\\$[A-Za-z0-9_]+,?$", dialect = Rust);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(Native14, "^\\(?function ?\\(", dialect = Pcre);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(Rust14, "^\\(?function ?\\(", dialect = Rust);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(Native15, "^LG([0-9]+[A-Za-z]*)", dialect = Pcre);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Rust15, "^LG([0-9]+[A-Za-z]*)", dialect = Rust);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(Native16, "^ (E?SEARCH)", dialect = Pcre);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(Rust16, "^ (E?SEARCH)", dialect = Rust);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(Native17, "^-([a-zA-Z0-9]+)", dialect = Pcre);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(Rust17, "^-([a-zA-Z0-9]+)", dialect = Rust);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(Native18, "\\A ([A-Fa-f0-9]+)", dialect = Pcre);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(Rust18, "\\A ([A-Fa-f0-9]+)", dialect = Rust);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(Native19, "^done([a-zA-Z0-9]+)", dialect = Pcre);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(Rust19, "^done([a-zA-Z0-9]+)", dialect = Rust);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(Native20, "^SIE-([A-Za-z0-9]+)", dialect = Pcre);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(Rust20, "^SIE-([A-Za-z0-9]+)", dialect = Rust);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(Native21, "^Send: AUTH ([A-Z]+)", dialect = Pcre);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(Rust21, "^Send: AUTH ([A-Z]+)", dialect = Rust);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(Native22, "^en_([A-Z]+)", dialect = Pcre);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(Rust22, "^en_([A-Z]+)", dialect = Rust);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(Native23, "^_search_([a-zA-Z0-9_-]+)$", dialect = Pcre);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(Rust23, "^_search_([a-zA-Z0-9_-]+)$", dialect = Rust);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(Native24, "^last([0-9]+)$", dialect = Pcre);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(Rust24, "^last([0-9]+)$", dialect = Rust);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(Native25, "^headertable([a-z]+)$", dialect = Pcre);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(Rust25, "^headertable([a-z]+)$", dialect = Rust);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(Native26, "^editLast([0-9]+)$", dialect = Pcre);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(Rust26, "^editLast([0-9]+)$", dialect = Rust);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(Native27, "\\Alocale:([a-zA-Z0-9_-]+)\\z", dialect = Pcre);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(Rust27, "\\Alocale:([a-zA-Z0-9_-]+)\\z", dialect = Rust);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(Native28, "^\\*\\/([0-9]+),?", dialect = Pcre);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(Rust28, "^\\*\\/([0-9]+),?", dialect = Rust);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(Native29, "^\\* ([0-9]+) FETCH", dialect = Pcre);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(Rust29, "^\\* ([0-9]+) FETCH", dialect = Rust);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(Native30, "^--([_A-Z]+)--", dialect = Pcre);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(Rust30, "^--([_A-Z]+)--", dialect = Rust);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(Native31, "^\\[([a-z-]+)\\]", dialect = Pcre);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(Rust31, "^\\[([a-z-]+)\\]", dialect = Rust);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 10970usize,
        id: "f291e4850a5517c7",
        pattern: "^[+-]?[0-9\\t ]+$",
        engine: "PHP PCRE2",
        url: "https://github.com/bcit-ci/CodeIgniter/blob/3658d731eaabe6117298a105ffb5b9dd59e190ce/system/libraries/Xmlrpc.php",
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
        index: 11234usize,
        id: "b39756f3313b8720",
        pattern: "^[\\-+]?[0-9]+\\.[0-9]+$",
        engine: "PHP PCRE2",
        url: "https://github.com/bcit-ci/CodeIgniter/blob/3658d731eaabe6117298a105ffb5b9dd59e190ce/system/libraries/Form_validation.php",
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
        index: 11232usize,
        id: "85f7e0ae9b80282e",
        pattern: "^[\\-+]?[0-9]*\\.?[0-9]+$",
        engine: "PHP PCRE2",
        url: "https://github.com/bcit-ci/CodeIgniter/blob/3658d731eaabe6117298a105ffb5b9dd59e190ce/system/libraries/Form_validation.php",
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
        index: 8686usize,
        id: "cdd5ae2458123b7e",
        pattern: "^#?([A-F0-9]{2})([A-F0-9]{2})([A-F0-9]{2})",
        engine: "PHP PCRE2",
        url: "https://github.com/roundcube/roundcubemail/blob/3283b0e9e86f38e73d8f3736857d48ab9c175867/plugins/identicon/identicon_engine.php",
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
        index: 10345usize,
        id: "ab6793d6179517ca",
        pattern: "^-?[a-z][a-z-]*$",
        engine: "PHP PCRE2",
        url: "https://github.com/getgrav/grav/blob/893845561609a74f92cc08a2dd6ed458bcf3734c/system/src/Grav/Common/Media/Traits/MediaObjectTrait.php",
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
        index: 10343usize,
        id: "d986cfdd5ea701b8",
        pattern: "^-?[1-9][0-9]*$",
        engine: "PHP PCRE2",
        url: "https://github.com/vimeo/psalm/blob/7385c402699026d000ccce5f96415257c0ccc0d0/src/Psalm/Type/Atomic/TKeyedArray.php",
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
        index: 8687usize,
        id: "7260413829285d71",
        pattern: "^#?[0-9a-f]{6}$",
        engine: "PHP PCRE2",
        url: "https://github.com/roundcube/roundcubemail/blob/3283b0e9e86f38e73d8f3736857d48ab9c175867/plugins/identicon/identicon_engine.php",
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
        index: 11774usize,
        id: "b5f739365279b86b",
        pattern: "^\\-?[0-9]{1,8}\\.[0-9]{1,8}$",
        engine: "PHP PCRE2",
        url: "https://github.com/PrestaShop/PrestaShop/blob/240824bcc7d68af4651202816394296651ab013d/classes/Validate.php",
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
        index: 11911usize,
        id: "56458bed68f69299",
        pattern: "^\\[?[0-9a-f:]*:",
        engine: "PHP PCRE2",
        url: "https://github.com/WordPress/wordpress-develop/blob/3f5fdc537810c3b11f8084f3d35398edad5f8f35/src/wp-includes/functions.php",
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
        index: 8714usize,
        id: "b43613ddb9b2cda6",
        pattern: "^&?(\\.\\.\\.)?&?\\$[A-Za-z0-9_]+,?$",
        engine: "PHP PCRE2",
        url: "https://github.com/vimeo/psalm/blob/7385c402699026d000ccce5f96415257c0ccc0d0/src/Psalm/Internal/PhpVisitor/Reflector/FunctionLikeDocblockParser.php",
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
        index: 11937usize,
        id: "0dad0e3609aafb9b",
        pattern: "^\\\\?Traversable$",
        engine: "PHP PCRE2",
        url: "https://github.com/mockery/mockery/blob/c6401d35bcd28bd997382f2dae3545355ee77865/library/Mockery/Generator/MockConfiguration.php",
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
        index: 11935usize,
        id: "26170d01e50b9c4c",
        pattern: "^\\\\?Iterator$",
        engine: "PHP PCRE2",
        url: "https://github.com/mockery/mockery/blob/c6401d35bcd28bd997382f2dae3545355ee77865/library/Mockery/Generator/MockConfiguration.php",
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
        index: 11936usize,
        id: "7702c0718729ca05",
        pattern: "^\\\\?IteratorAggregate$",
        engine: "PHP PCRE2",
        url: "https://github.com/mockery/mockery/blob/c6401d35bcd28bd997382f2dae3545355ee77865/library/Mockery/Generator/MockConfiguration.php",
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
        index: 8715usize,
        id: "d613a7e5524c5d8b",
        pattern: "^&?\\$[A-Za-z0-9_]+,?$",
        engine: "PHP PCRE2",
        url: "https://github.com/vimeo/psalm/blob/7385c402699026d000ccce5f96415257c0ccc0d0/src/Psalm/Internal/PhpVisitor/Reflector/ClassLikeDocblockParser.php",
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
        index: 11731usize,
        id: "b5b787f102d8d6ff",
        pattern: "^\\(?function ?\\(",
        engine: "PHP PCRE2",
        url: "https://github.com/WordPress/wordpress-develop/blob/3f5fdc537810c3b11f8084f3d35398edad5f8f35/src/wp-includes/script-loader.php",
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
        index: 10789usize,
        id: "cf4a5e45a8b805a4",
        pattern: "^LG([0-9]+[A-Za-z]*)",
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
        index: 8578usize,
        id: "c0a024f37173ab34",
        pattern: "^ (E?SEARCH)",
        engine: "PHP PCRE2",
        url: "https://github.com/roundcube/roundcubemail/blob/3283b0e9e86f38e73d8f3736857d48ab9c175867/program/lib/Roundcube/rcube_result_index.php",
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
        index: 10298usize,
        id: "48673df783d6be24",
        pattern: "^-([a-zA-Z0-9]+)",
        engine: "PHP PCRE2",
        url: "https://github.com/WordPress/wordpress-develop/blob/3f5fdc537810c3b11f8084f3d35398edad5f8f35/src/wp-admin/includes/class-wp-importer.php",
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
        index: 6948usize,
        id: "7979d6838d75fc9a",
        pattern: "\\A ([A-Fa-f0-9]+)",
        engine: "Perl Regexp",
        url: "https://github.com/miyagawa/cpanminus/blob/c146b5b5f3426f9c957db929e39703ec5e1ec9a9/App-cpanminus/fatlib/HTTP/Tiny.pm",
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
        index: 12480usize,
        id: "8acde3ad083483d5",
        pattern: "^done([a-zA-Z0-9]+)",
        engine: "PHP PCRE2",
        url: "https://github.com/matomo-org/matomo/blob/0dc026007b69a7da2294e3f8ae51270937ec9206/core/DataAccess/Model.php",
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
        index: 10844usize,
        id: "8e8a6b2a3ce80fa7",
        pattern: "^SIE-([A-Za-z0-9]+)",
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
        index: 10852usize,
        id: "bd2d9abcc214efa7",
        pattern: "^Send: AUTH ([A-Z]+)",
        engine: "PHP PCRE2",
        url: "https://github.com/roundcube/roundcubemail/blob/3283b0e9e86f38e73d8f3736857d48ab9c175867/program/lib/Roundcube/rcube_smtp.php",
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
        index: 12487usize,
        id: "f12e38f61fff9265",
        pattern: "^en_([A-Z]+)",
        engine: "PHP PCRE2",
        url: "https://github.com/roundcube/roundcubemail/blob/3283b0e9e86f38e73d8f3736857d48ab9c175867/program/lib/Roundcube/rcube_spellchecker.php",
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
        index: 12361usize,
        id: "58cf92587e215921",
        pattern: "^_search_([a-zA-Z0-9_-]+)$",
        engine: "PHP PCRE2",
        url: "https://github.com/roundcube/roundcubemail/blob/3283b0e9e86f38e73d8f3736857d48ab9c175867/program/actions/contacts/search.php",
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
        index: 12690usize,
        id: "75de532369dee28b",
        pattern: "^last([0-9]+)$",
        engine: "PHP PCRE2",
        url: "https://github.com/matomo-org/matomo/blob/0dc026007b69a7da2294e3f8ae51270937ec9206/core/CronArchive/SegmentArchiving.php",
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
        index: 12561usize,
        id: "b9722f62c619c4f2",
        pattern: "^headertable([a-z]+)$",
        engine: "PHP PCRE2",
        url: "https://github.com/roundcube/roundcubemail/blob/3283b0e9e86f38e73d8f3736857d48ab9c175867/program/actions/mail/show.php",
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
        index: 12484usize,
        id: "cf223bba8d296e1f",
        pattern: "^editLast([0-9]+)$",
        engine: "PHP PCRE2",
        url: "https://github.com/matomo-org/matomo/blob/0dc026007b69a7da2294e3f8ae51270937ec9206/core/CronArchive/SegmentArchiving.php",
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
        index: 7258usize,
        id: "fe8a6f9eb01bd934",
        pattern: "\\Alocale:([a-zA-Z0-9_-]+)\\z",
        engine: "Ruby Onigmo",
        url: "https://github.com/discourse/discourse/blob/ed9f07d9f5cebcd9160c149cd179de98256e5dea/lib/search.rb",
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
        index: 11754usize,
        id: "0e92cd17e1772bdb",
        pattern: "^\\*\\/([0-9]+),?",
        engine: "PHP PCRE2",
        url: "https://github.com/getgrav/grav/blob/893845561609a74f92cc08a2dd6ed458bcf3734c/system/src/Grav/Common/Scheduler/Cron.php",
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
        index: 11746usize,
        id: "ed0caada60bc93b1",
        pattern: "^\\* ([0-9]+) FETCH",
        engine: "PHP PCRE2",
        url: "https://github.com/roundcube/roundcubemail/blob/3283b0e9e86f38e73d8f3736857d48ab9c175867/program/lib/Roundcube/rcube_imap_generic.php",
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
        index: 10309usize,
        id: "ed6d7d8f8c6b21f2",
        pattern: "^--([_A-Z]+)--",
        engine: "PHP PCRE2",
        url: "https://github.com/sebastianbergmann/phpunit/blob/20921d932420dd756331a2cae657b7b528933c4d/src/Runner/Phpt/Parser.php",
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
        index: 11902usize,
        id: "fd21a7a9bb3fb646",
        pattern: "^\\[([a-z-]+)\\]",
        engine: "PHP PCRE2",
        url: "https://github.com/roundcube/roundcubemail/blob/3283b0e9e86f38e73d8f3736857d48ab9c175867/program/lib/Roundcube/rcube_imap_generic.php",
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
    fn setup_native_f291e4850a5517c7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F291E4850A5517C7,
        GROUP_NAME,
        "count_pcre_0_9_t_f291e4850a5517c7"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f291e4850a5517c7)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f291e4850a5517c7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f291e4850a5517c7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f291e4850a5517c7)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f291e4850a5517c7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f291e4850a5517c7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f291e4850a5517c7)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f291e4850a5517c7)]
    #[bench::space_run(args = (8usize), setup = setup_native_f291e4850a5517c7)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f291e4850a5517c7)]
    #[bench::alternating(args = (10usize), setup = setup_native_f291e4850a5517c7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f291e4850a5517c7)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f291e4850a5517c7)]
    fn native_f291e4850a5517c7(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f291e4850a5517c7"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f291e4850a5517c7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_F291E4850A5517C7, GROUP_NAME, "count_rust_0_9_t_f291e4850a5517c7")]
    #[bench::empty(args = (0usize), setup = setup_rust_f291e4850a5517c7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f291e4850a5517c7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f291e4850a5517c7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f291e4850a5517c7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f291e4850a5517c7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f291e4850a5517c7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f291e4850a5517c7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f291e4850a5517c7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f291e4850a5517c7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f291e4850a5517c7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f291e4850a5517c7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f291e4850a5517c7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f291e4850a5517c7)]
    fn rust_f291e4850a5517c7(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f291e4850a5517c7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f291e4850a5517c7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F291E4850A5517C7,
        GROUP_NAME,
        "count_rust_0_9_t_f291e4850a5517c7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f291e4850a5517c7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f291e4850a5517c7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f291e4850a5517c7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f291e4850a5517c7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f291e4850a5517c7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f291e4850a5517c7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f291e4850a5517c7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f291e4850a5517c7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f291e4850a5517c7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f291e4850a5517c7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f291e4850a5517c7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f291e4850a5517c7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f291e4850a5517c7)]
    fn reference_f291e4850a5517c7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f291e4850a5517c7"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b39756f3313b8720(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B39756F3313B8720,
        GROUP_NAME,
        "count_pcre_0_9_0_9_b39756f3313b8720"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b39756f3313b8720)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b39756f3313b8720)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b39756f3313b8720)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b39756f3313b8720)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b39756f3313b8720)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b39756f3313b8720)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b39756f3313b8720)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b39756f3313b8720)]
    #[bench::space_run(args = (8usize), setup = setup_native_b39756f3313b8720)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b39756f3313b8720)]
    #[bench::alternating(args = (10usize), setup = setup_native_b39756f3313b8720)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b39756f3313b8720)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b39756f3313b8720)]
    fn native_b39756f3313b8720(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b39756f3313b8720"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b39756f3313b8720(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B39756F3313B8720,
        GROUP_NAME,
        "count_rust_0_9_0_9_b39756f3313b8720"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b39756f3313b8720)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b39756f3313b8720)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b39756f3313b8720)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b39756f3313b8720)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b39756f3313b8720)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b39756f3313b8720)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b39756f3313b8720)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b39756f3313b8720)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b39756f3313b8720)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b39756f3313b8720)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b39756f3313b8720)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b39756f3313b8720)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b39756f3313b8720)]
    fn rust_b39756f3313b8720(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b39756f3313b8720"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b39756f3313b8720(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B39756F3313B8720,
        GROUP_NAME,
        "count_rust_0_9_0_9_b39756f3313b8720"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b39756f3313b8720)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b39756f3313b8720)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b39756f3313b8720)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b39756f3313b8720)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b39756f3313b8720)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b39756f3313b8720)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b39756f3313b8720)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b39756f3313b8720)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b39756f3313b8720)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b39756f3313b8720)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b39756f3313b8720)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b39756f3313b8720)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b39756f3313b8720)]
    fn reference_b39756f3313b8720(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b39756f3313b8720"
        );
        std::hint::black_box(result)
    }
    fn setup_native_85f7e0ae9b80282e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_85F7E0AE9B80282E,
        GROUP_NAME,
        "count_pcre_0_9_0_9_85f7e0ae9b80282e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_85f7e0ae9b80282e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_85f7e0ae9b80282e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_85f7e0ae9b80282e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_85f7e0ae9b80282e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_85f7e0ae9b80282e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_85f7e0ae9b80282e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_85f7e0ae9b80282e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_85f7e0ae9b80282e)]
    #[bench::space_run(args = (8usize), setup = setup_native_85f7e0ae9b80282e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_85f7e0ae9b80282e)]
    #[bench::alternating(args = (10usize), setup = setup_native_85f7e0ae9b80282e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_85f7e0ae9b80282e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_85f7e0ae9b80282e)]
    fn native_85f7e0ae9b80282e(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_85f7e0ae9b80282e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_85f7e0ae9b80282e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_85F7E0AE9B80282E,
        GROUP_NAME,
        "count_rust_0_9_0_9_85f7e0ae9b80282e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_85f7e0ae9b80282e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_85f7e0ae9b80282e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_85f7e0ae9b80282e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_85f7e0ae9b80282e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_85f7e0ae9b80282e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_85f7e0ae9b80282e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_85f7e0ae9b80282e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_85f7e0ae9b80282e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_85f7e0ae9b80282e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_85f7e0ae9b80282e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_85f7e0ae9b80282e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_85f7e0ae9b80282e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_85f7e0ae9b80282e)]
    fn rust_85f7e0ae9b80282e(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_85f7e0ae9b80282e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_85f7e0ae9b80282e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_85F7E0AE9B80282E,
        GROUP_NAME,
        "count_rust_0_9_0_9_85f7e0ae9b80282e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_85f7e0ae9b80282e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_85f7e0ae9b80282e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_85f7e0ae9b80282e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_85f7e0ae9b80282e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_85f7e0ae9b80282e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_85f7e0ae9b80282e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_85f7e0ae9b80282e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_85f7e0ae9b80282e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_85f7e0ae9b80282e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_85f7e0ae9b80282e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_85f7e0ae9b80282e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_85f7e0ae9b80282e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_85f7e0ae9b80282e)]
    fn reference_85f7e0ae9b80282e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_85f7e0ae9b80282e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_cdd5ae2458123b7e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_CDD5AE2458123B7E,
        GROUP_NAME,
        "count_rust_a_f0_9_2_cdd5ae2458123b7e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_cdd5ae2458123b7e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_cdd5ae2458123b7e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_cdd5ae2458123b7e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_cdd5ae2458123b7e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_cdd5ae2458123b7e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_cdd5ae2458123b7e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_cdd5ae2458123b7e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_cdd5ae2458123b7e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_cdd5ae2458123b7e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_cdd5ae2458123b7e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_cdd5ae2458123b7e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_cdd5ae2458123b7e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_cdd5ae2458123b7e)]
    fn rust_cdd5ae2458123b7e(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_cdd5ae2458123b7e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_cdd5ae2458123b7e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CDD5AE2458123B7E,
        GROUP_NAME,
        "count_rust_a_f0_9_2_cdd5ae2458123b7e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_cdd5ae2458123b7e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_cdd5ae2458123b7e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_cdd5ae2458123b7e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_cdd5ae2458123b7e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_cdd5ae2458123b7e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_cdd5ae2458123b7e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_cdd5ae2458123b7e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_cdd5ae2458123b7e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_cdd5ae2458123b7e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_cdd5ae2458123b7e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_cdd5ae2458123b7e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_cdd5ae2458123b7e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_cdd5ae2458123b7e)]
    fn reference_cdd5ae2458123b7e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_cdd5ae2458123b7e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ab6793d6179517ca(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_AB6793D6179517CA,
        GROUP_NAME,
        "count_pcre_a_z_a_z_ab6793d6179517ca"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ab6793d6179517ca)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ab6793d6179517ca)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ab6793d6179517ca)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ab6793d6179517ca)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ab6793d6179517ca)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ab6793d6179517ca)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ab6793d6179517ca)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ab6793d6179517ca)]
    #[bench::space_run(args = (8usize), setup = setup_native_ab6793d6179517ca)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ab6793d6179517ca)]
    #[bench::alternating(args = (10usize), setup = setup_native_ab6793d6179517ca)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ab6793d6179517ca)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ab6793d6179517ca)]
    fn native_ab6793d6179517ca(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ab6793d6179517ca"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ab6793d6179517ca(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_AB6793D6179517CA,
        GROUP_NAME,
        "count_rust_a_z_a_z_ab6793d6179517ca"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ab6793d6179517ca)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ab6793d6179517ca)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ab6793d6179517ca)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ab6793d6179517ca)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ab6793d6179517ca)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ab6793d6179517ca)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ab6793d6179517ca)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ab6793d6179517ca)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ab6793d6179517ca)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ab6793d6179517ca)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ab6793d6179517ca)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ab6793d6179517ca)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ab6793d6179517ca)]
    fn rust_ab6793d6179517ca(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ab6793d6179517ca"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ab6793d6179517ca(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_AB6793D6179517CA,
        GROUP_NAME,
        "count_rust_a_z_a_z_ab6793d6179517ca"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ab6793d6179517ca)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ab6793d6179517ca)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ab6793d6179517ca)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ab6793d6179517ca)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ab6793d6179517ca)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ab6793d6179517ca)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ab6793d6179517ca)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ab6793d6179517ca)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ab6793d6179517ca)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ab6793d6179517ca)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ab6793d6179517ca)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ab6793d6179517ca)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ab6793d6179517ca)]
    fn reference_ab6793d6179517ca(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ab6793d6179517ca"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d986cfdd5ea701b8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D986CFDD5EA701B8,
        GROUP_NAME,
        "count_pcre_1_9_0_9_d986cfdd5ea701b8"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d986cfdd5ea701b8)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d986cfdd5ea701b8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d986cfdd5ea701b8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d986cfdd5ea701b8)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d986cfdd5ea701b8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d986cfdd5ea701b8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d986cfdd5ea701b8)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d986cfdd5ea701b8)]
    #[bench::space_run(args = (8usize), setup = setup_native_d986cfdd5ea701b8)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d986cfdd5ea701b8)]
    #[bench::alternating(args = (10usize), setup = setup_native_d986cfdd5ea701b8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d986cfdd5ea701b8)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d986cfdd5ea701b8)]
    fn native_d986cfdd5ea701b8(input: support::Input) -> usize {
        let result = native_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d986cfdd5ea701b8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d986cfdd5ea701b8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D986CFDD5EA701B8,
        GROUP_NAME,
        "count_rust_1_9_0_9_d986cfdd5ea701b8"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d986cfdd5ea701b8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d986cfdd5ea701b8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d986cfdd5ea701b8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d986cfdd5ea701b8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d986cfdd5ea701b8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d986cfdd5ea701b8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d986cfdd5ea701b8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d986cfdd5ea701b8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d986cfdd5ea701b8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d986cfdd5ea701b8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d986cfdd5ea701b8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d986cfdd5ea701b8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d986cfdd5ea701b8)]
    fn rust_d986cfdd5ea701b8(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d986cfdd5ea701b8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d986cfdd5ea701b8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D986CFDD5EA701B8,
        GROUP_NAME,
        "count_rust_1_9_0_9_d986cfdd5ea701b8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d986cfdd5ea701b8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d986cfdd5ea701b8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d986cfdd5ea701b8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d986cfdd5ea701b8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d986cfdd5ea701b8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d986cfdd5ea701b8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d986cfdd5ea701b8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d986cfdd5ea701b8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d986cfdd5ea701b8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d986cfdd5ea701b8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d986cfdd5ea701b8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d986cfdd5ea701b8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d986cfdd5ea701b8)]
    fn reference_d986cfdd5ea701b8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d986cfdd5ea701b8"
        );
        std::hint::black_box(result)
    }
    fn setup_native_7260413829285d71(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_7260413829285D71,
        GROUP_NAME,
        "count_pcre_0_9a_f_6_7260413829285d71"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_7260413829285d71)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_7260413829285d71)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_7260413829285d71)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_7260413829285d71)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_7260413829285d71)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_7260413829285d71)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_7260413829285d71)]
    #[bench::zero_run(args = (7usize), setup = setup_native_7260413829285d71)]
    #[bench::space_run(args = (8usize), setup = setup_native_7260413829285d71)]
    #[bench::newline_run(args = (9usize), setup = setup_native_7260413829285d71)]
    #[bench::alternating(args = (10usize), setup = setup_native_7260413829285d71)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_7260413829285d71)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_7260413829285d71)]
    fn native_7260413829285d71(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_7260413829285d71"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7260413829285d71(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7260413829285D71,
        GROUP_NAME,
        "count_rust_0_9a_f_6_7260413829285d71"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7260413829285d71)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7260413829285d71)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7260413829285d71)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7260413829285d71)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7260413829285d71)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7260413829285d71)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7260413829285d71)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7260413829285d71)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7260413829285d71)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7260413829285d71)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7260413829285d71)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7260413829285d71)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7260413829285d71)]
    fn rust_7260413829285d71(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7260413829285d71"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7260413829285d71(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7260413829285D71,
        GROUP_NAME,
        "count_rust_0_9a_f_6_7260413829285d71"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7260413829285d71)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7260413829285d71)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7260413829285d71)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7260413829285d71)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7260413829285d71)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7260413829285d71)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7260413829285d71)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7260413829285d71)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7260413829285d71)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7260413829285d71)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7260413829285d71)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7260413829285d71)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7260413829285d71)]
    fn reference_7260413829285d71(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7260413829285d71"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b5f739365279b86b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B5F739365279B86B,
        GROUP_NAME,
        "count_pcre_0_9_1_8_b5f739365279b86b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b5f739365279b86b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b5f739365279b86b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b5f739365279b86b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b5f739365279b86b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b5f739365279b86b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b5f739365279b86b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b5f739365279b86b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b5f739365279b86b)]
    #[bench::space_run(args = (8usize), setup = setup_native_b5f739365279b86b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b5f739365279b86b)]
    #[bench::alternating(args = (10usize), setup = setup_native_b5f739365279b86b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b5f739365279b86b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b5f739365279b86b)]
    fn native_b5f739365279b86b(input: support::Input) -> usize {
        let result = native_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b5f739365279b86b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b5f739365279b86b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B5F739365279B86B,
        GROUP_NAME,
        "count_rust_0_9_1_8_b5f739365279b86b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b5f739365279b86b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b5f739365279b86b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b5f739365279b86b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b5f739365279b86b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b5f739365279b86b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b5f739365279b86b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b5f739365279b86b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b5f739365279b86b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b5f739365279b86b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b5f739365279b86b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b5f739365279b86b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b5f739365279b86b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b5f739365279b86b)]
    fn rust_b5f739365279b86b(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b5f739365279b86b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b5f739365279b86b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B5F739365279B86B,
        GROUP_NAME,
        "count_rust_0_9_1_8_b5f739365279b86b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b5f739365279b86b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b5f739365279b86b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b5f739365279b86b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b5f739365279b86b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b5f739365279b86b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b5f739365279b86b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b5f739365279b86b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b5f739365279b86b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b5f739365279b86b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b5f739365279b86b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b5f739365279b86b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b5f739365279b86b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b5f739365279b86b)]
    fn reference_b5f739365279b86b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b5f739365279b86b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_56458bed68f69299(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_56458BED68F69299,
        GROUP_NAME,
        "count_rust_0_9a_f_56458bed68f69299"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_56458bed68f69299)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_56458bed68f69299)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_56458bed68f69299)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_56458bed68f69299)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_56458bed68f69299)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_56458bed68f69299)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_56458bed68f69299)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_56458bed68f69299)]
    #[bench::space_run(args = (8usize), setup = setup_rust_56458bed68f69299)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_56458bed68f69299)]
    #[bench::alternating(args = (10usize), setup = setup_rust_56458bed68f69299)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_56458bed68f69299)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_56458bed68f69299)]
    fn rust_56458bed68f69299(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_56458bed68f69299"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_56458bed68f69299(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_56458BED68F69299,
        GROUP_NAME,
        "count_rust_0_9a_f_56458bed68f69299"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_56458bed68f69299)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_56458bed68f69299)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_56458bed68f69299)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_56458bed68f69299)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_56458bed68f69299)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_56458bed68f69299)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_56458bed68f69299)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_56458bed68f69299)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_56458bed68f69299)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_56458bed68f69299)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_56458bed68f69299)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_56458bed68f69299)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_56458bed68f69299)]
    fn reference_56458bed68f69299(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_56458bed68f69299"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b43613ddb9b2cda6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B43613DDB9B2CDA6,
        GROUP_NAME,
        "count_pcre_a_za_z0_9_b43613ddb9b2cda6"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b43613ddb9b2cda6)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b43613ddb9b2cda6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b43613ddb9b2cda6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b43613ddb9b2cda6)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b43613ddb9b2cda6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b43613ddb9b2cda6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b43613ddb9b2cda6)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b43613ddb9b2cda6)]
    #[bench::space_run(args = (8usize), setup = setup_native_b43613ddb9b2cda6)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b43613ddb9b2cda6)]
    #[bench::alternating(args = (10usize), setup = setup_native_b43613ddb9b2cda6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b43613ddb9b2cda6)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b43613ddb9b2cda6)]
    fn native_b43613ddb9b2cda6(input: support::Input) -> usize {
        let result = native_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b43613ddb9b2cda6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b43613ddb9b2cda6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B43613DDB9B2CDA6,
        GROUP_NAME,
        "count_rust_a_za_z0_9_b43613ddb9b2cda6"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b43613ddb9b2cda6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b43613ddb9b2cda6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b43613ddb9b2cda6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b43613ddb9b2cda6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b43613ddb9b2cda6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b43613ddb9b2cda6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b43613ddb9b2cda6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b43613ddb9b2cda6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b43613ddb9b2cda6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b43613ddb9b2cda6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b43613ddb9b2cda6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b43613ddb9b2cda6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b43613ddb9b2cda6)]
    fn rust_b43613ddb9b2cda6(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b43613ddb9b2cda6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b43613ddb9b2cda6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B43613DDB9B2CDA6,
        GROUP_NAME,
        "count_rust_a_za_z0_9_b43613ddb9b2cda6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b43613ddb9b2cda6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b43613ddb9b2cda6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b43613ddb9b2cda6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b43613ddb9b2cda6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b43613ddb9b2cda6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b43613ddb9b2cda6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b43613ddb9b2cda6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b43613ddb9b2cda6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b43613ddb9b2cda6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b43613ddb9b2cda6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b43613ddb9b2cda6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b43613ddb9b2cda6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b43613ddb9b2cda6)]
    fn reference_b43613ddb9b2cda6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b43613ddb9b2cda6"
        );
        std::hint::black_box(result)
    }
    fn setup_native_0dad0e3609aafb9b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_0DAD0E3609AAFB9B,
        GROUP_NAME,
        "count_pcre_traversable_0dad0e3609aafb9b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_0dad0e3609aafb9b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_0dad0e3609aafb9b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_0dad0e3609aafb9b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_0dad0e3609aafb9b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_0dad0e3609aafb9b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_0dad0e3609aafb9b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_0dad0e3609aafb9b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_0dad0e3609aafb9b)]
    #[bench::space_run(args = (8usize), setup = setup_native_0dad0e3609aafb9b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_0dad0e3609aafb9b)]
    #[bench::alternating(args = (10usize), setup = setup_native_0dad0e3609aafb9b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_0dad0e3609aafb9b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_0dad0e3609aafb9b)]
    fn native_0dad0e3609aafb9b(input: support::Input) -> usize {
        let result = native_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_0dad0e3609aafb9b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0dad0e3609aafb9b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0DAD0E3609AAFB9B,
        GROUP_NAME,
        "count_rust_traversable_0dad0e3609aafb9b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0dad0e3609aafb9b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0dad0e3609aafb9b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0dad0e3609aafb9b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0dad0e3609aafb9b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0dad0e3609aafb9b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0dad0e3609aafb9b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0dad0e3609aafb9b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0dad0e3609aafb9b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0dad0e3609aafb9b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0dad0e3609aafb9b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0dad0e3609aafb9b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0dad0e3609aafb9b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0dad0e3609aafb9b)]
    fn rust_0dad0e3609aafb9b(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0dad0e3609aafb9b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0dad0e3609aafb9b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0DAD0E3609AAFB9B,
        GROUP_NAME,
        "count_rust_traversable_0dad0e3609aafb9b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0dad0e3609aafb9b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0dad0e3609aafb9b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0dad0e3609aafb9b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0dad0e3609aafb9b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0dad0e3609aafb9b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0dad0e3609aafb9b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0dad0e3609aafb9b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0dad0e3609aafb9b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0dad0e3609aafb9b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0dad0e3609aafb9b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0dad0e3609aafb9b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0dad0e3609aafb9b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0dad0e3609aafb9b)]
    fn reference_0dad0e3609aafb9b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0dad0e3609aafb9b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_26170d01e50b9c4c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_26170D01E50B9C4C,
        GROUP_NAME,
        "count_pcre_iterator_26170d01e50b9c4c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_26170d01e50b9c4c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_26170d01e50b9c4c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_26170d01e50b9c4c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_26170d01e50b9c4c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_26170d01e50b9c4c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_26170d01e50b9c4c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_26170d01e50b9c4c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_26170d01e50b9c4c)]
    #[bench::space_run(args = (8usize), setup = setup_native_26170d01e50b9c4c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_26170d01e50b9c4c)]
    #[bench::alternating(args = (10usize), setup = setup_native_26170d01e50b9c4c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_26170d01e50b9c4c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_26170d01e50b9c4c)]
    fn native_26170d01e50b9c4c(input: support::Input) -> usize {
        let result = native_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_26170d01e50b9c4c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_26170d01e50b9c4c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_26170D01E50B9C4C,
        GROUP_NAME,
        "count_rust_iterator_26170d01e50b9c4c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_26170d01e50b9c4c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_26170d01e50b9c4c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_26170d01e50b9c4c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_26170d01e50b9c4c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_26170d01e50b9c4c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_26170d01e50b9c4c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_26170d01e50b9c4c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_26170d01e50b9c4c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_26170d01e50b9c4c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_26170d01e50b9c4c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_26170d01e50b9c4c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_26170d01e50b9c4c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_26170d01e50b9c4c)]
    fn rust_26170d01e50b9c4c(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_26170d01e50b9c4c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_26170d01e50b9c4c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_26170D01E50B9C4C,
        GROUP_NAME,
        "count_rust_iterator_26170d01e50b9c4c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_26170d01e50b9c4c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_26170d01e50b9c4c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_26170d01e50b9c4c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_26170d01e50b9c4c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_26170d01e50b9c4c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_26170d01e50b9c4c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_26170d01e50b9c4c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_26170d01e50b9c4c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_26170d01e50b9c4c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_26170d01e50b9c4c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_26170d01e50b9c4c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_26170d01e50b9c4c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_26170d01e50b9c4c)]
    fn reference_26170d01e50b9c4c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_26170d01e50b9c4c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_7702c0718729ca05(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_7702C0718729CA05,
        GROUP_NAME,
        "count_pcre_iteratoraggregate_7702c0718729ca05"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_7702c0718729ca05)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_7702c0718729ca05)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_7702c0718729ca05)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_7702c0718729ca05)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_7702c0718729ca05)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_7702c0718729ca05)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_7702c0718729ca05)]
    #[bench::zero_run(args = (7usize), setup = setup_native_7702c0718729ca05)]
    #[bench::space_run(args = (8usize), setup = setup_native_7702c0718729ca05)]
    #[bench::newline_run(args = (9usize), setup = setup_native_7702c0718729ca05)]
    #[bench::alternating(args = (10usize), setup = setup_native_7702c0718729ca05)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_7702c0718729ca05)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_7702c0718729ca05)]
    fn native_7702c0718729ca05(input: support::Input) -> usize {
        let result = native_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_7702c0718729ca05"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7702c0718729ca05(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7702C0718729CA05,
        GROUP_NAME,
        "count_rust_iteratoraggregate_7702c0718729ca05"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7702c0718729ca05)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7702c0718729ca05)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7702c0718729ca05)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7702c0718729ca05)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7702c0718729ca05)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7702c0718729ca05)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7702c0718729ca05)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7702c0718729ca05)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7702c0718729ca05)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7702c0718729ca05)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7702c0718729ca05)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7702c0718729ca05)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7702c0718729ca05)]
    fn rust_7702c0718729ca05(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7702c0718729ca05"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7702c0718729ca05(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7702C0718729CA05,
        GROUP_NAME,
        "count_rust_iteratoraggregate_7702c0718729ca05"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7702c0718729ca05)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7702c0718729ca05)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7702c0718729ca05)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7702c0718729ca05)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7702c0718729ca05)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7702c0718729ca05)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7702c0718729ca05)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7702c0718729ca05)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7702c0718729ca05)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7702c0718729ca05)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7702c0718729ca05)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7702c0718729ca05)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7702c0718729ca05)]
    fn reference_7702c0718729ca05(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7702c0718729ca05"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d613a7e5524c5d8b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D613A7E5524C5D8B,
        GROUP_NAME,
        "count_pcre_a_za_z0_9_d613a7e5524c5d8b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d613a7e5524c5d8b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d613a7e5524c5d8b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d613a7e5524c5d8b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d613a7e5524c5d8b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d613a7e5524c5d8b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d613a7e5524c5d8b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d613a7e5524c5d8b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d613a7e5524c5d8b)]
    #[bench::space_run(args = (8usize), setup = setup_native_d613a7e5524c5d8b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d613a7e5524c5d8b)]
    #[bench::alternating(args = (10usize), setup = setup_native_d613a7e5524c5d8b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d613a7e5524c5d8b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d613a7e5524c5d8b)]
    fn native_d613a7e5524c5d8b(input: support::Input) -> usize {
        let result = native_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d613a7e5524c5d8b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d613a7e5524c5d8b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D613A7E5524C5D8B,
        GROUP_NAME,
        "count_rust_a_za_z0_9_d613a7e5524c5d8b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d613a7e5524c5d8b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d613a7e5524c5d8b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d613a7e5524c5d8b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d613a7e5524c5d8b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d613a7e5524c5d8b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d613a7e5524c5d8b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d613a7e5524c5d8b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d613a7e5524c5d8b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d613a7e5524c5d8b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d613a7e5524c5d8b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d613a7e5524c5d8b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d613a7e5524c5d8b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d613a7e5524c5d8b)]
    fn rust_d613a7e5524c5d8b(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d613a7e5524c5d8b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d613a7e5524c5d8b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D613A7E5524C5D8B,
        GROUP_NAME,
        "count_rust_a_za_z0_9_d613a7e5524c5d8b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d613a7e5524c5d8b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d613a7e5524c5d8b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d613a7e5524c5d8b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d613a7e5524c5d8b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d613a7e5524c5d8b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d613a7e5524c5d8b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d613a7e5524c5d8b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d613a7e5524c5d8b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d613a7e5524c5d8b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d613a7e5524c5d8b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d613a7e5524c5d8b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d613a7e5524c5d8b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d613a7e5524c5d8b)]
    fn reference_d613a7e5524c5d8b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d613a7e5524c5d8b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b5b787f102d8d6ff(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B5B787F102D8D6FF,
        GROUP_NAME,
        "count_rust_function_b5b787f102d8d6ff"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b5b787f102d8d6ff)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b5b787f102d8d6ff)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b5b787f102d8d6ff)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b5b787f102d8d6ff)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b5b787f102d8d6ff)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b5b787f102d8d6ff)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b5b787f102d8d6ff)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b5b787f102d8d6ff)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b5b787f102d8d6ff)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b5b787f102d8d6ff)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b5b787f102d8d6ff)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b5b787f102d8d6ff)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b5b787f102d8d6ff)]
    fn rust_b5b787f102d8d6ff(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b5b787f102d8d6ff"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b5b787f102d8d6ff(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B5B787F102D8D6FF,
        GROUP_NAME,
        "count_rust_function_b5b787f102d8d6ff"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b5b787f102d8d6ff)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b5b787f102d8d6ff)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b5b787f102d8d6ff)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b5b787f102d8d6ff)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b5b787f102d8d6ff)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b5b787f102d8d6ff)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b5b787f102d8d6ff)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b5b787f102d8d6ff)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b5b787f102d8d6ff)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b5b787f102d8d6ff)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b5b787f102d8d6ff)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b5b787f102d8d6ff)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b5b787f102d8d6ff)]
    fn reference_b5b787f102d8d6ff(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b5b787f102d8d6ff"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_cf4a5e45a8b805a4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_CF4A5E45A8B805A4,
        GROUP_NAME,
        "count_rust_lg_0_9_a_cf4a5e45a8b805a4"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_cf4a5e45a8b805a4)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_cf4a5e45a8b805a4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_cf4a5e45a8b805a4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_cf4a5e45a8b805a4)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_cf4a5e45a8b805a4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_cf4a5e45a8b805a4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_cf4a5e45a8b805a4)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_cf4a5e45a8b805a4)]
    #[bench::space_run(args = (8usize), setup = setup_rust_cf4a5e45a8b805a4)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_cf4a5e45a8b805a4)]
    #[bench::alternating(args = (10usize), setup = setup_rust_cf4a5e45a8b805a4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_cf4a5e45a8b805a4)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_cf4a5e45a8b805a4)]
    fn rust_cf4a5e45a8b805a4(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_cf4a5e45a8b805a4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_cf4a5e45a8b805a4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CF4A5E45A8B805A4,
        GROUP_NAME,
        "count_rust_lg_0_9_a_cf4a5e45a8b805a4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_cf4a5e45a8b805a4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_cf4a5e45a8b805a4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_cf4a5e45a8b805a4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_cf4a5e45a8b805a4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_cf4a5e45a8b805a4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_cf4a5e45a8b805a4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_cf4a5e45a8b805a4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_cf4a5e45a8b805a4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_cf4a5e45a8b805a4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_cf4a5e45a8b805a4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_cf4a5e45a8b805a4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_cf4a5e45a8b805a4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_cf4a5e45a8b805a4)]
    fn reference_cf4a5e45a8b805a4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_cf4a5e45a8b805a4"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c0a024f37173ab34(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C0A024F37173AB34,
        GROUP_NAME,
        "count_rust_e_search_c0a024f37173ab34"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c0a024f37173ab34)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c0a024f37173ab34)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c0a024f37173ab34)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c0a024f37173ab34)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c0a024f37173ab34)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c0a024f37173ab34)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c0a024f37173ab34)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c0a024f37173ab34)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c0a024f37173ab34)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c0a024f37173ab34)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c0a024f37173ab34)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c0a024f37173ab34)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c0a024f37173ab34)]
    fn rust_c0a024f37173ab34(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c0a024f37173ab34"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c0a024f37173ab34(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C0A024F37173AB34,
        GROUP_NAME,
        "count_rust_e_search_c0a024f37173ab34"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c0a024f37173ab34)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c0a024f37173ab34)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c0a024f37173ab34)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c0a024f37173ab34)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c0a024f37173ab34)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c0a024f37173ab34)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c0a024f37173ab34)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c0a024f37173ab34)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c0a024f37173ab34)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c0a024f37173ab34)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c0a024f37173ab34)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c0a024f37173ab34)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c0a024f37173ab34)]
    fn reference_c0a024f37173ab34(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c0a024f37173ab34"
        );
        std::hint::black_box(result)
    }
    fn setup_native_48673df783d6be24(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_48673DF783D6BE24,
        GROUP_NAME,
        "count_pcre_a_za_z0_9_48673df783d6be24"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_48673df783d6be24)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_48673df783d6be24)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_48673df783d6be24)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_48673df783d6be24)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_48673df783d6be24)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_48673df783d6be24)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_48673df783d6be24)]
    #[bench::zero_run(args = (7usize), setup = setup_native_48673df783d6be24)]
    #[bench::space_run(args = (8usize), setup = setup_native_48673df783d6be24)]
    #[bench::newline_run(args = (9usize), setup = setup_native_48673df783d6be24)]
    #[bench::alternating(args = (10usize), setup = setup_native_48673df783d6be24)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_48673df783d6be24)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_48673df783d6be24)]
    fn native_48673df783d6be24(input: support::Input) -> usize {
        let result = native_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_48673df783d6be24"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_48673df783d6be24(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_48673DF783D6BE24,
        GROUP_NAME,
        "count_rust_a_za_z0_9_48673df783d6be24"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_48673df783d6be24)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_48673df783d6be24)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_48673df783d6be24)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_48673df783d6be24)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_48673df783d6be24)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_48673df783d6be24)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_48673df783d6be24)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_48673df783d6be24)]
    #[bench::space_run(args = (8usize), setup = setup_rust_48673df783d6be24)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_48673df783d6be24)]
    #[bench::alternating(args = (10usize), setup = setup_rust_48673df783d6be24)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_48673df783d6be24)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_48673df783d6be24)]
    fn rust_48673df783d6be24(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_48673df783d6be24"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_48673df783d6be24(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_48673DF783D6BE24,
        GROUP_NAME,
        "count_rust_a_za_z0_9_48673df783d6be24"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_48673df783d6be24)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_48673df783d6be24)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_48673df783d6be24)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_48673df783d6be24)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_48673df783d6be24)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_48673df783d6be24)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_48673df783d6be24)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_48673df783d6be24)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_48673df783d6be24)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_48673df783d6be24)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_48673df783d6be24)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_48673df783d6be24)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_48673df783d6be24)]
    fn reference_48673df783d6be24(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_48673df783d6be24"
        );
        std::hint::black_box(result)
    }
    fn setup_native_7979d6838d75fc9a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_7979D6838D75FC9A,
        GROUP_NAME,
        "count_pcre_a_a_fa_f0_7979d6838d75fc9a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_7979d6838d75fc9a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_7979d6838d75fc9a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_7979d6838d75fc9a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_7979d6838d75fc9a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_7979d6838d75fc9a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_7979d6838d75fc9a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_7979d6838d75fc9a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_7979d6838d75fc9a)]
    #[bench::space_run(args = (8usize), setup = setup_native_7979d6838d75fc9a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_7979d6838d75fc9a)]
    #[bench::alternating(args = (10usize), setup = setup_native_7979d6838d75fc9a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_7979d6838d75fc9a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_7979d6838d75fc9a)]
    fn native_7979d6838d75fc9a(input: support::Input) -> usize {
        let result = native_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_7979d6838d75fc9a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7979d6838d75fc9a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7979D6838D75FC9A,
        GROUP_NAME,
        "count_rust_a_a_fa_f0_7979d6838d75fc9a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7979d6838d75fc9a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7979d6838d75fc9a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7979d6838d75fc9a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7979d6838d75fc9a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7979d6838d75fc9a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7979d6838d75fc9a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7979d6838d75fc9a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7979d6838d75fc9a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7979d6838d75fc9a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7979d6838d75fc9a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7979d6838d75fc9a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7979d6838d75fc9a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7979d6838d75fc9a)]
    fn rust_7979d6838d75fc9a(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7979d6838d75fc9a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7979d6838d75fc9a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7979D6838D75FC9A,
        GROUP_NAME,
        "count_rust_a_a_fa_f0_7979d6838d75fc9a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7979d6838d75fc9a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7979d6838d75fc9a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7979d6838d75fc9a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7979d6838d75fc9a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7979d6838d75fc9a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7979d6838d75fc9a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7979d6838d75fc9a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7979d6838d75fc9a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7979d6838d75fc9a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7979d6838d75fc9a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7979d6838d75fc9a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7979d6838d75fc9a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7979d6838d75fc9a)]
    fn reference_7979d6838d75fc9a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7979d6838d75fc9a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_8acde3ad083483d5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_8ACDE3AD083483D5,
        GROUP_NAME,
        "count_pcre_done_a_za_z0_8acde3ad083483d5"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_8acde3ad083483d5)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_8acde3ad083483d5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_8acde3ad083483d5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_8acde3ad083483d5)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_8acde3ad083483d5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_8acde3ad083483d5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_8acde3ad083483d5)]
    #[bench::zero_run(args = (7usize), setup = setup_native_8acde3ad083483d5)]
    #[bench::space_run(args = (8usize), setup = setup_native_8acde3ad083483d5)]
    #[bench::newline_run(args = (9usize), setup = setup_native_8acde3ad083483d5)]
    #[bench::alternating(args = (10usize), setup = setup_native_8acde3ad083483d5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_8acde3ad083483d5)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_8acde3ad083483d5)]
    fn native_8acde3ad083483d5(input: support::Input) -> usize {
        let result = native_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_8acde3ad083483d5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8acde3ad083483d5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8ACDE3AD083483D5,
        GROUP_NAME,
        "count_rust_done_a_za_z0_8acde3ad083483d5"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8acde3ad083483d5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8acde3ad083483d5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8acde3ad083483d5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8acde3ad083483d5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8acde3ad083483d5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8acde3ad083483d5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8acde3ad083483d5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8acde3ad083483d5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8acde3ad083483d5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8acde3ad083483d5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8acde3ad083483d5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8acde3ad083483d5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8acde3ad083483d5)]
    fn rust_8acde3ad083483d5(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8acde3ad083483d5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8acde3ad083483d5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8ACDE3AD083483D5,
        GROUP_NAME,
        "count_rust_done_a_za_z0_8acde3ad083483d5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8acde3ad083483d5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8acde3ad083483d5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8acde3ad083483d5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8acde3ad083483d5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8acde3ad083483d5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8acde3ad083483d5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8acde3ad083483d5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8acde3ad083483d5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8acde3ad083483d5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8acde3ad083483d5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8acde3ad083483d5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8acde3ad083483d5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8acde3ad083483d5)]
    fn reference_8acde3ad083483d5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8acde3ad083483d5"
        );
        std::hint::black_box(result)
    }
    fn setup_native_8e8a6b2a3ce80fa7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_8E8A6B2A3CE80FA7,
        GROUP_NAME,
        "count_pcre_sie_a_za_z0_8e8a6b2a3ce80fa7"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_8e8a6b2a3ce80fa7)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_8e8a6b2a3ce80fa7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_8e8a6b2a3ce80fa7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_8e8a6b2a3ce80fa7)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_8e8a6b2a3ce80fa7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_8e8a6b2a3ce80fa7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_8e8a6b2a3ce80fa7)]
    #[bench::zero_run(args = (7usize), setup = setup_native_8e8a6b2a3ce80fa7)]
    #[bench::space_run(args = (8usize), setup = setup_native_8e8a6b2a3ce80fa7)]
    #[bench::newline_run(args = (9usize), setup = setup_native_8e8a6b2a3ce80fa7)]
    #[bench::alternating(args = (10usize), setup = setup_native_8e8a6b2a3ce80fa7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_8e8a6b2a3ce80fa7)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_8e8a6b2a3ce80fa7)]
    fn native_8e8a6b2a3ce80fa7(input: support::Input) -> usize {
        let result = native_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_8e8a6b2a3ce80fa7"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8e8a6b2a3ce80fa7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8E8A6B2A3CE80FA7,
        GROUP_NAME,
        "count_rust_sie_a_za_z0_8e8a6b2a3ce80fa7"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8e8a6b2a3ce80fa7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8e8a6b2a3ce80fa7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8e8a6b2a3ce80fa7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8e8a6b2a3ce80fa7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8e8a6b2a3ce80fa7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8e8a6b2a3ce80fa7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8e8a6b2a3ce80fa7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8e8a6b2a3ce80fa7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8e8a6b2a3ce80fa7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8e8a6b2a3ce80fa7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8e8a6b2a3ce80fa7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8e8a6b2a3ce80fa7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8e8a6b2a3ce80fa7)]
    fn rust_8e8a6b2a3ce80fa7(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8e8a6b2a3ce80fa7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8e8a6b2a3ce80fa7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8E8A6B2A3CE80FA7,
        GROUP_NAME,
        "count_rust_sie_a_za_z0_8e8a6b2a3ce80fa7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8e8a6b2a3ce80fa7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8e8a6b2a3ce80fa7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8e8a6b2a3ce80fa7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8e8a6b2a3ce80fa7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8e8a6b2a3ce80fa7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8e8a6b2a3ce80fa7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8e8a6b2a3ce80fa7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8e8a6b2a3ce80fa7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8e8a6b2a3ce80fa7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8e8a6b2a3ce80fa7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8e8a6b2a3ce80fa7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8e8a6b2a3ce80fa7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8e8a6b2a3ce80fa7)]
    fn reference_8e8a6b2a3ce80fa7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8e8a6b2a3ce80fa7"
        );
        std::hint::black_box(result)
    }
    fn setup_native_bd2d9abcc214efa7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_BD2D9ABCC214EFA7,
        GROUP_NAME,
        "count_pcre_send_auth_a_z_bd2d9abcc214efa7"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_bd2d9abcc214efa7)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_bd2d9abcc214efa7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_bd2d9abcc214efa7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_bd2d9abcc214efa7)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_bd2d9abcc214efa7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_bd2d9abcc214efa7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_bd2d9abcc214efa7)]
    #[bench::zero_run(args = (7usize), setup = setup_native_bd2d9abcc214efa7)]
    #[bench::space_run(args = (8usize), setup = setup_native_bd2d9abcc214efa7)]
    #[bench::newline_run(args = (9usize), setup = setup_native_bd2d9abcc214efa7)]
    #[bench::alternating(args = (10usize), setup = setup_native_bd2d9abcc214efa7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_bd2d9abcc214efa7)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_bd2d9abcc214efa7)]
    fn native_bd2d9abcc214efa7(input: support::Input) -> usize {
        let result = native_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_bd2d9abcc214efa7"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_bd2d9abcc214efa7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_BD2D9ABCC214EFA7,
        GROUP_NAME,
        "count_rust_send_auth_a_z_bd2d9abcc214efa7"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_bd2d9abcc214efa7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_bd2d9abcc214efa7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_bd2d9abcc214efa7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_bd2d9abcc214efa7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_bd2d9abcc214efa7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_bd2d9abcc214efa7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_bd2d9abcc214efa7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_bd2d9abcc214efa7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_bd2d9abcc214efa7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_bd2d9abcc214efa7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_bd2d9abcc214efa7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_bd2d9abcc214efa7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_bd2d9abcc214efa7)]
    fn rust_bd2d9abcc214efa7(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_bd2d9abcc214efa7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_bd2d9abcc214efa7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BD2D9ABCC214EFA7,
        GROUP_NAME,
        "count_rust_send_auth_a_z_bd2d9abcc214efa7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_bd2d9abcc214efa7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_bd2d9abcc214efa7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_bd2d9abcc214efa7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_bd2d9abcc214efa7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_bd2d9abcc214efa7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_bd2d9abcc214efa7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_bd2d9abcc214efa7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_bd2d9abcc214efa7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_bd2d9abcc214efa7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_bd2d9abcc214efa7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_bd2d9abcc214efa7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_bd2d9abcc214efa7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_bd2d9abcc214efa7)]
    fn reference_bd2d9abcc214efa7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_bd2d9abcc214efa7"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f12e38f61fff9265(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F12E38F61FFF9265,
        GROUP_NAME,
        "count_pcre_en_a_z_f12e38f61fff9265"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f12e38f61fff9265)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f12e38f61fff9265)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f12e38f61fff9265)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f12e38f61fff9265)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f12e38f61fff9265)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f12e38f61fff9265)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f12e38f61fff9265)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f12e38f61fff9265)]
    #[bench::space_run(args = (8usize), setup = setup_native_f12e38f61fff9265)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f12e38f61fff9265)]
    #[bench::alternating(args = (10usize), setup = setup_native_f12e38f61fff9265)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f12e38f61fff9265)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f12e38f61fff9265)]
    fn native_f12e38f61fff9265(input: support::Input) -> usize {
        let result = native_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f12e38f61fff9265"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f12e38f61fff9265(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F12E38F61FFF9265,
        GROUP_NAME,
        "count_rust_en_a_z_f12e38f61fff9265"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f12e38f61fff9265)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f12e38f61fff9265)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f12e38f61fff9265)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f12e38f61fff9265)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f12e38f61fff9265)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f12e38f61fff9265)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f12e38f61fff9265)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f12e38f61fff9265)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f12e38f61fff9265)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f12e38f61fff9265)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f12e38f61fff9265)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f12e38f61fff9265)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f12e38f61fff9265)]
    fn rust_f12e38f61fff9265(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f12e38f61fff9265"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f12e38f61fff9265(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F12E38F61FFF9265,
        GROUP_NAME,
        "count_rust_en_a_z_f12e38f61fff9265"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f12e38f61fff9265)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f12e38f61fff9265)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f12e38f61fff9265)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f12e38f61fff9265)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f12e38f61fff9265)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f12e38f61fff9265)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f12e38f61fff9265)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f12e38f61fff9265)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f12e38f61fff9265)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f12e38f61fff9265)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f12e38f61fff9265)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f12e38f61fff9265)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f12e38f61fff9265)]
    fn reference_f12e38f61fff9265(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f12e38f61fff9265"
        );
        std::hint::black_box(result)
    }
    fn setup_native_58cf92587e215921(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_58CF92587E215921,
        GROUP_NAME,
        "count_pcre_search_a_za_z0_58cf92587e215921"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_58cf92587e215921)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_58cf92587e215921)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_58cf92587e215921)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_58cf92587e215921)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_58cf92587e215921)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_58cf92587e215921)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_58cf92587e215921)]
    #[bench::zero_run(args = (7usize), setup = setup_native_58cf92587e215921)]
    #[bench::space_run(args = (8usize), setup = setup_native_58cf92587e215921)]
    #[bench::newline_run(args = (9usize), setup = setup_native_58cf92587e215921)]
    #[bench::alternating(args = (10usize), setup = setup_native_58cf92587e215921)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_58cf92587e215921)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_58cf92587e215921)]
    fn native_58cf92587e215921(input: support::Input) -> usize {
        let result = native_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_58cf92587e215921"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_58cf92587e215921(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_58CF92587E215921,
        GROUP_NAME,
        "count_rust_search_a_za_z0_58cf92587e215921"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_58cf92587e215921)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_58cf92587e215921)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_58cf92587e215921)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_58cf92587e215921)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_58cf92587e215921)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_58cf92587e215921)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_58cf92587e215921)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_58cf92587e215921)]
    #[bench::space_run(args = (8usize), setup = setup_rust_58cf92587e215921)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_58cf92587e215921)]
    #[bench::alternating(args = (10usize), setup = setup_rust_58cf92587e215921)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_58cf92587e215921)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_58cf92587e215921)]
    fn rust_58cf92587e215921(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_58cf92587e215921"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_58cf92587e215921(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_58CF92587E215921,
        GROUP_NAME,
        "count_rust_search_a_za_z0_58cf92587e215921"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_58cf92587e215921)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_58cf92587e215921)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_58cf92587e215921)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_58cf92587e215921)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_58cf92587e215921)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_58cf92587e215921)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_58cf92587e215921)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_58cf92587e215921)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_58cf92587e215921)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_58cf92587e215921)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_58cf92587e215921)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_58cf92587e215921)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_58cf92587e215921)]
    fn reference_58cf92587e215921(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_58cf92587e215921"
        );
        std::hint::black_box(result)
    }
    fn setup_native_75de532369dee28b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_75DE532369DEE28B,
        GROUP_NAME,
        "count_pcre_last_0_9_75de532369dee28b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_75de532369dee28b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_75de532369dee28b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_75de532369dee28b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_75de532369dee28b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_75de532369dee28b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_75de532369dee28b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_75de532369dee28b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_75de532369dee28b)]
    #[bench::space_run(args = (8usize), setup = setup_native_75de532369dee28b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_75de532369dee28b)]
    #[bench::alternating(args = (10usize), setup = setup_native_75de532369dee28b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_75de532369dee28b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_75de532369dee28b)]
    fn native_75de532369dee28b(input: support::Input) -> usize {
        let result = native_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_75de532369dee28b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_75de532369dee28b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_75DE532369DEE28B,
        GROUP_NAME,
        "count_rust_last_0_9_75de532369dee28b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_75de532369dee28b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_75de532369dee28b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_75de532369dee28b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_75de532369dee28b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_75de532369dee28b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_75de532369dee28b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_75de532369dee28b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_75de532369dee28b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_75de532369dee28b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_75de532369dee28b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_75de532369dee28b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_75de532369dee28b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_75de532369dee28b)]
    fn rust_75de532369dee28b(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_75de532369dee28b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_75de532369dee28b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_75DE532369DEE28B,
        GROUP_NAME,
        "count_rust_last_0_9_75de532369dee28b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_75de532369dee28b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_75de532369dee28b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_75de532369dee28b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_75de532369dee28b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_75de532369dee28b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_75de532369dee28b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_75de532369dee28b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_75de532369dee28b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_75de532369dee28b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_75de532369dee28b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_75de532369dee28b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_75de532369dee28b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_75de532369dee28b)]
    fn reference_75de532369dee28b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_75de532369dee28b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b9722f62c619c4f2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B9722F62C619C4F2,
        GROUP_NAME,
        "count_pcre_headertable_a_z_b9722f62c619c4f2"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b9722f62c619c4f2)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b9722f62c619c4f2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b9722f62c619c4f2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b9722f62c619c4f2)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b9722f62c619c4f2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b9722f62c619c4f2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b9722f62c619c4f2)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b9722f62c619c4f2)]
    #[bench::space_run(args = (8usize), setup = setup_native_b9722f62c619c4f2)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b9722f62c619c4f2)]
    #[bench::alternating(args = (10usize), setup = setup_native_b9722f62c619c4f2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b9722f62c619c4f2)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b9722f62c619c4f2)]
    fn native_b9722f62c619c4f2(input: support::Input) -> usize {
        let result = native_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b9722f62c619c4f2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b9722f62c619c4f2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B9722F62C619C4F2,
        GROUP_NAME,
        "count_rust_headertable_a_z_b9722f62c619c4f2"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b9722f62c619c4f2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b9722f62c619c4f2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b9722f62c619c4f2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b9722f62c619c4f2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b9722f62c619c4f2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b9722f62c619c4f2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b9722f62c619c4f2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b9722f62c619c4f2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b9722f62c619c4f2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b9722f62c619c4f2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b9722f62c619c4f2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b9722f62c619c4f2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b9722f62c619c4f2)]
    fn rust_b9722f62c619c4f2(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b9722f62c619c4f2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b9722f62c619c4f2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B9722F62C619C4F2,
        GROUP_NAME,
        "count_rust_headertable_a_z_b9722f62c619c4f2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b9722f62c619c4f2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b9722f62c619c4f2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b9722f62c619c4f2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b9722f62c619c4f2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b9722f62c619c4f2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b9722f62c619c4f2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b9722f62c619c4f2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b9722f62c619c4f2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b9722f62c619c4f2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b9722f62c619c4f2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b9722f62c619c4f2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b9722f62c619c4f2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b9722f62c619c4f2)]
    fn reference_b9722f62c619c4f2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b9722f62c619c4f2"
        );
        std::hint::black_box(result)
    }
    fn setup_native_cf223bba8d296e1f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_CF223BBA8D296E1F,
        GROUP_NAME,
        "count_pcre_editlast_0_9_cf223bba8d296e1f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_cf223bba8d296e1f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_cf223bba8d296e1f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_cf223bba8d296e1f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_cf223bba8d296e1f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_cf223bba8d296e1f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_cf223bba8d296e1f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_cf223bba8d296e1f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_cf223bba8d296e1f)]
    #[bench::space_run(args = (8usize), setup = setup_native_cf223bba8d296e1f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_cf223bba8d296e1f)]
    #[bench::alternating(args = (10usize), setup = setup_native_cf223bba8d296e1f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_cf223bba8d296e1f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_cf223bba8d296e1f)]
    fn native_cf223bba8d296e1f(input: support::Input) -> usize {
        let result = native_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_cf223bba8d296e1f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_cf223bba8d296e1f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_CF223BBA8D296E1F,
        GROUP_NAME,
        "count_rust_editlast_0_9_cf223bba8d296e1f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_cf223bba8d296e1f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_cf223bba8d296e1f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_cf223bba8d296e1f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_cf223bba8d296e1f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_cf223bba8d296e1f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_cf223bba8d296e1f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_cf223bba8d296e1f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_cf223bba8d296e1f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_cf223bba8d296e1f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_cf223bba8d296e1f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_cf223bba8d296e1f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_cf223bba8d296e1f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_cf223bba8d296e1f)]
    fn rust_cf223bba8d296e1f(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_cf223bba8d296e1f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_cf223bba8d296e1f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CF223BBA8D296E1F,
        GROUP_NAME,
        "count_rust_editlast_0_9_cf223bba8d296e1f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_cf223bba8d296e1f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_cf223bba8d296e1f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_cf223bba8d296e1f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_cf223bba8d296e1f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_cf223bba8d296e1f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_cf223bba8d296e1f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_cf223bba8d296e1f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_cf223bba8d296e1f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_cf223bba8d296e1f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_cf223bba8d296e1f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_cf223bba8d296e1f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_cf223bba8d296e1f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_cf223bba8d296e1f)]
    fn reference_cf223bba8d296e1f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_cf223bba8d296e1f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_fe8a6f9eb01bd934(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_FE8A6F9EB01BD934,
        GROUP_NAME,
        "count_rust_alocale_a_za_z0_fe8a6f9eb01bd934"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_fe8a6f9eb01bd934)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_fe8a6f9eb01bd934)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_fe8a6f9eb01bd934)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_fe8a6f9eb01bd934)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_fe8a6f9eb01bd934)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_fe8a6f9eb01bd934)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_fe8a6f9eb01bd934)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_fe8a6f9eb01bd934)]
    #[bench::space_run(args = (8usize), setup = setup_rust_fe8a6f9eb01bd934)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_fe8a6f9eb01bd934)]
    #[bench::alternating(args = (10usize), setup = setup_rust_fe8a6f9eb01bd934)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_fe8a6f9eb01bd934)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_fe8a6f9eb01bd934)]
    fn rust_fe8a6f9eb01bd934(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_fe8a6f9eb01bd934"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_fe8a6f9eb01bd934(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FE8A6F9EB01BD934,
        GROUP_NAME,
        "count_rust_alocale_a_za_z0_fe8a6f9eb01bd934"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_fe8a6f9eb01bd934)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_fe8a6f9eb01bd934)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_fe8a6f9eb01bd934)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_fe8a6f9eb01bd934)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_fe8a6f9eb01bd934)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_fe8a6f9eb01bd934)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_fe8a6f9eb01bd934)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_fe8a6f9eb01bd934)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_fe8a6f9eb01bd934)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_fe8a6f9eb01bd934)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_fe8a6f9eb01bd934)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_fe8a6f9eb01bd934)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_fe8a6f9eb01bd934)]
    fn reference_fe8a6f9eb01bd934(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_fe8a6f9eb01bd934"
        );
        std::hint::black_box(result)
    }
    fn setup_native_0e92cd17e1772bdb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_0E92CD17E1772BDB, GROUP_NAME, "count_pcre_0_9_0e92cd17e1772bdb")]
    #[bench::empty(args = (0usize), setup = setup_native_0e92cd17e1772bdb)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_0e92cd17e1772bdb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_0e92cd17e1772bdb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_0e92cd17e1772bdb)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_0e92cd17e1772bdb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_0e92cd17e1772bdb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_0e92cd17e1772bdb)]
    #[bench::zero_run(args = (7usize), setup = setup_native_0e92cd17e1772bdb)]
    #[bench::space_run(args = (8usize), setup = setup_native_0e92cd17e1772bdb)]
    #[bench::newline_run(args = (9usize), setup = setup_native_0e92cd17e1772bdb)]
    #[bench::alternating(args = (10usize), setup = setup_native_0e92cd17e1772bdb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_0e92cd17e1772bdb)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_0e92cd17e1772bdb)]
    fn native_0e92cd17e1772bdb(input: support::Input) -> usize {
        let result = native_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_0e92cd17e1772bdb"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0e92cd17e1772bdb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_0E92CD17E1772BDB, GROUP_NAME, "count_rust_0_9_0e92cd17e1772bdb")]
    #[bench::empty(args = (0usize), setup = setup_rust_0e92cd17e1772bdb)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0e92cd17e1772bdb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0e92cd17e1772bdb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0e92cd17e1772bdb)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0e92cd17e1772bdb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0e92cd17e1772bdb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0e92cd17e1772bdb)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0e92cd17e1772bdb)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0e92cd17e1772bdb)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0e92cd17e1772bdb)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0e92cd17e1772bdb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0e92cd17e1772bdb)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0e92cd17e1772bdb)]
    fn rust_0e92cd17e1772bdb(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0e92cd17e1772bdb"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0e92cd17e1772bdb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0E92CD17E1772BDB,
        GROUP_NAME,
        "count_rust_0_9_0e92cd17e1772bdb"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0e92cd17e1772bdb)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0e92cd17e1772bdb)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0e92cd17e1772bdb)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0e92cd17e1772bdb)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0e92cd17e1772bdb)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0e92cd17e1772bdb)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0e92cd17e1772bdb)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0e92cd17e1772bdb)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0e92cd17e1772bdb)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0e92cd17e1772bdb)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0e92cd17e1772bdb)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0e92cd17e1772bdb)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0e92cd17e1772bdb)]
    fn reference_0e92cd17e1772bdb(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0e92cd17e1772bdb"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ed0caada60bc93b1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_ED0CAADA60BC93B1,
        GROUP_NAME,
        "count_rust_0_9_fetch_ed0caada60bc93b1"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ed0caada60bc93b1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ed0caada60bc93b1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ed0caada60bc93b1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ed0caada60bc93b1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ed0caada60bc93b1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ed0caada60bc93b1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ed0caada60bc93b1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ed0caada60bc93b1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ed0caada60bc93b1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ed0caada60bc93b1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ed0caada60bc93b1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ed0caada60bc93b1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ed0caada60bc93b1)]
    fn rust_ed0caada60bc93b1(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ed0caada60bc93b1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ed0caada60bc93b1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_ED0CAADA60BC93B1,
        GROUP_NAME,
        "count_rust_0_9_fetch_ed0caada60bc93b1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ed0caada60bc93b1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ed0caada60bc93b1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ed0caada60bc93b1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ed0caada60bc93b1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ed0caada60bc93b1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ed0caada60bc93b1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ed0caada60bc93b1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ed0caada60bc93b1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ed0caada60bc93b1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ed0caada60bc93b1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ed0caada60bc93b1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ed0caada60bc93b1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ed0caada60bc93b1)]
    fn reference_ed0caada60bc93b1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ed0caada60bc93b1"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ed6d7d8f8c6b21f2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_ED6D7D8F8C6B21F2, GROUP_NAME, "count_rust_a_z_ed6d7d8f8c6b21f2")]
    #[bench::empty(args = (0usize), setup = setup_rust_ed6d7d8f8c6b21f2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ed6d7d8f8c6b21f2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ed6d7d8f8c6b21f2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ed6d7d8f8c6b21f2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ed6d7d8f8c6b21f2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ed6d7d8f8c6b21f2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ed6d7d8f8c6b21f2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ed6d7d8f8c6b21f2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ed6d7d8f8c6b21f2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ed6d7d8f8c6b21f2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ed6d7d8f8c6b21f2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ed6d7d8f8c6b21f2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ed6d7d8f8c6b21f2)]
    fn rust_ed6d7d8f8c6b21f2(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ed6d7d8f8c6b21f2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ed6d7d8f8c6b21f2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_ED6D7D8F8C6B21F2,
        GROUP_NAME,
        "count_rust_a_z_ed6d7d8f8c6b21f2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ed6d7d8f8c6b21f2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ed6d7d8f8c6b21f2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ed6d7d8f8c6b21f2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ed6d7d8f8c6b21f2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ed6d7d8f8c6b21f2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ed6d7d8f8c6b21f2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ed6d7d8f8c6b21f2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ed6d7d8f8c6b21f2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ed6d7d8f8c6b21f2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ed6d7d8f8c6b21f2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ed6d7d8f8c6b21f2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ed6d7d8f8c6b21f2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ed6d7d8f8c6b21f2)]
    fn reference_ed6d7d8f8c6b21f2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ed6d7d8f8c6b21f2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_fd21a7a9bb3fb646(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_FD21A7A9BB3FB646, GROUP_NAME, "count_rust_a_z_fd21a7a9bb3fb646")]
    #[bench::empty(args = (0usize), setup = setup_rust_fd21a7a9bb3fb646)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_fd21a7a9bb3fb646)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_fd21a7a9bb3fb646)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_fd21a7a9bb3fb646)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_fd21a7a9bb3fb646)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_fd21a7a9bb3fb646)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_fd21a7a9bb3fb646)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_fd21a7a9bb3fb646)]
    #[bench::space_run(args = (8usize), setup = setup_rust_fd21a7a9bb3fb646)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_fd21a7a9bb3fb646)]
    #[bench::alternating(args = (10usize), setup = setup_rust_fd21a7a9bb3fb646)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_fd21a7a9bb3fb646)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_fd21a7a9bb3fb646)]
    fn rust_fd21a7a9bb3fb646(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_fd21a7a9bb3fb646"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_fd21a7a9bb3fb646(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FD21A7A9BB3FB646,
        GROUP_NAME,
        "count_rust_a_z_fd21a7a9bb3fb646"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_fd21a7a9bb3fb646)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_fd21a7a9bb3fb646)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_fd21a7a9bb3fb646)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_fd21a7a9bb3fb646)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_fd21a7a9bb3fb646)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_fd21a7a9bb3fb646)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_fd21a7a9bb3fb646)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_fd21a7a9bb3fb646)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_fd21a7a9bb3fb646)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_fd21a7a9bb3fb646)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_fd21a7a9bb3fb646)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_fd21a7a9bb3fb646)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_fd21a7a9bb3fb646)]
    fn reference_fd21a7a9bb3fb646(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_fd21a7a9bb3fb646"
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
                criterion::BenchmarkId::new(NATIVE_F291E4850A5517C7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f291e4850a5517c7(regime);
                    bencher.iter(|| native_f291e4850a5517c7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F291E4850A5517C7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f291e4850a5517c7(regime);
                    bencher.iter(|| rust_f291e4850a5517c7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F291E4850A5517C7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f291e4850a5517c7(regime);
                    bencher.iter(|| reference_f291e4850a5517c7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B39756F3313B8720.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b39756f3313b8720(regime);
                    bencher.iter(|| native_b39756f3313b8720(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B39756F3313B8720.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b39756f3313b8720(regime);
                    bencher.iter(|| rust_b39756f3313b8720(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B39756F3313B8720.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b39756f3313b8720(regime);
                    bencher.iter(|| reference_b39756f3313b8720(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_85F7E0AE9B80282E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_85f7e0ae9b80282e(regime);
                    bencher.iter(|| native_85f7e0ae9b80282e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_85F7E0AE9B80282E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_85f7e0ae9b80282e(regime);
                    bencher.iter(|| rust_85f7e0ae9b80282e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_85F7E0AE9B80282E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_85f7e0ae9b80282e(regime);
                    bencher.iter(|| reference_85f7e0ae9b80282e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CDD5AE2458123B7E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_cdd5ae2458123b7e(regime);
                    bencher.iter(|| rust_cdd5ae2458123b7e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CDD5AE2458123B7E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_cdd5ae2458123b7e(regime);
                    bencher.iter(|| reference_cdd5ae2458123b7e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_AB6793D6179517CA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ab6793d6179517ca(regime);
                    bencher.iter(|| native_ab6793d6179517ca(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_AB6793D6179517CA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ab6793d6179517ca(regime);
                    bencher.iter(|| rust_ab6793d6179517ca(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_AB6793D6179517CA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ab6793d6179517ca(regime);
                    bencher.iter(|| reference_ab6793d6179517ca(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D986CFDD5EA701B8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d986cfdd5ea701b8(regime);
                    bencher.iter(|| native_d986cfdd5ea701b8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D986CFDD5EA701B8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d986cfdd5ea701b8(regime);
                    bencher.iter(|| rust_d986cfdd5ea701b8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D986CFDD5EA701B8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d986cfdd5ea701b8(regime);
                    bencher.iter(|| reference_d986cfdd5ea701b8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_7260413829285D71.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_7260413829285d71(regime);
                    bencher.iter(|| native_7260413829285d71(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7260413829285D71.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7260413829285d71(regime);
                    bencher.iter(|| rust_7260413829285d71(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7260413829285D71.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7260413829285d71(regime);
                    bencher.iter(|| reference_7260413829285d71(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B5F739365279B86B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b5f739365279b86b(regime);
                    bencher.iter(|| native_b5f739365279b86b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B5F739365279B86B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b5f739365279b86b(regime);
                    bencher.iter(|| rust_b5f739365279b86b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B5F739365279B86B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b5f739365279b86b(regime);
                    bencher.iter(|| reference_b5f739365279b86b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_56458BED68F69299.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_56458bed68f69299(regime);
                    bencher.iter(|| rust_56458bed68f69299(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_56458BED68F69299.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_56458bed68f69299(regime);
                    bencher.iter(|| reference_56458bed68f69299(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B43613DDB9B2CDA6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b43613ddb9b2cda6(regime);
                    bencher.iter(|| native_b43613ddb9b2cda6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B43613DDB9B2CDA6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b43613ddb9b2cda6(regime);
                    bencher.iter(|| rust_b43613ddb9b2cda6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B43613DDB9B2CDA6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b43613ddb9b2cda6(regime);
                    bencher.iter(|| reference_b43613ddb9b2cda6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_0DAD0E3609AAFB9B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_0dad0e3609aafb9b(regime);
                    bencher.iter(|| native_0dad0e3609aafb9b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0DAD0E3609AAFB9B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0dad0e3609aafb9b(regime);
                    bencher.iter(|| rust_0dad0e3609aafb9b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0DAD0E3609AAFB9B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0dad0e3609aafb9b(regime);
                    bencher.iter(|| reference_0dad0e3609aafb9b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_26170D01E50B9C4C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_26170d01e50b9c4c(regime);
                    bencher.iter(|| native_26170d01e50b9c4c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_26170D01E50B9C4C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_26170d01e50b9c4c(regime);
                    bencher.iter(|| rust_26170d01e50b9c4c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_26170D01E50B9C4C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_26170d01e50b9c4c(regime);
                    bencher.iter(|| reference_26170d01e50b9c4c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_7702C0718729CA05.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_7702c0718729ca05(regime);
                    bencher.iter(|| native_7702c0718729ca05(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7702C0718729CA05.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7702c0718729ca05(regime);
                    bencher.iter(|| rust_7702c0718729ca05(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7702C0718729CA05.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7702c0718729ca05(regime);
                    bencher.iter(|| reference_7702c0718729ca05(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D613A7E5524C5D8B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d613a7e5524c5d8b(regime);
                    bencher.iter(|| native_d613a7e5524c5d8b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D613A7E5524C5D8B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d613a7e5524c5d8b(regime);
                    bencher.iter(|| rust_d613a7e5524c5d8b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D613A7E5524C5D8B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d613a7e5524c5d8b(regime);
                    bencher.iter(|| reference_d613a7e5524c5d8b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B5B787F102D8D6FF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b5b787f102d8d6ff(regime);
                    bencher.iter(|| rust_b5b787f102d8d6ff(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B5B787F102D8D6FF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b5b787f102d8d6ff(regime);
                    bencher.iter(|| reference_b5b787f102d8d6ff(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CF4A5E45A8B805A4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_cf4a5e45a8b805a4(regime);
                    bencher.iter(|| rust_cf4a5e45a8b805a4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CF4A5E45A8B805A4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_cf4a5e45a8b805a4(regime);
                    bencher.iter(|| reference_cf4a5e45a8b805a4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C0A024F37173AB34.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c0a024f37173ab34(regime);
                    bencher.iter(|| rust_c0a024f37173ab34(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C0A024F37173AB34.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c0a024f37173ab34(regime);
                    bencher.iter(|| reference_c0a024f37173ab34(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_48673DF783D6BE24.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_48673df783d6be24(regime);
                    bencher.iter(|| native_48673df783d6be24(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_48673DF783D6BE24.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_48673df783d6be24(regime);
                    bencher.iter(|| rust_48673df783d6be24(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_48673DF783D6BE24.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_48673df783d6be24(regime);
                    bencher.iter(|| reference_48673df783d6be24(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_7979D6838D75FC9A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_7979d6838d75fc9a(regime);
                    bencher.iter(|| native_7979d6838d75fc9a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7979D6838D75FC9A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7979d6838d75fc9a(regime);
                    bencher.iter(|| rust_7979d6838d75fc9a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7979D6838D75FC9A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7979d6838d75fc9a(regime);
                    bencher.iter(|| reference_7979d6838d75fc9a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_8ACDE3AD083483D5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_8acde3ad083483d5(regime);
                    bencher.iter(|| native_8acde3ad083483d5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8ACDE3AD083483D5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8acde3ad083483d5(regime);
                    bencher.iter(|| rust_8acde3ad083483d5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8ACDE3AD083483D5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8acde3ad083483d5(regime);
                    bencher.iter(|| reference_8acde3ad083483d5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_8E8A6B2A3CE80FA7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_8e8a6b2a3ce80fa7(regime);
                    bencher.iter(|| native_8e8a6b2a3ce80fa7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8E8A6B2A3CE80FA7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8e8a6b2a3ce80fa7(regime);
                    bencher.iter(|| rust_8e8a6b2a3ce80fa7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8E8A6B2A3CE80FA7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8e8a6b2a3ce80fa7(regime);
                    bencher.iter(|| reference_8e8a6b2a3ce80fa7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_BD2D9ABCC214EFA7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_bd2d9abcc214efa7(regime);
                    bencher.iter(|| native_bd2d9abcc214efa7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BD2D9ABCC214EFA7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_bd2d9abcc214efa7(regime);
                    bencher.iter(|| rust_bd2d9abcc214efa7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BD2D9ABCC214EFA7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_bd2d9abcc214efa7(regime);
                    bencher.iter(|| reference_bd2d9abcc214efa7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F12E38F61FFF9265.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f12e38f61fff9265(regime);
                    bencher.iter(|| native_f12e38f61fff9265(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F12E38F61FFF9265.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f12e38f61fff9265(regime);
                    bencher.iter(|| rust_f12e38f61fff9265(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F12E38F61FFF9265.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f12e38f61fff9265(regime);
                    bencher.iter(|| reference_f12e38f61fff9265(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_58CF92587E215921.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_58cf92587e215921(regime);
                    bencher.iter(|| native_58cf92587e215921(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_58CF92587E215921.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_58cf92587e215921(regime);
                    bencher.iter(|| rust_58cf92587e215921(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_58CF92587E215921.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_58cf92587e215921(regime);
                    bencher.iter(|| reference_58cf92587e215921(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_75DE532369DEE28B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_75de532369dee28b(regime);
                    bencher.iter(|| native_75de532369dee28b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_75DE532369DEE28B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_75de532369dee28b(regime);
                    bencher.iter(|| rust_75de532369dee28b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_75DE532369DEE28B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_75de532369dee28b(regime);
                    bencher.iter(|| reference_75de532369dee28b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B9722F62C619C4F2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b9722f62c619c4f2(regime);
                    bencher.iter(|| native_b9722f62c619c4f2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B9722F62C619C4F2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b9722f62c619c4f2(regime);
                    bencher.iter(|| rust_b9722f62c619c4f2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B9722F62C619C4F2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b9722f62c619c4f2(regime);
                    bencher.iter(|| reference_b9722f62c619c4f2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_CF223BBA8D296E1F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_cf223bba8d296e1f(regime);
                    bencher.iter(|| native_cf223bba8d296e1f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CF223BBA8D296E1F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_cf223bba8d296e1f(regime);
                    bencher.iter(|| rust_cf223bba8d296e1f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CF223BBA8D296E1F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_cf223bba8d296e1f(regime);
                    bencher.iter(|| reference_cf223bba8d296e1f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FE8A6F9EB01BD934.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_fe8a6f9eb01bd934(regime);
                    bencher.iter(|| rust_fe8a6f9eb01bd934(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FE8A6F9EB01BD934.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_fe8a6f9eb01bd934(regime);
                    bencher.iter(|| reference_fe8a6f9eb01bd934(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_0E92CD17E1772BDB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_0e92cd17e1772bdb(regime);
                    bencher.iter(|| native_0e92cd17e1772bdb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0E92CD17E1772BDB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0e92cd17e1772bdb(regime);
                    bencher.iter(|| rust_0e92cd17e1772bdb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0E92CD17E1772BDB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0e92cd17e1772bdb(regime);
                    bencher.iter(|| reference_0e92cd17e1772bdb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_ED0CAADA60BC93B1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ed0caada60bc93b1(regime);
                    bencher.iter(|| rust_ed0caada60bc93b1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_ED0CAADA60BC93B1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ed0caada60bc93b1(regime);
                    bencher.iter(|| reference_ed0caada60bc93b1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_ED6D7D8F8C6B21F2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ed6d7d8f8c6b21f2(regime);
                    bencher.iter(|| rust_ed6d7d8f8c6b21f2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_ED6D7D8F8C6B21F2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ed6d7d8f8c6b21f2(regime);
                    bencher.iter(|| reference_ed6d7d8f8c6b21f2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FD21A7A9BB3FB646.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_fd21a7a9bb3fb646(regime);
                    bencher.iter(|| rust_fd21a7a9bb3fb646(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FD21A7A9BB3FB646.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_fd21a7a9bb3fb646(regime);
                    bencher.iter(|| reference_fd21a7a9bb3fb646(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_F291E4850A5517C7 , RUST_F291E4850A5517C7 , REFERENCE_F291E4850A5517C7 , NATIVE_B39756F3313B8720 , RUST_B39756F3313B8720 , REFERENCE_B39756F3313B8720 , NATIVE_85F7E0AE9B80282E , RUST_85F7E0AE9B80282E , REFERENCE_85F7E0AE9B80282E , RUST_CDD5AE2458123B7E , REFERENCE_CDD5AE2458123B7E , NATIVE_AB6793D6179517CA , RUST_AB6793D6179517CA , REFERENCE_AB6793D6179517CA , NATIVE_D986CFDD5EA701B8 , RUST_D986CFDD5EA701B8 , REFERENCE_D986CFDD5EA701B8 , NATIVE_7260413829285D71 , RUST_7260413829285D71 , REFERENCE_7260413829285D71 , NATIVE_B5F739365279B86B , RUST_B5F739365279B86B , REFERENCE_B5F739365279B86B , RUST_56458BED68F69299 , REFERENCE_56458BED68F69299 , NATIVE_B43613DDB9B2CDA6 , RUST_B43613DDB9B2CDA6 , REFERENCE_B43613DDB9B2CDA6 , NATIVE_0DAD0E3609AAFB9B , RUST_0DAD0E3609AAFB9B , REFERENCE_0DAD0E3609AAFB9B , NATIVE_26170D01E50B9C4C , RUST_26170D01E50B9C4C , REFERENCE_26170D01E50B9C4C , NATIVE_7702C0718729CA05 , RUST_7702C0718729CA05 , REFERENCE_7702C0718729CA05 , NATIVE_D613A7E5524C5D8B , RUST_D613A7E5524C5D8B , REFERENCE_D613A7E5524C5D8B , RUST_B5B787F102D8D6FF , REFERENCE_B5B787F102D8D6FF , RUST_CF4A5E45A8B805A4 , REFERENCE_CF4A5E45A8B805A4 , RUST_C0A024F37173AB34 , REFERENCE_C0A024F37173AB34 , NATIVE_48673DF783D6BE24 , RUST_48673DF783D6BE24 , REFERENCE_48673DF783D6BE24 , NATIVE_7979D6838D75FC9A , RUST_7979D6838D75FC9A , REFERENCE_7979D6838D75FC9A , NATIVE_8ACDE3AD083483D5 , RUST_8ACDE3AD083483D5 , REFERENCE_8ACDE3AD083483D5 , NATIVE_8E8A6B2A3CE80FA7 , RUST_8E8A6B2A3CE80FA7 , REFERENCE_8E8A6B2A3CE80FA7 , NATIVE_BD2D9ABCC214EFA7 , RUST_BD2D9ABCC214EFA7 , REFERENCE_BD2D9ABCC214EFA7 , NATIVE_F12E38F61FFF9265 , RUST_F12E38F61FFF9265 , REFERENCE_F12E38F61FFF9265 , NATIVE_58CF92587E215921 , RUST_58CF92587E215921 , REFERENCE_58CF92587E215921 , NATIVE_75DE532369DEE28B , RUST_75DE532369DEE28B , REFERENCE_75DE532369DEE28B , NATIVE_B9722F62C619C4F2 , RUST_B9722F62C619C4F2 , REFERENCE_B9722F62C619C4F2 , NATIVE_CF223BBA8D296E1F , RUST_CF223BBA8D296E1F , REFERENCE_CF223BBA8D296E1F , RUST_FE8A6F9EB01BD934 , REFERENCE_FE8A6F9EB01BD934 , NATIVE_0E92CD17E1772BDB , RUST_0E92CD17E1772BDB , REFERENCE_0E92CD17E1772BDB , RUST_ED0CAADA60BC93B1 , REFERENCE_ED0CAADA60BC93B1 , RUST_ED6D7D8F8C6B21F2 , REFERENCE_ED6D7D8F8C6B21F2 , RUST_FD21A7A9BB3FB646 , REFERENCE_FD21A7A9BB3FB646] , } , } ,);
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
