//! Count workloads for related pcre expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_pcre_repeat_ascii_anchored_002";
regexity::regex!(Native0, "^[0-9a-z-_]+$", dialect = Pcre);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "^[0-9a-z-_]+$", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(Native1, "^[-a-zA-Z0-9_]+$", dialect = Pcre);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "^[-a-zA-Z0-9_]+$", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(Native2, "\\A[a-zA-Z0-9_-]+\\z", dialect = Pcre);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, "\\A[a-zA-Z0-9_-]+\\z", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(Native3, "^[_a-zA-Z0-9\\(\\)\\.{}:\\/\\-]+$", dialect = Pcre);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Rust3, "^[_a-zA-Z0-9\\(\\)\\.{}:\\/\\-]+$", dialect = Rust);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(Native4, "^[A-Z0-9-]+$", dialect = Pcre);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Rust4, "^[A-Z0-9-]+$", dialect = Rust);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(Native5, "\\A[A-Za-z0-9_-]+\\z", dialect = Pcre);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Rust5, "\\A[A-Za-z0-9_-]+\\z", dialect = Rust);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(Native6, "^[0-9@#$%^&_+~*<>=:;?!,.-]+$", dialect = Pcre);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Rust6, "^[0-9@#$%^&_+~*<>=:;?!,.-]+$", dialect = Rust);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(Native7, "^[a-z0-9/_+-]+$", dialect = Pcre);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Rust7, "^[a-z0-9/_+-]+$", dialect = Rust);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(Native8, "^[a-zA-Z0-9./-]+$", dialect = Pcre);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Rust8, "^[a-zA-Z0-9./-]+$", dialect = Rust);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(Native9, "^[_a-zA-Z0-9\\-]+$", dialect = Pcre);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Rust9, "^[_a-zA-Z0-9\\-]+$", dialect = Rust);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(Native10, "^[ABCDEF0-9]+$", dialect = Pcre);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Rust10, "^[ABCDEF0-9]+$", dialect = Rust);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(
    Native11,
    "^[a-zA-Z0-9!#$%&'*+\\/=?^_`{|}~\\.-]+$",
    dialect = Pcre
);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(
    Rust11,
    "^[a-zA-Z0-9!#$%&'*+\\/=?^_`{|}~\\.-]+$",
    dialect = Rust
);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(Native12, "^[a-z0-9_/]+$", dialect = Pcre);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Rust12, "^[a-z0-9_/]+$", dialect = Rust);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(Native13, "^[NLCnlc 0-9-]+$", dialect = Pcre);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(Rust13, "^[NLCnlc 0-9-]+$", dialect = Rust);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(Native14, "^[a-z0-9_-]+$", dialect = Pcre);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(Rust14, "^[a-z0-9_-]+$", dialect = Rust);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(Native15, "^[a-z0-9\\_\\-]+$", dialect = Pcre);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Rust15, "^[a-z0-9\\_\\-]+$", dialect = Rust);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(Native16, "^[a-zA-Z:-]+$", dialect = Pcre);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(Rust16, "^[a-zA-Z:-]+$", dialect = Rust);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(Native17, "\\A[a-zA-Z0-9_]+\\z", dialect = Pcre);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(Rust17, "\\A[a-zA-Z0-9_]+\\z", dialect = Rust);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(Native18, "^[a-zA-Z0-9./]+$", dialect = Pcre);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(Rust18, "^[a-zA-Z0-9./]+$", dialect = Rust);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(Native19, "^[!#$%&'*+.^_`\\|~0-9a-z-]+$", dialect = Pcre);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(Rust19, "^[!#$%&'*+.^_`\\|~0-9a-z-]+$", dialect = Rust);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(Native20, "^[a-zA-Z -]+$", dialect = Pcre);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(Rust20, "^[a-zA-Z -]+$", dialect = Rust);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(Native21, "^[a-z0-9!#$&.+^_-]+$", dialect = Pcre);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(Rust21, "^[a-z0-9!#$&.+^_-]+$", dialect = Rust);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(Native22, "\\A[A-Za-z0-9.-]+\\z", dialect = Pcre);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(Rust22, "\\A[A-Za-z0-9.-]+\\z", dialect = Rust);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(Native23, "^[a-zA-Z0-9'`#$%&*+.^_|~!-]+$", dialect = Pcre);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(Rust23, "^[a-zA-Z0-9'`#$%&*+.^_|~!-]+$", dialect = Rust);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(Native24, "^[a-z0-9-_]+$", dialect = Pcre);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(Rust24, "^[a-z0-9-_]+$", dialect = Rust);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(
    Native25,
    "^[~:#,%&_=\\(\\)\\[\\]\\.\\? \\+\\-@\\/a-zA-Z0-9]+$",
    dialect = Pcre
);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(
    Rust25,
    "^[~:#,%&_=\\(\\)\\[\\]\\.\\? \\+\\-@\\/a-zA-Z0-9]+$",
    dialect = Rust
);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(Native26, "\\A[A-Za-z0-9\\.\\_\\-\\+ ]+\\z", dialect = Pcre);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(Rust26, "\\A[A-Za-z0-9\\.\\_\\-\\+ ]+\\z", dialect = Rust);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(Native27, "^[a-zA-Z 0-9-]+$", dialect = Pcre);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(Rust27, "^[a-zA-Z 0-9-]+$", dialect = Rust);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(Native28, "^[a-z0-9\\._-]+$", dialect = Pcre);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(Rust28, "^[a-z0-9\\._-]+$", dialect = Rust);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(Native29, "\\A[a-zA-Z]+\\z", dialect = Pcre);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(Rust29, "\\A[a-zA-Z]+\\z", dialect = Rust);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(Native30, "^[A-Za-z0-9_\\-]+$", dialect = Pcre);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(Rust30, "^[A-Za-z0-9_\\-]+$", dialect = Rust);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(Native31, "^[0-9a-f]{40,}$", dialect = Pcre);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(Rust31, "^[0-9a-f]{40,}$", dialect = Rust);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 11110usize,
        id: "0126f324ab257b64",
        pattern: "^[0-9a-z-_]+$",
        engine: "PHP PCRE2",
        url: "https://github.com/octobercms/october/blob/22c0725ad6f2de7bcbf01745decdcd0c67338f62/modules/cms/classes/Snippet.php",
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
        index: 11006usize,
        id: "048f7929c7be48b6",
        pattern: "^[-a-zA-Z0-9_]+$",
        engine: "PHP PCRE2",
        url: "https://github.com/symfony/symfony/blob/93fcc92c8bf9b9e444da19e2e24d801d39634bde/src/Symfony/Component/Security/Csrf/SameOriginCsrfListener.php",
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
        index: 7150usize,
        id: "062596603b6115d9",
        pattern: "\\A[a-zA-Z0-9_-]+\\z",
        engine: "PHP PCRE2",
        url: "https://github.com/laravel/framework/blob/bdc52237f0b7999916e5f09dd179e3f415762dd0/src/Illuminate/Validation/Concerns/ValidatesAttributes.php",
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
        index: 11414usize,
        id: "0849e19cd30a21b2",
        pattern: "^[_a-zA-Z0-9\\(\\)\\.{}:\\/\\-]+$",
        engine: "PHP PCRE2",
        url: "https://github.com/PrestaShop/PrestaShop/blob/240824bcc7d68af4651202816394296651ab013d/classes/Validate.php",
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
        index: 11144usize,
        id: "092b71abafdc214d",
        pattern: "^[A-Z0-9-]+$",
        engine: "PHP PCRE2",
        url: "https://github.com/roundcube/roundcubemail/blob/3283b0e9e86f38e73d8f3736857d48ab9c175867/program/include/rcmail_output_html.php",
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
        index: 7112usize,
        id: "0af9955df4fca459",
        pattern: "\\A[A-Za-z0-9_-]+\\z",
        engine: "Ruby Onigmo",
        url: "https://github.com/forem/forem/blob/e42bbe20603b18de948f38532650e7a11694af92/app/liquid_tags/asciinema_tag.rb",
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
        index: 11026usize,
        id: "0bd108bc175fa5b1",
        pattern: "^[0-9@#$%^&_+~*<>=:;?!,.-]+$",
        engine: "PHP PCRE2",
        url: "https://github.com/roundcube/roundcubemail/blob/3283b0e9e86f38e73d8f3736857d48ab9c175867/program/lib/Roundcube/rcube_spellchecker.php",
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
        index: 11448usize,
        id: "0cb1b288d8557e3a",
        pattern: "^[a-z0-9/_+-]+$",
        engine: "PHP PCRE2",
        url: "https://github.com/roundcube/roundcubemail/blob/3283b0e9e86f38e73d8f3736857d48ab9c175867/program/include/rcmail.php",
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
        index: 11502usize,
        id: "11286c829c4eb25a",
        pattern: "^[a-zA-Z0-9./-]+$",
        engine: "Ruby Onigmo",
        url: "https://github.com/jekyll/jekyll/blob/74d751339d3e534aa51d5d7b0640e9bd743509e4/lib/jekyll/url.rb",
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
        index: 11415usize,
        id: "197dd65084f629a0",
        pattern: "^[_a-zA-Z0-9\\-]+$",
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
        index: 11217usize,
        id: "1a762e2f537fb623",
        pattern: "^[ABCDEF0-9]+$",
        engine: "PHP PCRE2",
        url: "https://github.com/squizlabs/PHP_CodeSniffer/blob/c6c65ca0dc8608ba87631523b97b2f8d5351a854/src/Tokenizers/CSS.php",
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
        index: 11485usize,
        id: "1ca85e3d6e626688",
        pattern: "^[a-zA-Z0-9!#$%&'*+\\/=?^_`{|}~\\.-]+$",
        engine: "PHP PCRE2",
        url: "https://github.com/WordPress/wordpress-develop/blob/3f5fdc537810c3b11f8084f3d35398edad5f8f35/src/wp-includes/formatting.php",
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
        index: 11475usize,
        id: "43b4ebfc4ddcafea",
        pattern: "^[a-z0-9_/]+$",
        engine: "PHP PCRE2",
        url: "https://github.com/yiisoft/yii2/blob/66f00d18a29b520f85e8e8f1e32d1e7e7b556cac/framework/base/Module.php",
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
        index: 11219usize,
        id: "4620226995ab99d3",
        pattern: "^[NLCnlc 0-9-]+$",
        engine: "PHP PCRE2",
        url: "https://github.com/PrestaShop/PrestaShop/blob/240824bcc7d68af4651202816394296651ab013d/classes/Validate.php",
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
        index: 11471usize,
        id: "48c773ebc8776cec",
        pattern: "^[a-z0-9_-]+$",
        engine: "PHP PCRE2",
        url: "https://github.com/bcit-ci/CodeIgniter/blob/3658d731eaabe6117298a105ffb5b9dd59e190ce/system/libraries/Form_validation.php",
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
        index: 11451usize,
        id: "4c80e1f672aa6e42",
        pattern: "^[a-z0-9\\_\\-]+$",
        engine: "PHP PCRE2",
        url: "https://github.com/octobercms/october/blob/22c0725ad6f2de7bcbf01745decdcd0c67338f62/modules/cms/controllers/Themes.php",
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
        index: 11544usize,
        id: "52417ff380e7b7a5",
        pattern: "^[a-zA-Z:-]+$",
        engine: "PHP PCRE2",
        url: "https://github.com/roundcube/roundcubemail/blob/3283b0e9e86f38e73d8f3736857d48ab9c175867/program/lib/Roundcube/rcube_washtml.php",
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
        index: 7151usize,
        id: "5554053318bb3586",
        pattern: "\\A[a-zA-Z0-9_]+\\z",
        engine: "Ruby Onigmo",
        url: "https://github.com/rails/rails/blob/e1f496d774049d0125b6128525d1bd3bff10e8f8/activesupport/lib/active_support/parameter_filter.rb",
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
        index: 11503usize,
        id: "6bd7aadb80fe3545",
        pattern: "^[a-zA-Z0-9./]+$",
        engine: "PHP PCRE2",
        url: "https://github.com/bcit-ci/CodeIgniter/blob/3658d731eaabe6117298a105ffb5b9dd59e190ce/system/core/compat/password.php",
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
        index: 10930usize,
        id: "6d0cc117be68d357",
        pattern: "^[!#$%&'*+.^_`\\|~0-9a-z-]+$",
        engine: "PHP PCRE2",
        url: "https://github.com/cakephp/cakephp/blob/df4da586b88909ae6929a3eba69d7aba5b6e21dc/src/Http/ServerRequest.php",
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
        index: 11481usize,
        id: "6d570b1f1a16a827",
        pattern: "^[a-zA-Z -]+$",
        engine: "PHP PCRE2",
        url: "https://github.com/PrestaShop/PrestaShop/blob/240824bcc7d68af4651202816394296651ab013d/classes/Validate.php",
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
        index: 11437usize,
        id: "700f2bfa22385a4f",
        pattern: "^[a-z0-9!#$&.+^_-]+$",
        engine: "PHP PCRE2",
        url: "https://github.com/roundcube/roundcubemail/blob/3283b0e9e86f38e73d8f3736857d48ab9c175867/program/lib/Roundcube/rcube_message.php",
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
        index: 7110usize,
        id: "7d9f68e710c06f08",
        pattern: "\\A[A-Za-z0-9.-]+\\z",
        engine: "Ruby Onigmo",
        url: "https://github.com/discourse/discourse/blob/ed9f07d9f5cebcd9160c149cd179de98256e5dea/app/services/wildcard_url_checker.rb",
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
        index: 11486usize,
        id: "8100f080115b8057",
        pattern: "^[a-zA-Z0-9'`#$%&*+.^_|~!-]+$",
        engine: "PHP PCRE2",
        url: "https://github.com/guzzle/guzzle/blob/7b7b04a0f5a548bfe9ced4b56f5661deee229ac3/src/Handler/HeaderProcessor.php",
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
        index: 11446usize,
        id: "871ea4142d241254",
        pattern: "^[a-z0-9-_]+$",
        engine: "PHP PCRE2",
        url: "https://github.com/roundcube/roundcubemail/blob/3283b0e9e86f38e73d8f3736857d48ab9c175867/program/include/rcmail_output_html.php",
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
        index: 11687usize,
        id: "8e38ddbc04c71d7d",
        pattern: "^[~:#,%&_=\\(\\)\\[\\]\\.\\? \\+\\-@\\/a-zA-Z0-9]+$",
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
        index: 7111usize,
        id: "98a08be00f930008",
        pattern: "\\A[A-Za-z0-9\\.\\_\\-\\+ ]+\\z",
        engine: "Ruby Onigmo",
        url: "https://github.com/gitlabhq/gitlabhq/blob/97b62765a0f7057825987fa10b274a48b677b047/lib/gitlab/regex.rb",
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
        index: 11482usize,
        id: "9a2a7be6b7a2c471",
        pattern: "^[a-zA-Z 0-9-]+$",
        engine: "PHP PCRE2",
        url: "https://github.com/PrestaShop/PrestaShop/blob/240824bcc7d68af4651202816394296651ab013d/classes/Validate.php",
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
        index: 11450usize,
        id: "9c2abf058cd6c4b6",
        pattern: "^[a-z0-9\\._-]+$",
        engine: "PHP PCRE2",
        url: "https://github.com/PrestaShop/PrestaShop/blob/240824bcc7d68af4651202816394296651ab013d/classes/Validate.php",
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
        index: 7153usize,
        id: "a3b1afee4b224d75",
        pattern: "\\A[a-zA-Z]+\\z",
        engine: "PHP PCRE2",
        url: "https://github.com/laravel/framework/blob/bdc52237f0b7999916e5f09dd179e3f415762dd0/src/Illuminate/Validation/Concerns/ValidatesAttributes.php",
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
        index: 11184usize,
        id: "b026f38e74345dd6",
        pattern: "^[A-Za-z0-9_\\-]+$",
        engine: "PHP PCRE2",
        url: "https://github.com/MISP/MISP/blob/843b67445060e4da71ebf75cc4a9646c301f749d/app/Controller/DashboardsController.php",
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
        index: 11099usize,
        id: "b06f53212d7af60d",
        pattern: "^[0-9a-f]{40,}$",
        engine: "PHP PCRE2",
        url: "https://github.com/MISP/MISP/blob/843b67445060e4da71ebf75cc4a9646c301f749d/app/Lib/Tools/AttributeValidationTool.php",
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
    fn setup_native_0126f324ab257b64(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_0126F324AB257B64,
        GROUP_NAME,
        "count_pcre_0_9a_z_0126f324ab257b64"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_0126f324ab257b64)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_0126f324ab257b64)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_0126f324ab257b64)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_0126f324ab257b64)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_0126f324ab257b64)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_0126f324ab257b64)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_0126f324ab257b64)]
    #[bench::zero_run(args = (7usize), setup = setup_native_0126f324ab257b64)]
    #[bench::space_run(args = (8usize), setup = setup_native_0126f324ab257b64)]
    #[bench::newline_run(args = (9usize), setup = setup_native_0126f324ab257b64)]
    #[bench::alternating(args = (10usize), setup = setup_native_0126f324ab257b64)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_0126f324ab257b64)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_0126f324ab257b64)]
    fn native_0126f324ab257b64(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_0126f324ab257b64"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0126f324ab257b64(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0126F324AB257B64,
        GROUP_NAME,
        "count_rust_0_9a_z_0126f324ab257b64"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0126f324ab257b64)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0126f324ab257b64)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0126f324ab257b64)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0126f324ab257b64)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0126f324ab257b64)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0126f324ab257b64)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0126f324ab257b64)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0126f324ab257b64)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0126f324ab257b64)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0126f324ab257b64)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0126f324ab257b64)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0126f324ab257b64)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0126f324ab257b64)]
    fn rust_0126f324ab257b64(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0126f324ab257b64"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0126f324ab257b64(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0126F324AB257B64,
        GROUP_NAME,
        "count_rust_0_9a_z_0126f324ab257b64"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0126f324ab257b64)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0126f324ab257b64)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0126f324ab257b64)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0126f324ab257b64)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0126f324ab257b64)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0126f324ab257b64)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0126f324ab257b64)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0126f324ab257b64)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0126f324ab257b64)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0126f324ab257b64)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0126f324ab257b64)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0126f324ab257b64)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0126f324ab257b64)]
    fn reference_0126f324ab257b64(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0126f324ab257b64"
        );
        std::hint::black_box(result)
    }
    fn setup_native_048f7929c7be48b6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_048F7929C7BE48B6,
        GROUP_NAME,
        "count_pcre_a_za_z0_9_048f7929c7be48b6"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_048f7929c7be48b6)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_048f7929c7be48b6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_048f7929c7be48b6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_048f7929c7be48b6)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_048f7929c7be48b6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_048f7929c7be48b6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_048f7929c7be48b6)]
    #[bench::zero_run(args = (7usize), setup = setup_native_048f7929c7be48b6)]
    #[bench::space_run(args = (8usize), setup = setup_native_048f7929c7be48b6)]
    #[bench::newline_run(args = (9usize), setup = setup_native_048f7929c7be48b6)]
    #[bench::alternating(args = (10usize), setup = setup_native_048f7929c7be48b6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_048f7929c7be48b6)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_048f7929c7be48b6)]
    fn native_048f7929c7be48b6(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_048f7929c7be48b6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_048f7929c7be48b6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_048F7929C7BE48B6,
        GROUP_NAME,
        "count_rust_a_za_z0_9_048f7929c7be48b6"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_048f7929c7be48b6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_048f7929c7be48b6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_048f7929c7be48b6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_048f7929c7be48b6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_048f7929c7be48b6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_048f7929c7be48b6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_048f7929c7be48b6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_048f7929c7be48b6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_048f7929c7be48b6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_048f7929c7be48b6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_048f7929c7be48b6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_048f7929c7be48b6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_048f7929c7be48b6)]
    fn rust_048f7929c7be48b6(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_048f7929c7be48b6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_048f7929c7be48b6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_048F7929C7BE48B6,
        GROUP_NAME,
        "count_rust_a_za_z0_9_048f7929c7be48b6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_048f7929c7be48b6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_048f7929c7be48b6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_048f7929c7be48b6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_048f7929c7be48b6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_048f7929c7be48b6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_048f7929c7be48b6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_048f7929c7be48b6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_048f7929c7be48b6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_048f7929c7be48b6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_048f7929c7be48b6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_048f7929c7be48b6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_048f7929c7be48b6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_048f7929c7be48b6)]
    fn reference_048f7929c7be48b6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_048f7929c7be48b6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_062596603b6115d9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_062596603B6115D9,
        GROUP_NAME,
        "count_rust_a_a_za_z0_062596603b6115d9"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_062596603b6115d9)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_062596603b6115d9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_062596603b6115d9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_062596603b6115d9)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_062596603b6115d9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_062596603b6115d9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_062596603b6115d9)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_062596603b6115d9)]
    #[bench::space_run(args = (8usize), setup = setup_rust_062596603b6115d9)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_062596603b6115d9)]
    #[bench::alternating(args = (10usize), setup = setup_rust_062596603b6115d9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_062596603b6115d9)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_062596603b6115d9)]
    fn rust_062596603b6115d9(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_062596603b6115d9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_062596603b6115d9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_062596603B6115D9,
        GROUP_NAME,
        "count_rust_a_a_za_z0_062596603b6115d9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_062596603b6115d9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_062596603b6115d9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_062596603b6115d9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_062596603b6115d9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_062596603b6115d9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_062596603b6115d9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_062596603b6115d9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_062596603b6115d9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_062596603b6115d9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_062596603b6115d9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_062596603b6115d9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_062596603b6115d9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_062596603b6115d9)]
    fn reference_062596603b6115d9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_062596603b6115d9"
        );
        std::hint::black_box(result)
    }
    fn setup_native_0849e19cd30a21b2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_0849E19CD30A21B2,
        GROUP_NAME,
        "count_pcre_a_za_z0_9_0849e19cd30a21b2"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_0849e19cd30a21b2)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_0849e19cd30a21b2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_0849e19cd30a21b2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_0849e19cd30a21b2)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_0849e19cd30a21b2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_0849e19cd30a21b2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_0849e19cd30a21b2)]
    #[bench::zero_run(args = (7usize), setup = setup_native_0849e19cd30a21b2)]
    #[bench::space_run(args = (8usize), setup = setup_native_0849e19cd30a21b2)]
    #[bench::newline_run(args = (9usize), setup = setup_native_0849e19cd30a21b2)]
    #[bench::alternating(args = (10usize), setup = setup_native_0849e19cd30a21b2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_0849e19cd30a21b2)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_0849e19cd30a21b2)]
    fn native_0849e19cd30a21b2(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_0849e19cd30a21b2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0849e19cd30a21b2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0849E19CD30A21B2,
        GROUP_NAME,
        "count_rust_a_za_z0_9_0849e19cd30a21b2"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0849e19cd30a21b2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0849e19cd30a21b2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0849e19cd30a21b2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0849e19cd30a21b2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0849e19cd30a21b2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0849e19cd30a21b2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0849e19cd30a21b2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0849e19cd30a21b2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0849e19cd30a21b2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0849e19cd30a21b2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0849e19cd30a21b2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0849e19cd30a21b2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0849e19cd30a21b2)]
    fn rust_0849e19cd30a21b2(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0849e19cd30a21b2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0849e19cd30a21b2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0849E19CD30A21B2,
        GROUP_NAME,
        "count_rust_a_za_z0_9_0849e19cd30a21b2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0849e19cd30a21b2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0849e19cd30a21b2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0849e19cd30a21b2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0849e19cd30a21b2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0849e19cd30a21b2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0849e19cd30a21b2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0849e19cd30a21b2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0849e19cd30a21b2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0849e19cd30a21b2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0849e19cd30a21b2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0849e19cd30a21b2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0849e19cd30a21b2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0849e19cd30a21b2)]
    fn reference_0849e19cd30a21b2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0849e19cd30a21b2"
        );
        std::hint::black_box(result)
    }
    fn setup_native_092b71abafdc214d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_092B71ABAFDC214D,
        GROUP_NAME,
        "count_pcre_a_z0_9_092b71abafdc214d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_092b71abafdc214d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_092b71abafdc214d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_092b71abafdc214d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_092b71abafdc214d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_092b71abafdc214d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_092b71abafdc214d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_092b71abafdc214d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_092b71abafdc214d)]
    #[bench::space_run(args = (8usize), setup = setup_native_092b71abafdc214d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_092b71abafdc214d)]
    #[bench::alternating(args = (10usize), setup = setup_native_092b71abafdc214d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_092b71abafdc214d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_092b71abafdc214d)]
    fn native_092b71abafdc214d(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_092b71abafdc214d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_092b71abafdc214d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_092B71ABAFDC214D,
        GROUP_NAME,
        "count_rust_a_z0_9_092b71abafdc214d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_092b71abafdc214d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_092b71abafdc214d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_092b71abafdc214d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_092b71abafdc214d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_092b71abafdc214d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_092b71abafdc214d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_092b71abafdc214d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_092b71abafdc214d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_092b71abafdc214d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_092b71abafdc214d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_092b71abafdc214d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_092b71abafdc214d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_092b71abafdc214d)]
    fn rust_092b71abafdc214d(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_092b71abafdc214d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_092b71abafdc214d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_092B71ABAFDC214D,
        GROUP_NAME,
        "count_rust_a_z0_9_092b71abafdc214d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_092b71abafdc214d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_092b71abafdc214d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_092b71abafdc214d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_092b71abafdc214d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_092b71abafdc214d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_092b71abafdc214d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_092b71abafdc214d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_092b71abafdc214d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_092b71abafdc214d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_092b71abafdc214d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_092b71abafdc214d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_092b71abafdc214d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_092b71abafdc214d)]
    fn reference_092b71abafdc214d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_092b71abafdc214d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0af9955df4fca459(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0AF9955DF4FCA459,
        GROUP_NAME,
        "count_rust_a_a_za_z0_0af9955df4fca459"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0af9955df4fca459)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0af9955df4fca459)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0af9955df4fca459)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0af9955df4fca459)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0af9955df4fca459)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0af9955df4fca459)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0af9955df4fca459)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0af9955df4fca459)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0af9955df4fca459)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0af9955df4fca459)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0af9955df4fca459)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0af9955df4fca459)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0af9955df4fca459)]
    fn rust_0af9955df4fca459(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0af9955df4fca459"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0af9955df4fca459(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0AF9955DF4FCA459,
        GROUP_NAME,
        "count_rust_a_a_za_z0_0af9955df4fca459"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0af9955df4fca459)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0af9955df4fca459)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0af9955df4fca459)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0af9955df4fca459)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0af9955df4fca459)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0af9955df4fca459)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0af9955df4fca459)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0af9955df4fca459)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0af9955df4fca459)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0af9955df4fca459)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0af9955df4fca459)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0af9955df4fca459)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0af9955df4fca459)]
    fn reference_0af9955df4fca459(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0af9955df4fca459"
        );
        std::hint::black_box(result)
    }
    fn setup_native_0bd108bc175fa5b1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_0BD108BC175FA5B1, GROUP_NAME, "count_pcre_0_9_0bd108bc175fa5b1")]
    #[bench::empty(args = (0usize), setup = setup_native_0bd108bc175fa5b1)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_0bd108bc175fa5b1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_0bd108bc175fa5b1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_0bd108bc175fa5b1)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_0bd108bc175fa5b1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_0bd108bc175fa5b1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_0bd108bc175fa5b1)]
    #[bench::zero_run(args = (7usize), setup = setup_native_0bd108bc175fa5b1)]
    #[bench::space_run(args = (8usize), setup = setup_native_0bd108bc175fa5b1)]
    #[bench::newline_run(args = (9usize), setup = setup_native_0bd108bc175fa5b1)]
    #[bench::alternating(args = (10usize), setup = setup_native_0bd108bc175fa5b1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_0bd108bc175fa5b1)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_0bd108bc175fa5b1)]
    fn native_0bd108bc175fa5b1(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_0bd108bc175fa5b1"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0bd108bc175fa5b1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_0BD108BC175FA5B1, GROUP_NAME, "count_rust_0_9_0bd108bc175fa5b1")]
    #[bench::empty(args = (0usize), setup = setup_rust_0bd108bc175fa5b1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0bd108bc175fa5b1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0bd108bc175fa5b1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0bd108bc175fa5b1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0bd108bc175fa5b1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0bd108bc175fa5b1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0bd108bc175fa5b1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0bd108bc175fa5b1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0bd108bc175fa5b1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0bd108bc175fa5b1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0bd108bc175fa5b1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0bd108bc175fa5b1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0bd108bc175fa5b1)]
    fn rust_0bd108bc175fa5b1(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0bd108bc175fa5b1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0bd108bc175fa5b1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0BD108BC175FA5B1,
        GROUP_NAME,
        "count_rust_0_9_0bd108bc175fa5b1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0bd108bc175fa5b1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0bd108bc175fa5b1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0bd108bc175fa5b1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0bd108bc175fa5b1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0bd108bc175fa5b1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0bd108bc175fa5b1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0bd108bc175fa5b1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0bd108bc175fa5b1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0bd108bc175fa5b1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0bd108bc175fa5b1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0bd108bc175fa5b1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0bd108bc175fa5b1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0bd108bc175fa5b1)]
    fn reference_0bd108bc175fa5b1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0bd108bc175fa5b1"
        );
        std::hint::black_box(result)
    }
    fn setup_native_0cb1b288d8557e3a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_0CB1B288D8557E3A,
        GROUP_NAME,
        "count_pcre_a_z0_9_0cb1b288d8557e3a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_0cb1b288d8557e3a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_0cb1b288d8557e3a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_0cb1b288d8557e3a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_0cb1b288d8557e3a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_0cb1b288d8557e3a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_0cb1b288d8557e3a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_0cb1b288d8557e3a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_0cb1b288d8557e3a)]
    #[bench::space_run(args = (8usize), setup = setup_native_0cb1b288d8557e3a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_0cb1b288d8557e3a)]
    #[bench::alternating(args = (10usize), setup = setup_native_0cb1b288d8557e3a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_0cb1b288d8557e3a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_0cb1b288d8557e3a)]
    fn native_0cb1b288d8557e3a(input: support::Input) -> usize {
        let result = native_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_0cb1b288d8557e3a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0cb1b288d8557e3a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0CB1B288D8557E3A,
        GROUP_NAME,
        "count_rust_a_z0_9_0cb1b288d8557e3a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0cb1b288d8557e3a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0cb1b288d8557e3a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0cb1b288d8557e3a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0cb1b288d8557e3a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0cb1b288d8557e3a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0cb1b288d8557e3a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0cb1b288d8557e3a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0cb1b288d8557e3a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0cb1b288d8557e3a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0cb1b288d8557e3a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0cb1b288d8557e3a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0cb1b288d8557e3a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0cb1b288d8557e3a)]
    fn rust_0cb1b288d8557e3a(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0cb1b288d8557e3a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0cb1b288d8557e3a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0CB1B288D8557E3A,
        GROUP_NAME,
        "count_rust_a_z0_9_0cb1b288d8557e3a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0cb1b288d8557e3a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0cb1b288d8557e3a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0cb1b288d8557e3a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0cb1b288d8557e3a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0cb1b288d8557e3a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0cb1b288d8557e3a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0cb1b288d8557e3a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0cb1b288d8557e3a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0cb1b288d8557e3a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0cb1b288d8557e3a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0cb1b288d8557e3a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0cb1b288d8557e3a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0cb1b288d8557e3a)]
    fn reference_0cb1b288d8557e3a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0cb1b288d8557e3a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_11286c829c4eb25a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_11286C829C4EB25A,
        GROUP_NAME,
        "count_pcre_a_za_z0_9_11286c829c4eb25a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_11286c829c4eb25a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_11286c829c4eb25a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_11286c829c4eb25a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_11286c829c4eb25a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_11286c829c4eb25a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_11286c829c4eb25a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_11286c829c4eb25a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_11286c829c4eb25a)]
    #[bench::space_run(args = (8usize), setup = setup_native_11286c829c4eb25a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_11286c829c4eb25a)]
    #[bench::alternating(args = (10usize), setup = setup_native_11286c829c4eb25a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_11286c829c4eb25a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_11286c829c4eb25a)]
    fn native_11286c829c4eb25a(input: support::Input) -> usize {
        let result = native_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_11286c829c4eb25a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_11286c829c4eb25a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_11286C829C4EB25A,
        GROUP_NAME,
        "count_rust_a_za_z0_9_11286c829c4eb25a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_11286c829c4eb25a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_11286c829c4eb25a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_11286c829c4eb25a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_11286c829c4eb25a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_11286c829c4eb25a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_11286c829c4eb25a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_11286c829c4eb25a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_11286c829c4eb25a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_11286c829c4eb25a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_11286c829c4eb25a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_11286c829c4eb25a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_11286c829c4eb25a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_11286c829c4eb25a)]
    fn rust_11286c829c4eb25a(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_11286c829c4eb25a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_11286c829c4eb25a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_11286C829C4EB25A,
        GROUP_NAME,
        "count_rust_a_za_z0_9_11286c829c4eb25a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_11286c829c4eb25a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_11286c829c4eb25a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_11286c829c4eb25a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_11286c829c4eb25a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_11286c829c4eb25a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_11286c829c4eb25a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_11286c829c4eb25a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_11286c829c4eb25a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_11286c829c4eb25a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_11286c829c4eb25a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_11286c829c4eb25a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_11286c829c4eb25a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_11286c829c4eb25a)]
    fn reference_11286c829c4eb25a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_11286c829c4eb25a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_197dd65084f629a0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_197DD65084F629A0,
        GROUP_NAME,
        "count_pcre_a_za_z0_9_197dd65084f629a0"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_197dd65084f629a0)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_197dd65084f629a0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_197dd65084f629a0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_197dd65084f629a0)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_197dd65084f629a0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_197dd65084f629a0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_197dd65084f629a0)]
    #[bench::zero_run(args = (7usize), setup = setup_native_197dd65084f629a0)]
    #[bench::space_run(args = (8usize), setup = setup_native_197dd65084f629a0)]
    #[bench::newline_run(args = (9usize), setup = setup_native_197dd65084f629a0)]
    #[bench::alternating(args = (10usize), setup = setup_native_197dd65084f629a0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_197dd65084f629a0)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_197dd65084f629a0)]
    fn native_197dd65084f629a0(input: support::Input) -> usize {
        let result = native_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_197dd65084f629a0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_197dd65084f629a0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_197DD65084F629A0,
        GROUP_NAME,
        "count_rust_a_za_z0_9_197dd65084f629a0"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_197dd65084f629a0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_197dd65084f629a0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_197dd65084f629a0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_197dd65084f629a0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_197dd65084f629a0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_197dd65084f629a0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_197dd65084f629a0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_197dd65084f629a0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_197dd65084f629a0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_197dd65084f629a0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_197dd65084f629a0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_197dd65084f629a0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_197dd65084f629a0)]
    fn rust_197dd65084f629a0(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_197dd65084f629a0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_197dd65084f629a0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_197DD65084F629A0,
        GROUP_NAME,
        "count_rust_a_za_z0_9_197dd65084f629a0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_197dd65084f629a0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_197dd65084f629a0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_197dd65084f629a0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_197dd65084f629a0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_197dd65084f629a0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_197dd65084f629a0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_197dd65084f629a0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_197dd65084f629a0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_197dd65084f629a0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_197dd65084f629a0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_197dd65084f629a0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_197dd65084f629a0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_197dd65084f629a0)]
    fn reference_197dd65084f629a0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_197dd65084f629a0"
        );
        std::hint::black_box(result)
    }
    fn setup_native_1a762e2f537fb623(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_1A762E2F537FB623,
        GROUP_NAME,
        "count_pcre_abcdef0_9_1a762e2f537fb623"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_1a762e2f537fb623)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_1a762e2f537fb623)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_1a762e2f537fb623)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_1a762e2f537fb623)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_1a762e2f537fb623)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_1a762e2f537fb623)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_1a762e2f537fb623)]
    #[bench::zero_run(args = (7usize), setup = setup_native_1a762e2f537fb623)]
    #[bench::space_run(args = (8usize), setup = setup_native_1a762e2f537fb623)]
    #[bench::newline_run(args = (9usize), setup = setup_native_1a762e2f537fb623)]
    #[bench::alternating(args = (10usize), setup = setup_native_1a762e2f537fb623)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_1a762e2f537fb623)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_1a762e2f537fb623)]
    fn native_1a762e2f537fb623(input: support::Input) -> usize {
        let result = native_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_1a762e2f537fb623"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1a762e2f537fb623(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1A762E2F537FB623,
        GROUP_NAME,
        "count_rust_abcdef0_9_1a762e2f537fb623"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1a762e2f537fb623)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1a762e2f537fb623)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1a762e2f537fb623)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1a762e2f537fb623)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1a762e2f537fb623)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1a762e2f537fb623)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1a762e2f537fb623)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1a762e2f537fb623)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1a762e2f537fb623)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1a762e2f537fb623)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1a762e2f537fb623)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1a762e2f537fb623)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1a762e2f537fb623)]
    fn rust_1a762e2f537fb623(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1a762e2f537fb623"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1a762e2f537fb623(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1A762E2F537FB623,
        GROUP_NAME,
        "count_rust_abcdef0_9_1a762e2f537fb623"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1a762e2f537fb623)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1a762e2f537fb623)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1a762e2f537fb623)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1a762e2f537fb623)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1a762e2f537fb623)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1a762e2f537fb623)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1a762e2f537fb623)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1a762e2f537fb623)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1a762e2f537fb623)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1a762e2f537fb623)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1a762e2f537fb623)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1a762e2f537fb623)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1a762e2f537fb623)]
    fn reference_1a762e2f537fb623(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1a762e2f537fb623"
        );
        std::hint::black_box(result)
    }
    fn setup_native_1ca85e3d6e626688(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_1CA85E3D6E626688,
        GROUP_NAME,
        "count_pcre_a_za_z0_9_1ca85e3d6e626688"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_1ca85e3d6e626688)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_1ca85e3d6e626688)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_1ca85e3d6e626688)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_1ca85e3d6e626688)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_1ca85e3d6e626688)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_1ca85e3d6e626688)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_1ca85e3d6e626688)]
    #[bench::zero_run(args = (7usize), setup = setup_native_1ca85e3d6e626688)]
    #[bench::space_run(args = (8usize), setup = setup_native_1ca85e3d6e626688)]
    #[bench::newline_run(args = (9usize), setup = setup_native_1ca85e3d6e626688)]
    #[bench::alternating(args = (10usize), setup = setup_native_1ca85e3d6e626688)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_1ca85e3d6e626688)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_1ca85e3d6e626688)]
    fn native_1ca85e3d6e626688(input: support::Input) -> usize {
        let result = native_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_1ca85e3d6e626688"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1ca85e3d6e626688(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1CA85E3D6E626688,
        GROUP_NAME,
        "count_rust_a_za_z0_9_1ca85e3d6e626688"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1ca85e3d6e626688)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1ca85e3d6e626688)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1ca85e3d6e626688)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1ca85e3d6e626688)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1ca85e3d6e626688)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1ca85e3d6e626688)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1ca85e3d6e626688)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1ca85e3d6e626688)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1ca85e3d6e626688)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1ca85e3d6e626688)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1ca85e3d6e626688)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1ca85e3d6e626688)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1ca85e3d6e626688)]
    fn rust_1ca85e3d6e626688(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1ca85e3d6e626688"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1ca85e3d6e626688(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1CA85E3D6E626688,
        GROUP_NAME,
        "count_rust_a_za_z0_9_1ca85e3d6e626688"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1ca85e3d6e626688)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1ca85e3d6e626688)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1ca85e3d6e626688)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1ca85e3d6e626688)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1ca85e3d6e626688)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1ca85e3d6e626688)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1ca85e3d6e626688)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1ca85e3d6e626688)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1ca85e3d6e626688)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1ca85e3d6e626688)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1ca85e3d6e626688)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1ca85e3d6e626688)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1ca85e3d6e626688)]
    fn reference_1ca85e3d6e626688(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1ca85e3d6e626688"
        );
        std::hint::black_box(result)
    }
    fn setup_native_43b4ebfc4ddcafea(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_43B4EBFC4DDCAFEA,
        GROUP_NAME,
        "count_pcre_a_z0_9_43b4ebfc4ddcafea"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_43b4ebfc4ddcafea)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_43b4ebfc4ddcafea)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_43b4ebfc4ddcafea)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_43b4ebfc4ddcafea)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_43b4ebfc4ddcafea)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_43b4ebfc4ddcafea)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_43b4ebfc4ddcafea)]
    #[bench::zero_run(args = (7usize), setup = setup_native_43b4ebfc4ddcafea)]
    #[bench::space_run(args = (8usize), setup = setup_native_43b4ebfc4ddcafea)]
    #[bench::newline_run(args = (9usize), setup = setup_native_43b4ebfc4ddcafea)]
    #[bench::alternating(args = (10usize), setup = setup_native_43b4ebfc4ddcafea)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_43b4ebfc4ddcafea)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_43b4ebfc4ddcafea)]
    fn native_43b4ebfc4ddcafea(input: support::Input) -> usize {
        let result = native_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_43b4ebfc4ddcafea"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_43b4ebfc4ddcafea(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_43B4EBFC4DDCAFEA,
        GROUP_NAME,
        "count_rust_a_z0_9_43b4ebfc4ddcafea"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_43b4ebfc4ddcafea)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_43b4ebfc4ddcafea)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_43b4ebfc4ddcafea)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_43b4ebfc4ddcafea)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_43b4ebfc4ddcafea)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_43b4ebfc4ddcafea)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_43b4ebfc4ddcafea)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_43b4ebfc4ddcafea)]
    #[bench::space_run(args = (8usize), setup = setup_rust_43b4ebfc4ddcafea)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_43b4ebfc4ddcafea)]
    #[bench::alternating(args = (10usize), setup = setup_rust_43b4ebfc4ddcafea)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_43b4ebfc4ddcafea)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_43b4ebfc4ddcafea)]
    fn rust_43b4ebfc4ddcafea(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_43b4ebfc4ddcafea"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_43b4ebfc4ddcafea(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_43B4EBFC4DDCAFEA,
        GROUP_NAME,
        "count_rust_a_z0_9_43b4ebfc4ddcafea"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_43b4ebfc4ddcafea)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_43b4ebfc4ddcafea)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_43b4ebfc4ddcafea)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_43b4ebfc4ddcafea)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_43b4ebfc4ddcafea)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_43b4ebfc4ddcafea)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_43b4ebfc4ddcafea)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_43b4ebfc4ddcafea)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_43b4ebfc4ddcafea)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_43b4ebfc4ddcafea)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_43b4ebfc4ddcafea)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_43b4ebfc4ddcafea)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_43b4ebfc4ddcafea)]
    fn reference_43b4ebfc4ddcafea(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_43b4ebfc4ddcafea"
        );
        std::hint::black_box(result)
    }
    fn setup_native_4620226995ab99d3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_4620226995AB99D3,
        GROUP_NAME,
        "count_pcre_nlcnlc_0_9_4620226995ab99d3"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_4620226995ab99d3)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_4620226995ab99d3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_4620226995ab99d3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_4620226995ab99d3)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_4620226995ab99d3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_4620226995ab99d3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_4620226995ab99d3)]
    #[bench::zero_run(args = (7usize), setup = setup_native_4620226995ab99d3)]
    #[bench::space_run(args = (8usize), setup = setup_native_4620226995ab99d3)]
    #[bench::newline_run(args = (9usize), setup = setup_native_4620226995ab99d3)]
    #[bench::alternating(args = (10usize), setup = setup_native_4620226995ab99d3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_4620226995ab99d3)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_4620226995ab99d3)]
    fn native_4620226995ab99d3(input: support::Input) -> usize {
        let result = native_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_4620226995ab99d3"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4620226995ab99d3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4620226995AB99D3,
        GROUP_NAME,
        "count_rust_nlcnlc_0_9_4620226995ab99d3"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4620226995ab99d3)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4620226995ab99d3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4620226995ab99d3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4620226995ab99d3)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4620226995ab99d3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4620226995ab99d3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4620226995ab99d3)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4620226995ab99d3)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4620226995ab99d3)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4620226995ab99d3)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4620226995ab99d3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4620226995ab99d3)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4620226995ab99d3)]
    fn rust_4620226995ab99d3(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4620226995ab99d3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4620226995ab99d3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4620226995AB99D3,
        GROUP_NAME,
        "count_rust_nlcnlc_0_9_4620226995ab99d3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4620226995ab99d3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4620226995ab99d3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4620226995ab99d3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4620226995ab99d3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4620226995ab99d3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4620226995ab99d3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4620226995ab99d3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4620226995ab99d3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4620226995ab99d3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4620226995ab99d3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4620226995ab99d3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4620226995ab99d3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4620226995ab99d3)]
    fn reference_4620226995ab99d3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4620226995ab99d3"
        );
        std::hint::black_box(result)
    }
    fn setup_native_48c773ebc8776cec(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_48C773EBC8776CEC,
        GROUP_NAME,
        "count_pcre_a_z0_9_48c773ebc8776cec"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_48c773ebc8776cec)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_48c773ebc8776cec)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_48c773ebc8776cec)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_48c773ebc8776cec)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_48c773ebc8776cec)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_48c773ebc8776cec)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_48c773ebc8776cec)]
    #[bench::zero_run(args = (7usize), setup = setup_native_48c773ebc8776cec)]
    #[bench::space_run(args = (8usize), setup = setup_native_48c773ebc8776cec)]
    #[bench::newline_run(args = (9usize), setup = setup_native_48c773ebc8776cec)]
    #[bench::alternating(args = (10usize), setup = setup_native_48c773ebc8776cec)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_48c773ebc8776cec)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_48c773ebc8776cec)]
    fn native_48c773ebc8776cec(input: support::Input) -> usize {
        let result = native_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_48c773ebc8776cec"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_48c773ebc8776cec(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_48C773EBC8776CEC,
        GROUP_NAME,
        "count_rust_a_z0_9_48c773ebc8776cec"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_48c773ebc8776cec)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_48c773ebc8776cec)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_48c773ebc8776cec)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_48c773ebc8776cec)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_48c773ebc8776cec)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_48c773ebc8776cec)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_48c773ebc8776cec)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_48c773ebc8776cec)]
    #[bench::space_run(args = (8usize), setup = setup_rust_48c773ebc8776cec)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_48c773ebc8776cec)]
    #[bench::alternating(args = (10usize), setup = setup_rust_48c773ebc8776cec)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_48c773ebc8776cec)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_48c773ebc8776cec)]
    fn rust_48c773ebc8776cec(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_48c773ebc8776cec"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_48c773ebc8776cec(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_48C773EBC8776CEC,
        GROUP_NAME,
        "count_rust_a_z0_9_48c773ebc8776cec"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_48c773ebc8776cec)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_48c773ebc8776cec)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_48c773ebc8776cec)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_48c773ebc8776cec)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_48c773ebc8776cec)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_48c773ebc8776cec)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_48c773ebc8776cec)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_48c773ebc8776cec)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_48c773ebc8776cec)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_48c773ebc8776cec)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_48c773ebc8776cec)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_48c773ebc8776cec)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_48c773ebc8776cec)]
    fn reference_48c773ebc8776cec(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_48c773ebc8776cec"
        );
        std::hint::black_box(result)
    }
    fn setup_native_4c80e1f672aa6e42(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_4C80E1F672AA6E42,
        GROUP_NAME,
        "count_pcre_a_z0_9_4c80e1f672aa6e42"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_4c80e1f672aa6e42)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_4c80e1f672aa6e42)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_4c80e1f672aa6e42)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_4c80e1f672aa6e42)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_4c80e1f672aa6e42)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_4c80e1f672aa6e42)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_4c80e1f672aa6e42)]
    #[bench::zero_run(args = (7usize), setup = setup_native_4c80e1f672aa6e42)]
    #[bench::space_run(args = (8usize), setup = setup_native_4c80e1f672aa6e42)]
    #[bench::newline_run(args = (9usize), setup = setup_native_4c80e1f672aa6e42)]
    #[bench::alternating(args = (10usize), setup = setup_native_4c80e1f672aa6e42)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_4c80e1f672aa6e42)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_4c80e1f672aa6e42)]
    fn native_4c80e1f672aa6e42(input: support::Input) -> usize {
        let result = native_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_4c80e1f672aa6e42"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4c80e1f672aa6e42(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4C80E1F672AA6E42,
        GROUP_NAME,
        "count_rust_a_z0_9_4c80e1f672aa6e42"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4c80e1f672aa6e42)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4c80e1f672aa6e42)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4c80e1f672aa6e42)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4c80e1f672aa6e42)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4c80e1f672aa6e42)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4c80e1f672aa6e42)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4c80e1f672aa6e42)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4c80e1f672aa6e42)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4c80e1f672aa6e42)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4c80e1f672aa6e42)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4c80e1f672aa6e42)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4c80e1f672aa6e42)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4c80e1f672aa6e42)]
    fn rust_4c80e1f672aa6e42(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4c80e1f672aa6e42"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4c80e1f672aa6e42(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4C80E1F672AA6E42,
        GROUP_NAME,
        "count_rust_a_z0_9_4c80e1f672aa6e42"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4c80e1f672aa6e42)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4c80e1f672aa6e42)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4c80e1f672aa6e42)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4c80e1f672aa6e42)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4c80e1f672aa6e42)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4c80e1f672aa6e42)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4c80e1f672aa6e42)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4c80e1f672aa6e42)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4c80e1f672aa6e42)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4c80e1f672aa6e42)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4c80e1f672aa6e42)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4c80e1f672aa6e42)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4c80e1f672aa6e42)]
    fn reference_4c80e1f672aa6e42(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4c80e1f672aa6e42"
        );
        std::hint::black_box(result)
    }
    fn setup_native_52417ff380e7b7a5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_52417FF380E7B7A5,
        GROUP_NAME,
        "count_pcre_a_za_z_52417ff380e7b7a5"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_52417ff380e7b7a5)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_52417ff380e7b7a5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_52417ff380e7b7a5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_52417ff380e7b7a5)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_52417ff380e7b7a5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_52417ff380e7b7a5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_52417ff380e7b7a5)]
    #[bench::zero_run(args = (7usize), setup = setup_native_52417ff380e7b7a5)]
    #[bench::space_run(args = (8usize), setup = setup_native_52417ff380e7b7a5)]
    #[bench::newline_run(args = (9usize), setup = setup_native_52417ff380e7b7a5)]
    #[bench::alternating(args = (10usize), setup = setup_native_52417ff380e7b7a5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_52417ff380e7b7a5)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_52417ff380e7b7a5)]
    fn native_52417ff380e7b7a5(input: support::Input) -> usize {
        let result = native_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_52417ff380e7b7a5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_52417ff380e7b7a5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_52417FF380E7B7A5,
        GROUP_NAME,
        "count_rust_a_za_z_52417ff380e7b7a5"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_52417ff380e7b7a5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_52417ff380e7b7a5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_52417ff380e7b7a5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_52417ff380e7b7a5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_52417ff380e7b7a5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_52417ff380e7b7a5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_52417ff380e7b7a5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_52417ff380e7b7a5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_52417ff380e7b7a5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_52417ff380e7b7a5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_52417ff380e7b7a5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_52417ff380e7b7a5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_52417ff380e7b7a5)]
    fn rust_52417ff380e7b7a5(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_52417ff380e7b7a5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_52417ff380e7b7a5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_52417FF380E7B7A5,
        GROUP_NAME,
        "count_rust_a_za_z_52417ff380e7b7a5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_52417ff380e7b7a5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_52417ff380e7b7a5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_52417ff380e7b7a5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_52417ff380e7b7a5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_52417ff380e7b7a5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_52417ff380e7b7a5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_52417ff380e7b7a5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_52417ff380e7b7a5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_52417ff380e7b7a5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_52417ff380e7b7a5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_52417ff380e7b7a5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_52417ff380e7b7a5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_52417ff380e7b7a5)]
    fn reference_52417ff380e7b7a5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_52417ff380e7b7a5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5554053318bb3586(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5554053318BB3586,
        GROUP_NAME,
        "count_rust_a_a_za_z0_5554053318bb3586"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5554053318bb3586)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5554053318bb3586)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5554053318bb3586)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5554053318bb3586)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5554053318bb3586)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5554053318bb3586)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5554053318bb3586)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5554053318bb3586)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5554053318bb3586)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5554053318bb3586)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5554053318bb3586)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5554053318bb3586)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5554053318bb3586)]
    fn rust_5554053318bb3586(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5554053318bb3586"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5554053318bb3586(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5554053318BB3586,
        GROUP_NAME,
        "count_rust_a_a_za_z0_5554053318bb3586"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5554053318bb3586)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5554053318bb3586)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5554053318bb3586)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5554053318bb3586)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5554053318bb3586)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5554053318bb3586)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5554053318bb3586)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5554053318bb3586)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5554053318bb3586)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5554053318bb3586)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5554053318bb3586)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5554053318bb3586)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5554053318bb3586)]
    fn reference_5554053318bb3586(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5554053318bb3586"
        );
        std::hint::black_box(result)
    }
    fn setup_native_6bd7aadb80fe3545(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_6BD7AADB80FE3545,
        GROUP_NAME,
        "count_pcre_a_za_z0_9_6bd7aadb80fe3545"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_6bd7aadb80fe3545)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_6bd7aadb80fe3545)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_6bd7aadb80fe3545)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_6bd7aadb80fe3545)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_6bd7aadb80fe3545)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_6bd7aadb80fe3545)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_6bd7aadb80fe3545)]
    #[bench::zero_run(args = (7usize), setup = setup_native_6bd7aadb80fe3545)]
    #[bench::space_run(args = (8usize), setup = setup_native_6bd7aadb80fe3545)]
    #[bench::newline_run(args = (9usize), setup = setup_native_6bd7aadb80fe3545)]
    #[bench::alternating(args = (10usize), setup = setup_native_6bd7aadb80fe3545)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_6bd7aadb80fe3545)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_6bd7aadb80fe3545)]
    fn native_6bd7aadb80fe3545(input: support::Input) -> usize {
        let result = native_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_6bd7aadb80fe3545"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6bd7aadb80fe3545(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6BD7AADB80FE3545,
        GROUP_NAME,
        "count_rust_a_za_z0_9_6bd7aadb80fe3545"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6bd7aadb80fe3545)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6bd7aadb80fe3545)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6bd7aadb80fe3545)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6bd7aadb80fe3545)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6bd7aadb80fe3545)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6bd7aadb80fe3545)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6bd7aadb80fe3545)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6bd7aadb80fe3545)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6bd7aadb80fe3545)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6bd7aadb80fe3545)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6bd7aadb80fe3545)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6bd7aadb80fe3545)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6bd7aadb80fe3545)]
    fn rust_6bd7aadb80fe3545(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6bd7aadb80fe3545"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6bd7aadb80fe3545(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6BD7AADB80FE3545,
        GROUP_NAME,
        "count_rust_a_za_z0_9_6bd7aadb80fe3545"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6bd7aadb80fe3545)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6bd7aadb80fe3545)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6bd7aadb80fe3545)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6bd7aadb80fe3545)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6bd7aadb80fe3545)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6bd7aadb80fe3545)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6bd7aadb80fe3545)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6bd7aadb80fe3545)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6bd7aadb80fe3545)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6bd7aadb80fe3545)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6bd7aadb80fe3545)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6bd7aadb80fe3545)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6bd7aadb80fe3545)]
    fn reference_6bd7aadb80fe3545(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6bd7aadb80fe3545"
        );
        std::hint::black_box(result)
    }
    fn setup_native_6d0cc117be68d357(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_6D0CC117BE68D357,
        GROUP_NAME,
        "count_pcre_0_9a_z_6d0cc117be68d357"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_6d0cc117be68d357)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_6d0cc117be68d357)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_6d0cc117be68d357)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_6d0cc117be68d357)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_6d0cc117be68d357)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_6d0cc117be68d357)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_6d0cc117be68d357)]
    #[bench::zero_run(args = (7usize), setup = setup_native_6d0cc117be68d357)]
    #[bench::space_run(args = (8usize), setup = setup_native_6d0cc117be68d357)]
    #[bench::newline_run(args = (9usize), setup = setup_native_6d0cc117be68d357)]
    #[bench::alternating(args = (10usize), setup = setup_native_6d0cc117be68d357)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_6d0cc117be68d357)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_6d0cc117be68d357)]
    fn native_6d0cc117be68d357(input: support::Input) -> usize {
        let result = native_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_6d0cc117be68d357"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6d0cc117be68d357(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6D0CC117BE68D357,
        GROUP_NAME,
        "count_rust_0_9a_z_6d0cc117be68d357"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6d0cc117be68d357)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6d0cc117be68d357)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6d0cc117be68d357)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6d0cc117be68d357)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6d0cc117be68d357)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6d0cc117be68d357)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6d0cc117be68d357)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6d0cc117be68d357)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6d0cc117be68d357)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6d0cc117be68d357)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6d0cc117be68d357)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6d0cc117be68d357)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6d0cc117be68d357)]
    fn rust_6d0cc117be68d357(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6d0cc117be68d357"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6d0cc117be68d357(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6D0CC117BE68D357,
        GROUP_NAME,
        "count_rust_0_9a_z_6d0cc117be68d357"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6d0cc117be68d357)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6d0cc117be68d357)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6d0cc117be68d357)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6d0cc117be68d357)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6d0cc117be68d357)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6d0cc117be68d357)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6d0cc117be68d357)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6d0cc117be68d357)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6d0cc117be68d357)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6d0cc117be68d357)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6d0cc117be68d357)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6d0cc117be68d357)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6d0cc117be68d357)]
    fn reference_6d0cc117be68d357(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6d0cc117be68d357"
        );
        std::hint::black_box(result)
    }
    fn setup_native_6d570b1f1a16a827(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_6D570B1F1A16A827,
        GROUP_NAME,
        "count_pcre_a_za_z_6d570b1f1a16a827"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_6d570b1f1a16a827)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_6d570b1f1a16a827)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_6d570b1f1a16a827)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_6d570b1f1a16a827)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_6d570b1f1a16a827)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_6d570b1f1a16a827)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_6d570b1f1a16a827)]
    #[bench::zero_run(args = (7usize), setup = setup_native_6d570b1f1a16a827)]
    #[bench::space_run(args = (8usize), setup = setup_native_6d570b1f1a16a827)]
    #[bench::newline_run(args = (9usize), setup = setup_native_6d570b1f1a16a827)]
    #[bench::alternating(args = (10usize), setup = setup_native_6d570b1f1a16a827)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_6d570b1f1a16a827)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_6d570b1f1a16a827)]
    fn native_6d570b1f1a16a827(input: support::Input) -> usize {
        let result = native_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_6d570b1f1a16a827"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6d570b1f1a16a827(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6D570B1F1A16A827,
        GROUP_NAME,
        "count_rust_a_za_z_6d570b1f1a16a827"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6d570b1f1a16a827)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6d570b1f1a16a827)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6d570b1f1a16a827)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6d570b1f1a16a827)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6d570b1f1a16a827)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6d570b1f1a16a827)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6d570b1f1a16a827)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6d570b1f1a16a827)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6d570b1f1a16a827)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6d570b1f1a16a827)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6d570b1f1a16a827)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6d570b1f1a16a827)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6d570b1f1a16a827)]
    fn rust_6d570b1f1a16a827(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6d570b1f1a16a827"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6d570b1f1a16a827(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6D570B1F1A16A827,
        GROUP_NAME,
        "count_rust_a_za_z_6d570b1f1a16a827"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6d570b1f1a16a827)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6d570b1f1a16a827)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6d570b1f1a16a827)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6d570b1f1a16a827)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6d570b1f1a16a827)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6d570b1f1a16a827)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6d570b1f1a16a827)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6d570b1f1a16a827)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6d570b1f1a16a827)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6d570b1f1a16a827)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6d570b1f1a16a827)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6d570b1f1a16a827)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6d570b1f1a16a827)]
    fn reference_6d570b1f1a16a827(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6d570b1f1a16a827"
        );
        std::hint::black_box(result)
    }
    fn setup_native_700f2bfa22385a4f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_700F2BFA22385A4F,
        GROUP_NAME,
        "count_pcre_a_z0_9_700f2bfa22385a4f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_700f2bfa22385a4f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_700f2bfa22385a4f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_700f2bfa22385a4f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_700f2bfa22385a4f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_700f2bfa22385a4f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_700f2bfa22385a4f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_700f2bfa22385a4f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_700f2bfa22385a4f)]
    #[bench::space_run(args = (8usize), setup = setup_native_700f2bfa22385a4f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_700f2bfa22385a4f)]
    #[bench::alternating(args = (10usize), setup = setup_native_700f2bfa22385a4f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_700f2bfa22385a4f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_700f2bfa22385a4f)]
    fn native_700f2bfa22385a4f(input: support::Input) -> usize {
        let result = native_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_700f2bfa22385a4f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_700f2bfa22385a4f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_700F2BFA22385A4F,
        GROUP_NAME,
        "count_rust_a_z0_9_700f2bfa22385a4f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_700f2bfa22385a4f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_700f2bfa22385a4f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_700f2bfa22385a4f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_700f2bfa22385a4f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_700f2bfa22385a4f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_700f2bfa22385a4f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_700f2bfa22385a4f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_700f2bfa22385a4f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_700f2bfa22385a4f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_700f2bfa22385a4f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_700f2bfa22385a4f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_700f2bfa22385a4f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_700f2bfa22385a4f)]
    fn rust_700f2bfa22385a4f(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_700f2bfa22385a4f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_700f2bfa22385a4f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_700F2BFA22385A4F,
        GROUP_NAME,
        "count_rust_a_z0_9_700f2bfa22385a4f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_700f2bfa22385a4f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_700f2bfa22385a4f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_700f2bfa22385a4f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_700f2bfa22385a4f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_700f2bfa22385a4f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_700f2bfa22385a4f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_700f2bfa22385a4f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_700f2bfa22385a4f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_700f2bfa22385a4f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_700f2bfa22385a4f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_700f2bfa22385a4f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_700f2bfa22385a4f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_700f2bfa22385a4f)]
    fn reference_700f2bfa22385a4f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_700f2bfa22385a4f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7d9f68e710c06f08(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7D9F68E710C06F08,
        GROUP_NAME,
        "count_rust_a_a_za_z0_7d9f68e710c06f08"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7d9f68e710c06f08)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7d9f68e710c06f08)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7d9f68e710c06f08)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7d9f68e710c06f08)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7d9f68e710c06f08)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7d9f68e710c06f08)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7d9f68e710c06f08)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7d9f68e710c06f08)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7d9f68e710c06f08)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7d9f68e710c06f08)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7d9f68e710c06f08)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7d9f68e710c06f08)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7d9f68e710c06f08)]
    fn rust_7d9f68e710c06f08(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7d9f68e710c06f08"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7d9f68e710c06f08(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7D9F68E710C06F08,
        GROUP_NAME,
        "count_rust_a_a_za_z0_7d9f68e710c06f08"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7d9f68e710c06f08)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7d9f68e710c06f08)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7d9f68e710c06f08)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7d9f68e710c06f08)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7d9f68e710c06f08)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7d9f68e710c06f08)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7d9f68e710c06f08)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7d9f68e710c06f08)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7d9f68e710c06f08)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7d9f68e710c06f08)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7d9f68e710c06f08)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7d9f68e710c06f08)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7d9f68e710c06f08)]
    fn reference_7d9f68e710c06f08(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7d9f68e710c06f08"
        );
        std::hint::black_box(result)
    }
    fn setup_native_8100f080115b8057(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_8100F080115B8057,
        GROUP_NAME,
        "count_pcre_a_za_z0_9_8100f080115b8057"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_8100f080115b8057)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_8100f080115b8057)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_8100f080115b8057)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_8100f080115b8057)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_8100f080115b8057)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_8100f080115b8057)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_8100f080115b8057)]
    #[bench::zero_run(args = (7usize), setup = setup_native_8100f080115b8057)]
    #[bench::space_run(args = (8usize), setup = setup_native_8100f080115b8057)]
    #[bench::newline_run(args = (9usize), setup = setup_native_8100f080115b8057)]
    #[bench::alternating(args = (10usize), setup = setup_native_8100f080115b8057)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_8100f080115b8057)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_8100f080115b8057)]
    fn native_8100f080115b8057(input: support::Input) -> usize {
        let result = native_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_8100f080115b8057"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8100f080115b8057(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8100F080115B8057,
        GROUP_NAME,
        "count_rust_a_za_z0_9_8100f080115b8057"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8100f080115b8057)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8100f080115b8057)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8100f080115b8057)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8100f080115b8057)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8100f080115b8057)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8100f080115b8057)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8100f080115b8057)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8100f080115b8057)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8100f080115b8057)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8100f080115b8057)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8100f080115b8057)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8100f080115b8057)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8100f080115b8057)]
    fn rust_8100f080115b8057(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8100f080115b8057"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8100f080115b8057(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8100F080115B8057,
        GROUP_NAME,
        "count_rust_a_za_z0_9_8100f080115b8057"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8100f080115b8057)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8100f080115b8057)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8100f080115b8057)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8100f080115b8057)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8100f080115b8057)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8100f080115b8057)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8100f080115b8057)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8100f080115b8057)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8100f080115b8057)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8100f080115b8057)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8100f080115b8057)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8100f080115b8057)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8100f080115b8057)]
    fn reference_8100f080115b8057(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8100f080115b8057"
        );
        std::hint::black_box(result)
    }
    fn setup_native_871ea4142d241254(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_871EA4142D241254,
        GROUP_NAME,
        "count_pcre_a_z0_9_871ea4142d241254"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_871ea4142d241254)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_871ea4142d241254)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_871ea4142d241254)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_871ea4142d241254)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_871ea4142d241254)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_871ea4142d241254)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_871ea4142d241254)]
    #[bench::zero_run(args = (7usize), setup = setup_native_871ea4142d241254)]
    #[bench::space_run(args = (8usize), setup = setup_native_871ea4142d241254)]
    #[bench::newline_run(args = (9usize), setup = setup_native_871ea4142d241254)]
    #[bench::alternating(args = (10usize), setup = setup_native_871ea4142d241254)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_871ea4142d241254)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_871ea4142d241254)]
    fn native_871ea4142d241254(input: support::Input) -> usize {
        let result = native_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_871ea4142d241254"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_871ea4142d241254(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_871EA4142D241254,
        GROUP_NAME,
        "count_rust_a_z0_9_871ea4142d241254"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_871ea4142d241254)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_871ea4142d241254)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_871ea4142d241254)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_871ea4142d241254)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_871ea4142d241254)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_871ea4142d241254)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_871ea4142d241254)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_871ea4142d241254)]
    #[bench::space_run(args = (8usize), setup = setup_rust_871ea4142d241254)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_871ea4142d241254)]
    #[bench::alternating(args = (10usize), setup = setup_rust_871ea4142d241254)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_871ea4142d241254)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_871ea4142d241254)]
    fn rust_871ea4142d241254(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_871ea4142d241254"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_871ea4142d241254(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_871EA4142D241254,
        GROUP_NAME,
        "count_rust_a_z0_9_871ea4142d241254"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_871ea4142d241254)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_871ea4142d241254)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_871ea4142d241254)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_871ea4142d241254)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_871ea4142d241254)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_871ea4142d241254)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_871ea4142d241254)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_871ea4142d241254)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_871ea4142d241254)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_871ea4142d241254)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_871ea4142d241254)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_871ea4142d241254)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_871ea4142d241254)]
    fn reference_871ea4142d241254(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_871ea4142d241254"
        );
        std::hint::black_box(result)
    }
    fn setup_native_8e38ddbc04c71d7d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_8E38DDBC04C71D7D,
        GROUP_NAME,
        "count_pcre_a_za_z0_9_8e38ddbc04c71d7d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_8e38ddbc04c71d7d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_8e38ddbc04c71d7d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_8e38ddbc04c71d7d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_8e38ddbc04c71d7d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_8e38ddbc04c71d7d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_8e38ddbc04c71d7d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_8e38ddbc04c71d7d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_8e38ddbc04c71d7d)]
    #[bench::space_run(args = (8usize), setup = setup_native_8e38ddbc04c71d7d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_8e38ddbc04c71d7d)]
    #[bench::alternating(args = (10usize), setup = setup_native_8e38ddbc04c71d7d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_8e38ddbc04c71d7d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_8e38ddbc04c71d7d)]
    fn native_8e38ddbc04c71d7d(input: support::Input) -> usize {
        let result = native_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_8e38ddbc04c71d7d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8e38ddbc04c71d7d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8E38DDBC04C71D7D,
        GROUP_NAME,
        "count_rust_a_za_z0_9_8e38ddbc04c71d7d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8e38ddbc04c71d7d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8e38ddbc04c71d7d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8e38ddbc04c71d7d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8e38ddbc04c71d7d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8e38ddbc04c71d7d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8e38ddbc04c71d7d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8e38ddbc04c71d7d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8e38ddbc04c71d7d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8e38ddbc04c71d7d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8e38ddbc04c71d7d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8e38ddbc04c71d7d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8e38ddbc04c71d7d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8e38ddbc04c71d7d)]
    fn rust_8e38ddbc04c71d7d(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8e38ddbc04c71d7d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8e38ddbc04c71d7d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8E38DDBC04C71D7D,
        GROUP_NAME,
        "count_rust_a_za_z0_9_8e38ddbc04c71d7d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8e38ddbc04c71d7d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8e38ddbc04c71d7d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8e38ddbc04c71d7d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8e38ddbc04c71d7d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8e38ddbc04c71d7d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8e38ddbc04c71d7d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8e38ddbc04c71d7d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8e38ddbc04c71d7d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8e38ddbc04c71d7d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8e38ddbc04c71d7d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8e38ddbc04c71d7d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8e38ddbc04c71d7d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8e38ddbc04c71d7d)]
    fn reference_8e38ddbc04c71d7d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8e38ddbc04c71d7d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_98a08be00f930008(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_98A08BE00F930008,
        GROUP_NAME,
        "count_rust_a_a_za_z0_98a08be00f930008"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_98a08be00f930008)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_98a08be00f930008)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_98a08be00f930008)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_98a08be00f930008)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_98a08be00f930008)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_98a08be00f930008)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_98a08be00f930008)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_98a08be00f930008)]
    #[bench::space_run(args = (8usize), setup = setup_rust_98a08be00f930008)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_98a08be00f930008)]
    #[bench::alternating(args = (10usize), setup = setup_rust_98a08be00f930008)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_98a08be00f930008)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_98a08be00f930008)]
    fn rust_98a08be00f930008(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_98a08be00f930008"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_98a08be00f930008(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_98A08BE00F930008,
        GROUP_NAME,
        "count_rust_a_a_za_z0_98a08be00f930008"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_98a08be00f930008)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_98a08be00f930008)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_98a08be00f930008)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_98a08be00f930008)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_98a08be00f930008)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_98a08be00f930008)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_98a08be00f930008)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_98a08be00f930008)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_98a08be00f930008)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_98a08be00f930008)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_98a08be00f930008)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_98a08be00f930008)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_98a08be00f930008)]
    fn reference_98a08be00f930008(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_98a08be00f930008"
        );
        std::hint::black_box(result)
    }
    fn setup_native_9a2a7be6b7a2c471(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_9A2A7BE6B7A2C471,
        GROUP_NAME,
        "count_pcre_a_za_z_0_9a2a7be6b7a2c471"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_9a2a7be6b7a2c471)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_9a2a7be6b7a2c471)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_9a2a7be6b7a2c471)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_9a2a7be6b7a2c471)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_9a2a7be6b7a2c471)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_9a2a7be6b7a2c471)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_9a2a7be6b7a2c471)]
    #[bench::zero_run(args = (7usize), setup = setup_native_9a2a7be6b7a2c471)]
    #[bench::space_run(args = (8usize), setup = setup_native_9a2a7be6b7a2c471)]
    #[bench::newline_run(args = (9usize), setup = setup_native_9a2a7be6b7a2c471)]
    #[bench::alternating(args = (10usize), setup = setup_native_9a2a7be6b7a2c471)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_9a2a7be6b7a2c471)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_9a2a7be6b7a2c471)]
    fn native_9a2a7be6b7a2c471(input: support::Input) -> usize {
        let result = native_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_9a2a7be6b7a2c471"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9a2a7be6b7a2c471(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9A2A7BE6B7A2C471,
        GROUP_NAME,
        "count_rust_a_za_z_0_9a2a7be6b7a2c471"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9a2a7be6b7a2c471)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9a2a7be6b7a2c471)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9a2a7be6b7a2c471)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9a2a7be6b7a2c471)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9a2a7be6b7a2c471)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9a2a7be6b7a2c471)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9a2a7be6b7a2c471)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9a2a7be6b7a2c471)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9a2a7be6b7a2c471)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9a2a7be6b7a2c471)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9a2a7be6b7a2c471)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9a2a7be6b7a2c471)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9a2a7be6b7a2c471)]
    fn rust_9a2a7be6b7a2c471(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9a2a7be6b7a2c471"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9a2a7be6b7a2c471(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9A2A7BE6B7A2C471,
        GROUP_NAME,
        "count_rust_a_za_z_0_9a2a7be6b7a2c471"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9a2a7be6b7a2c471)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9a2a7be6b7a2c471)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9a2a7be6b7a2c471)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9a2a7be6b7a2c471)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9a2a7be6b7a2c471)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9a2a7be6b7a2c471)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9a2a7be6b7a2c471)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9a2a7be6b7a2c471)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9a2a7be6b7a2c471)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9a2a7be6b7a2c471)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9a2a7be6b7a2c471)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9a2a7be6b7a2c471)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9a2a7be6b7a2c471)]
    fn reference_9a2a7be6b7a2c471(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9a2a7be6b7a2c471"
        );
        std::hint::black_box(result)
    }
    fn setup_native_9c2abf058cd6c4b6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_9C2ABF058CD6C4B6,
        GROUP_NAME,
        "count_pcre_a_z0_9_9c2abf058cd6c4b6"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_9c2abf058cd6c4b6)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_9c2abf058cd6c4b6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_9c2abf058cd6c4b6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_9c2abf058cd6c4b6)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_9c2abf058cd6c4b6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_9c2abf058cd6c4b6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_9c2abf058cd6c4b6)]
    #[bench::zero_run(args = (7usize), setup = setup_native_9c2abf058cd6c4b6)]
    #[bench::space_run(args = (8usize), setup = setup_native_9c2abf058cd6c4b6)]
    #[bench::newline_run(args = (9usize), setup = setup_native_9c2abf058cd6c4b6)]
    #[bench::alternating(args = (10usize), setup = setup_native_9c2abf058cd6c4b6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_9c2abf058cd6c4b6)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_9c2abf058cd6c4b6)]
    fn native_9c2abf058cd6c4b6(input: support::Input) -> usize {
        let result = native_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_9c2abf058cd6c4b6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9c2abf058cd6c4b6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9C2ABF058CD6C4B6,
        GROUP_NAME,
        "count_rust_a_z0_9_9c2abf058cd6c4b6"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9c2abf058cd6c4b6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9c2abf058cd6c4b6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9c2abf058cd6c4b6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9c2abf058cd6c4b6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9c2abf058cd6c4b6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9c2abf058cd6c4b6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9c2abf058cd6c4b6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9c2abf058cd6c4b6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9c2abf058cd6c4b6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9c2abf058cd6c4b6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9c2abf058cd6c4b6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9c2abf058cd6c4b6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9c2abf058cd6c4b6)]
    fn rust_9c2abf058cd6c4b6(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9c2abf058cd6c4b6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9c2abf058cd6c4b6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9C2ABF058CD6C4B6,
        GROUP_NAME,
        "count_rust_a_z0_9_9c2abf058cd6c4b6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9c2abf058cd6c4b6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9c2abf058cd6c4b6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9c2abf058cd6c4b6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9c2abf058cd6c4b6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9c2abf058cd6c4b6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9c2abf058cd6c4b6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9c2abf058cd6c4b6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9c2abf058cd6c4b6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9c2abf058cd6c4b6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9c2abf058cd6c4b6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9c2abf058cd6c4b6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9c2abf058cd6c4b6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9c2abf058cd6c4b6)]
    fn reference_9c2abf058cd6c4b6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9c2abf058cd6c4b6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a3b1afee4b224d75(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A3B1AFEE4B224D75,
        GROUP_NAME,
        "count_rust_a_a_za_z_a3b1afee4b224d75"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a3b1afee4b224d75)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a3b1afee4b224d75)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a3b1afee4b224d75)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a3b1afee4b224d75)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a3b1afee4b224d75)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a3b1afee4b224d75)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a3b1afee4b224d75)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a3b1afee4b224d75)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a3b1afee4b224d75)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a3b1afee4b224d75)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a3b1afee4b224d75)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a3b1afee4b224d75)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a3b1afee4b224d75)]
    fn rust_a3b1afee4b224d75(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a3b1afee4b224d75"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a3b1afee4b224d75(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A3B1AFEE4B224D75,
        GROUP_NAME,
        "count_rust_a_a_za_z_a3b1afee4b224d75"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a3b1afee4b224d75)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a3b1afee4b224d75)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a3b1afee4b224d75)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a3b1afee4b224d75)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a3b1afee4b224d75)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a3b1afee4b224d75)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a3b1afee4b224d75)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a3b1afee4b224d75)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a3b1afee4b224d75)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a3b1afee4b224d75)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a3b1afee4b224d75)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a3b1afee4b224d75)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a3b1afee4b224d75)]
    fn reference_a3b1afee4b224d75(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a3b1afee4b224d75"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b026f38e74345dd6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B026F38E74345DD6,
        GROUP_NAME,
        "count_pcre_a_za_z0_9_b026f38e74345dd6"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b026f38e74345dd6)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b026f38e74345dd6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b026f38e74345dd6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b026f38e74345dd6)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b026f38e74345dd6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b026f38e74345dd6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b026f38e74345dd6)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b026f38e74345dd6)]
    #[bench::space_run(args = (8usize), setup = setup_native_b026f38e74345dd6)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b026f38e74345dd6)]
    #[bench::alternating(args = (10usize), setup = setup_native_b026f38e74345dd6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b026f38e74345dd6)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b026f38e74345dd6)]
    fn native_b026f38e74345dd6(input: support::Input) -> usize {
        let result = native_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b026f38e74345dd6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b026f38e74345dd6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B026F38E74345DD6,
        GROUP_NAME,
        "count_rust_a_za_z0_9_b026f38e74345dd6"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b026f38e74345dd6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b026f38e74345dd6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b026f38e74345dd6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b026f38e74345dd6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b026f38e74345dd6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b026f38e74345dd6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b026f38e74345dd6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b026f38e74345dd6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b026f38e74345dd6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b026f38e74345dd6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b026f38e74345dd6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b026f38e74345dd6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b026f38e74345dd6)]
    fn rust_b026f38e74345dd6(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b026f38e74345dd6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b026f38e74345dd6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B026F38E74345DD6,
        GROUP_NAME,
        "count_rust_a_za_z0_9_b026f38e74345dd6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b026f38e74345dd6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b026f38e74345dd6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b026f38e74345dd6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b026f38e74345dd6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b026f38e74345dd6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b026f38e74345dd6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b026f38e74345dd6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b026f38e74345dd6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b026f38e74345dd6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b026f38e74345dd6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b026f38e74345dd6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b026f38e74345dd6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b026f38e74345dd6)]
    fn reference_b026f38e74345dd6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b026f38e74345dd6"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b06f53212d7af60d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B06F53212D7AF60D,
        GROUP_NAME,
        "count_pcre_0_9a_f_40_b06f53212d7af60d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b06f53212d7af60d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b06f53212d7af60d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b06f53212d7af60d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b06f53212d7af60d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b06f53212d7af60d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b06f53212d7af60d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b06f53212d7af60d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b06f53212d7af60d)]
    #[bench::space_run(args = (8usize), setup = setup_native_b06f53212d7af60d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b06f53212d7af60d)]
    #[bench::alternating(args = (10usize), setup = setup_native_b06f53212d7af60d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b06f53212d7af60d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b06f53212d7af60d)]
    fn native_b06f53212d7af60d(input: support::Input) -> usize {
        let result = native_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b06f53212d7af60d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b06f53212d7af60d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B06F53212D7AF60D,
        GROUP_NAME,
        "count_rust_0_9a_f_40_b06f53212d7af60d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b06f53212d7af60d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b06f53212d7af60d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b06f53212d7af60d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b06f53212d7af60d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b06f53212d7af60d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b06f53212d7af60d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b06f53212d7af60d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b06f53212d7af60d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b06f53212d7af60d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b06f53212d7af60d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b06f53212d7af60d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b06f53212d7af60d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b06f53212d7af60d)]
    fn rust_b06f53212d7af60d(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b06f53212d7af60d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b06f53212d7af60d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B06F53212D7AF60D,
        GROUP_NAME,
        "count_rust_0_9a_f_40_b06f53212d7af60d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b06f53212d7af60d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b06f53212d7af60d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b06f53212d7af60d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b06f53212d7af60d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b06f53212d7af60d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b06f53212d7af60d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b06f53212d7af60d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b06f53212d7af60d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b06f53212d7af60d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b06f53212d7af60d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b06f53212d7af60d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b06f53212d7af60d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b06f53212d7af60d)]
    fn reference_b06f53212d7af60d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b06f53212d7af60d"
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
                criterion::BenchmarkId::new(NATIVE_0126F324AB257B64.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_0126f324ab257b64(regime);
                    bencher.iter(|| native_0126f324ab257b64(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0126F324AB257B64.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0126f324ab257b64(regime);
                    bencher.iter(|| rust_0126f324ab257b64(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0126F324AB257B64.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0126f324ab257b64(regime);
                    bencher.iter(|| reference_0126f324ab257b64(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_048F7929C7BE48B6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_048f7929c7be48b6(regime);
                    bencher.iter(|| native_048f7929c7be48b6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_048F7929C7BE48B6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_048f7929c7be48b6(regime);
                    bencher.iter(|| rust_048f7929c7be48b6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_048F7929C7BE48B6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_048f7929c7be48b6(regime);
                    bencher.iter(|| reference_048f7929c7be48b6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_062596603B6115D9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_062596603b6115d9(regime);
                    bencher.iter(|| rust_062596603b6115d9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_062596603B6115D9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_062596603b6115d9(regime);
                    bencher.iter(|| reference_062596603b6115d9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_0849E19CD30A21B2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_0849e19cd30a21b2(regime);
                    bencher.iter(|| native_0849e19cd30a21b2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0849E19CD30A21B2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0849e19cd30a21b2(regime);
                    bencher.iter(|| rust_0849e19cd30a21b2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0849E19CD30A21B2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0849e19cd30a21b2(regime);
                    bencher.iter(|| reference_0849e19cd30a21b2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_092B71ABAFDC214D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_092b71abafdc214d(regime);
                    bencher.iter(|| native_092b71abafdc214d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_092B71ABAFDC214D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_092b71abafdc214d(regime);
                    bencher.iter(|| rust_092b71abafdc214d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_092B71ABAFDC214D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_092b71abafdc214d(regime);
                    bencher.iter(|| reference_092b71abafdc214d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0AF9955DF4FCA459.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0af9955df4fca459(regime);
                    bencher.iter(|| rust_0af9955df4fca459(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0AF9955DF4FCA459.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0af9955df4fca459(regime);
                    bencher.iter(|| reference_0af9955df4fca459(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_0BD108BC175FA5B1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_0bd108bc175fa5b1(regime);
                    bencher.iter(|| native_0bd108bc175fa5b1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0BD108BC175FA5B1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0bd108bc175fa5b1(regime);
                    bencher.iter(|| rust_0bd108bc175fa5b1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0BD108BC175FA5B1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0bd108bc175fa5b1(regime);
                    bencher.iter(|| reference_0bd108bc175fa5b1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_0CB1B288D8557E3A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_0cb1b288d8557e3a(regime);
                    bencher.iter(|| native_0cb1b288d8557e3a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0CB1B288D8557E3A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0cb1b288d8557e3a(regime);
                    bencher.iter(|| rust_0cb1b288d8557e3a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0CB1B288D8557E3A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0cb1b288d8557e3a(regime);
                    bencher.iter(|| reference_0cb1b288d8557e3a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_11286C829C4EB25A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_11286c829c4eb25a(regime);
                    bencher.iter(|| native_11286c829c4eb25a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_11286C829C4EB25A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_11286c829c4eb25a(regime);
                    bencher.iter(|| rust_11286c829c4eb25a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_11286C829C4EB25A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_11286c829c4eb25a(regime);
                    bencher.iter(|| reference_11286c829c4eb25a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_197DD65084F629A0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_197dd65084f629a0(regime);
                    bencher.iter(|| native_197dd65084f629a0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_197DD65084F629A0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_197dd65084f629a0(regime);
                    bencher.iter(|| rust_197dd65084f629a0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_197DD65084F629A0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_197dd65084f629a0(regime);
                    bencher.iter(|| reference_197dd65084f629a0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_1A762E2F537FB623.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_1a762e2f537fb623(regime);
                    bencher.iter(|| native_1a762e2f537fb623(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1A762E2F537FB623.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1a762e2f537fb623(regime);
                    bencher.iter(|| rust_1a762e2f537fb623(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1A762E2F537FB623.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1a762e2f537fb623(regime);
                    bencher.iter(|| reference_1a762e2f537fb623(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_1CA85E3D6E626688.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_1ca85e3d6e626688(regime);
                    bencher.iter(|| native_1ca85e3d6e626688(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1CA85E3D6E626688.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1ca85e3d6e626688(regime);
                    bencher.iter(|| rust_1ca85e3d6e626688(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1CA85E3D6E626688.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1ca85e3d6e626688(regime);
                    bencher.iter(|| reference_1ca85e3d6e626688(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_43B4EBFC4DDCAFEA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_43b4ebfc4ddcafea(regime);
                    bencher.iter(|| native_43b4ebfc4ddcafea(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_43B4EBFC4DDCAFEA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_43b4ebfc4ddcafea(regime);
                    bencher.iter(|| rust_43b4ebfc4ddcafea(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_43B4EBFC4DDCAFEA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_43b4ebfc4ddcafea(regime);
                    bencher.iter(|| reference_43b4ebfc4ddcafea(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_4620226995AB99D3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_4620226995ab99d3(regime);
                    bencher.iter(|| native_4620226995ab99d3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4620226995AB99D3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4620226995ab99d3(regime);
                    bencher.iter(|| rust_4620226995ab99d3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4620226995AB99D3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4620226995ab99d3(regime);
                    bencher.iter(|| reference_4620226995ab99d3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_48C773EBC8776CEC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_48c773ebc8776cec(regime);
                    bencher.iter(|| native_48c773ebc8776cec(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_48C773EBC8776CEC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_48c773ebc8776cec(regime);
                    bencher.iter(|| rust_48c773ebc8776cec(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_48C773EBC8776CEC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_48c773ebc8776cec(regime);
                    bencher.iter(|| reference_48c773ebc8776cec(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_4C80E1F672AA6E42.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_4c80e1f672aa6e42(regime);
                    bencher.iter(|| native_4c80e1f672aa6e42(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4C80E1F672AA6E42.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4c80e1f672aa6e42(regime);
                    bencher.iter(|| rust_4c80e1f672aa6e42(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4C80E1F672AA6E42.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4c80e1f672aa6e42(regime);
                    bencher.iter(|| reference_4c80e1f672aa6e42(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_52417FF380E7B7A5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_52417ff380e7b7a5(regime);
                    bencher.iter(|| native_52417ff380e7b7a5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_52417FF380E7B7A5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_52417ff380e7b7a5(regime);
                    bencher.iter(|| rust_52417ff380e7b7a5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_52417FF380E7B7A5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_52417ff380e7b7a5(regime);
                    bencher.iter(|| reference_52417ff380e7b7a5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5554053318BB3586.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5554053318bb3586(regime);
                    bencher.iter(|| rust_5554053318bb3586(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5554053318BB3586.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5554053318bb3586(regime);
                    bencher.iter(|| reference_5554053318bb3586(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_6BD7AADB80FE3545.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_6bd7aadb80fe3545(regime);
                    bencher.iter(|| native_6bd7aadb80fe3545(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6BD7AADB80FE3545.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6bd7aadb80fe3545(regime);
                    bencher.iter(|| rust_6bd7aadb80fe3545(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6BD7AADB80FE3545.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6bd7aadb80fe3545(regime);
                    bencher.iter(|| reference_6bd7aadb80fe3545(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_6D0CC117BE68D357.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_6d0cc117be68d357(regime);
                    bencher.iter(|| native_6d0cc117be68d357(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6D0CC117BE68D357.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6d0cc117be68d357(regime);
                    bencher.iter(|| rust_6d0cc117be68d357(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6D0CC117BE68D357.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6d0cc117be68d357(regime);
                    bencher.iter(|| reference_6d0cc117be68d357(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_6D570B1F1A16A827.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_6d570b1f1a16a827(regime);
                    bencher.iter(|| native_6d570b1f1a16a827(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6D570B1F1A16A827.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6d570b1f1a16a827(regime);
                    bencher.iter(|| rust_6d570b1f1a16a827(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6D570B1F1A16A827.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6d570b1f1a16a827(regime);
                    bencher.iter(|| reference_6d570b1f1a16a827(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_700F2BFA22385A4F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_700f2bfa22385a4f(regime);
                    bencher.iter(|| native_700f2bfa22385a4f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_700F2BFA22385A4F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_700f2bfa22385a4f(regime);
                    bencher.iter(|| rust_700f2bfa22385a4f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_700F2BFA22385A4F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_700f2bfa22385a4f(regime);
                    bencher.iter(|| reference_700f2bfa22385a4f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7D9F68E710C06F08.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7d9f68e710c06f08(regime);
                    bencher.iter(|| rust_7d9f68e710c06f08(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7D9F68E710C06F08.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7d9f68e710c06f08(regime);
                    bencher.iter(|| reference_7d9f68e710c06f08(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_8100F080115B8057.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_8100f080115b8057(regime);
                    bencher.iter(|| native_8100f080115b8057(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8100F080115B8057.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8100f080115b8057(regime);
                    bencher.iter(|| rust_8100f080115b8057(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8100F080115B8057.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8100f080115b8057(regime);
                    bencher.iter(|| reference_8100f080115b8057(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_871EA4142D241254.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_871ea4142d241254(regime);
                    bencher.iter(|| native_871ea4142d241254(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_871EA4142D241254.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_871ea4142d241254(regime);
                    bencher.iter(|| rust_871ea4142d241254(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_871EA4142D241254.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_871ea4142d241254(regime);
                    bencher.iter(|| reference_871ea4142d241254(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_8E38DDBC04C71D7D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_8e38ddbc04c71d7d(regime);
                    bencher.iter(|| native_8e38ddbc04c71d7d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8E38DDBC04C71D7D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8e38ddbc04c71d7d(regime);
                    bencher.iter(|| rust_8e38ddbc04c71d7d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8E38DDBC04C71D7D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8e38ddbc04c71d7d(regime);
                    bencher.iter(|| reference_8e38ddbc04c71d7d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_98A08BE00F930008.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_98a08be00f930008(regime);
                    bencher.iter(|| rust_98a08be00f930008(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_98A08BE00F930008.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_98a08be00f930008(regime);
                    bencher.iter(|| reference_98a08be00f930008(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_9A2A7BE6B7A2C471.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_9a2a7be6b7a2c471(regime);
                    bencher.iter(|| native_9a2a7be6b7a2c471(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9A2A7BE6B7A2C471.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9a2a7be6b7a2c471(regime);
                    bencher.iter(|| rust_9a2a7be6b7a2c471(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9A2A7BE6B7A2C471.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9a2a7be6b7a2c471(regime);
                    bencher.iter(|| reference_9a2a7be6b7a2c471(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_9C2ABF058CD6C4B6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_9c2abf058cd6c4b6(regime);
                    bencher.iter(|| native_9c2abf058cd6c4b6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9C2ABF058CD6C4B6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9c2abf058cd6c4b6(regime);
                    bencher.iter(|| rust_9c2abf058cd6c4b6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9C2ABF058CD6C4B6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9c2abf058cd6c4b6(regime);
                    bencher.iter(|| reference_9c2abf058cd6c4b6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A3B1AFEE4B224D75.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a3b1afee4b224d75(regime);
                    bencher.iter(|| rust_a3b1afee4b224d75(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A3B1AFEE4B224D75.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a3b1afee4b224d75(regime);
                    bencher.iter(|| reference_a3b1afee4b224d75(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B026F38E74345DD6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b026f38e74345dd6(regime);
                    bencher.iter(|| native_b026f38e74345dd6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B026F38E74345DD6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b026f38e74345dd6(regime);
                    bencher.iter(|| rust_b026f38e74345dd6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B026F38E74345DD6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b026f38e74345dd6(regime);
                    bencher.iter(|| reference_b026f38e74345dd6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B06F53212D7AF60D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b06f53212d7af60d(regime);
                    bencher.iter(|| native_b06f53212d7af60d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B06F53212D7AF60D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b06f53212d7af60d(regime);
                    bencher.iter(|| rust_b06f53212d7af60d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B06F53212D7AF60D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b06f53212d7af60d(regime);
                    bencher.iter(|| reference_b06f53212d7af60d(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_0126F324AB257B64 , RUST_0126F324AB257B64 , REFERENCE_0126F324AB257B64 , NATIVE_048F7929C7BE48B6 , RUST_048F7929C7BE48B6 , REFERENCE_048F7929C7BE48B6 , RUST_062596603B6115D9 , REFERENCE_062596603B6115D9 , NATIVE_0849E19CD30A21B2 , RUST_0849E19CD30A21B2 , REFERENCE_0849E19CD30A21B2 , NATIVE_092B71ABAFDC214D , RUST_092B71ABAFDC214D , REFERENCE_092B71ABAFDC214D , RUST_0AF9955DF4FCA459 , REFERENCE_0AF9955DF4FCA459 , NATIVE_0BD108BC175FA5B1 , RUST_0BD108BC175FA5B1 , REFERENCE_0BD108BC175FA5B1 , NATIVE_0CB1B288D8557E3A , RUST_0CB1B288D8557E3A , REFERENCE_0CB1B288D8557E3A , NATIVE_11286C829C4EB25A , RUST_11286C829C4EB25A , REFERENCE_11286C829C4EB25A , NATIVE_197DD65084F629A0 , RUST_197DD65084F629A0 , REFERENCE_197DD65084F629A0 , NATIVE_1A762E2F537FB623 , RUST_1A762E2F537FB623 , REFERENCE_1A762E2F537FB623 , NATIVE_1CA85E3D6E626688 , RUST_1CA85E3D6E626688 , REFERENCE_1CA85E3D6E626688 , NATIVE_43B4EBFC4DDCAFEA , RUST_43B4EBFC4DDCAFEA , REFERENCE_43B4EBFC4DDCAFEA , NATIVE_4620226995AB99D3 , RUST_4620226995AB99D3 , REFERENCE_4620226995AB99D3 , NATIVE_48C773EBC8776CEC , RUST_48C773EBC8776CEC , REFERENCE_48C773EBC8776CEC , NATIVE_4C80E1F672AA6E42 , RUST_4C80E1F672AA6E42 , REFERENCE_4C80E1F672AA6E42 , NATIVE_52417FF380E7B7A5 , RUST_52417FF380E7B7A5 , REFERENCE_52417FF380E7B7A5 , RUST_5554053318BB3586 , REFERENCE_5554053318BB3586 , NATIVE_6BD7AADB80FE3545 , RUST_6BD7AADB80FE3545 , REFERENCE_6BD7AADB80FE3545 , NATIVE_6D0CC117BE68D357 , RUST_6D0CC117BE68D357 , REFERENCE_6D0CC117BE68D357 , NATIVE_6D570B1F1A16A827 , RUST_6D570B1F1A16A827 , REFERENCE_6D570B1F1A16A827 , NATIVE_700F2BFA22385A4F , RUST_700F2BFA22385A4F , REFERENCE_700F2BFA22385A4F , RUST_7D9F68E710C06F08 , REFERENCE_7D9F68E710C06F08 , NATIVE_8100F080115B8057 , RUST_8100F080115B8057 , REFERENCE_8100F080115B8057 , NATIVE_871EA4142D241254 , RUST_871EA4142D241254 , REFERENCE_871EA4142D241254 , NATIVE_8E38DDBC04C71D7D , RUST_8E38DDBC04C71D7D , REFERENCE_8E38DDBC04C71D7D , RUST_98A08BE00F930008 , REFERENCE_98A08BE00F930008 , NATIVE_9A2A7BE6B7A2C471 , RUST_9A2A7BE6B7A2C471 , REFERENCE_9A2A7BE6B7A2C471 , NATIVE_9C2ABF058CD6C4B6 , RUST_9C2ABF058CD6C4B6 , REFERENCE_9C2ABF058CD6C4B6 , RUST_A3B1AFEE4B224D75 , REFERENCE_A3B1AFEE4B224D75 , NATIVE_B026F38E74345DD6 , RUST_B026F38E74345DD6 , REFERENCE_B026F38E74345DD6 , NATIVE_B06F53212D7AF60D , RUST_B06F53212D7AF60D , REFERENCE_B06F53212D7AF60D] , } , } ,);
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
