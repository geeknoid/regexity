//! Count workloads for related pcre expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_pcre_repeat_ascii_anchored_007";
regexity::regex!(Native0, "^P([0-9]+)D$", dialect = Pcre);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "^P([0-9]+)D$", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(Native1, "^P([0-9]+)W$", dialect = Pcre);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "^P([0-9]+)W$", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(Native2, "^PT([0-9]+)H$", dialect = Pcre);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, "^PT([0-9]+)H$", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(Native3, "^\\|---LINE:([0-9]+)---\\|$", dialect = Pcre);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Rust3, "^\\|---LINE:([0-9]+)---\\|$", dialect = Rust);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(Native4, "^\"([a-zA-Z0-9._+=-]+)\"$", dialect = Pcre);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Rust4, "^\"([a-zA-Z0-9._+=-]+)\"$", dialect = Rust);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(Native5, "^#([0-9a-f]{3,8})$", dialect = Pcre);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Rust5, "^#([0-9a-f]{3,8})$", dialect = Rust);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(Native6, "^\\[([0-9]{2}):([0-9]{2})\\]$", dialect = Pcre);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Rust6, "^\\[([0-9]{2}):([0-9]{2})\\]$", dialect = Rust);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(Native7, "^<(?<pri>[0-9]{1,3})>", dialect = Pcre);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Rust7, "^<(?<pri>[0-9]{1,3})>", dialect = Rust);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(Native8, "^join([a-zA-Z]*?)Using$", dialect = Pcre);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Rust8, "^join([a-zA-Z]*?)Using$", dialect = Rust);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(Native9, "^\\(([ \\t]*)(void)([ \\t]*)\\)$", dialect = Pcre);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Rust9, "^\\(([ \\t]*)(void)([ \\t]*)\\)$", dialect = Rust);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(Native10, "\\A0[xX][0-9A-Fa-f]+\\z", dialect = Pcre);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Rust10, "\\A0[xX][0-9A-Fa-f]+\\z", dialect = Rust);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(Native11, "\\A0[oO][0-7]+\\z", dialect = Pcre);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Rust11, "\\A0[oO][0-7]+\\z", dialect = Rust);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(
    Native12,
    "^4[0-9AB][1-9A-HJ-NP-Za-km-z]{93}$",
    dialect = Pcre
);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Rust12, "^4[0-9AB][1-9A-HJ-NP-Za-km-z]{93}$", dialect = Rust);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(Native13, "^user-[1-9][0-9]*$", dialect = Pcre);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(Rust13, "^user-[1-9][0-9]*$", dialect = Rust);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(Native14, "^oc_field_[a-z][a-zA-Z0-9_]*$", dialect = Pcre);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(Rust14, "^oc_field_[a-z][a-zA-Z0-9_]*$", dialect = Rust);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(Native15, "^--[ -]\\r?\\n", dialect = Pcre);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Rust15, "^--[ -]\\r?\\n", dialect = Rust);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(Native16, "^on[a-z0-9_]+", dialect = Pcre);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(Rust16, "^on[a-z0-9_]+", dialect = Rust);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(Native17, "^SELECT[[:space:]]+", dialect = Pcre);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(Rust17, "^SELECT[[:space:]]+", dialect = Rust);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(Native18, "^w_[A-Za-z0-9_]+$", dialect = Pcre);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(Rust18, "^w_[A-Za-z0-9_]+$", dialect = Rust);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(Native19, "^data-[a-z0-9_-]+$", dialect = Pcre);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(Rust19, "^data-[a-z0-9_-]+$", dialect = Rust);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(Native20, "^CWE-[0-9]+$", dialect = Pcre);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(Rust20, "^CWE-[0-9]+$", dialect = Rust);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(Native21, "^collection_[0-9]+$", dialect = Pcre);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(Rust21, "^collection_[0-9]+$", dialect = Rust);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(Native22, "^--[a-zA-Z0-9-_]+$", dialect = Pcre);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(Rust22, "^--[a-zA-Z0-9-_]+$", dialect = Rust);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(Native23, "^::[A-Za-z0-9]+$", dialect = Pcre);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(Rust23, "^::[A-Za-z0-9]+$", dialect = Rust);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(Native24, "^mid:[0-9]+$", dialect = Pcre);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(Rust24, "^mid:[0-9]+$", dialect = Rust);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(Native25, "^0x[0-9a-f]+$", dialect = Pcre);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(Rust25, "^0x[0-9a-f]+$", dialect = Rust);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(
    Native26,
    "^\\[COPYUID [0-9]+ ([0-9,:]+) ([0-9,:]+)\\]",
    dialect = Pcre
);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(
    Rust26,
    "^\\[COPYUID [0-9]+ ([0-9,:]+) ([0-9,:]+)\\]",
    dialect = Rust
);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(
    Native27,
    "^\\* OK \\[COPYUID [0-9]+ ([0-9,:]+) ([0-9,:]+)\\]",
    dialect = Pcre
);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(
    Rust27,
    "^\\* OK \\[COPYUID [0-9]+ ([0-9,:]+) ([0-9,:]+)\\]",
    dialect = Rust
);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(Native28, "^\\[APPENDUID [0-9]+ ([0-9]+)\\]", dialect = Pcre);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(Rust28, "^\\[APPENDUID [0-9]+ ([0-9]+)\\]", dialect = Rust);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(Native29, "^HTTP\\/[0-9\\.]+ 200 ", dialect = Pcre);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(Rust29, "^HTTP\\/[0-9\\.]+ 200 ", dialect = Rust);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(Native30, "^@@ [0-9 ,+-]+ @@", dialect = Pcre);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(Rust30, "^@@ [0-9 ,+-]+ @@", dialect = Rust);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(Native31, "^data:[a-z\\/_-]+;base64,", dialect = Pcre);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(Rust31, "^data:[a-z\\/_-]+;base64,", dialect = Rust);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 10811usize,
        id: "4a9fecddcea76dbb",
        pattern: "^P([0-9]+)D$",
        engine: "PHP PCRE2",
        url: "https://github.com/MISP/MISP/blob/843b67445060e4da71ebf75cc4a9646c301f749d/app/Lib/Dashboard/Tools/CanonicalTypeAdapter.php",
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
        index: 10812usize,
        id: "4acc5addcecd6390",
        pattern: "^P([0-9]+)W$",
        engine: "PHP PCRE2",
        url: "https://github.com/MISP/MISP/blob/843b67445060e4da71ebf75cc4a9646c301f749d/app/Lib/Dashboard/Tools/CanonicalTypeAdapter.php",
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
        index: 10821usize,
        id: "5ed0e2fdfaeccf21",
        pattern: "^PT([0-9]+)H$",
        engine: "PHP PCRE2",
        url: "https://github.com/MISP/MISP/blob/843b67445060e4da71ebf75cc4a9646c301f749d/app/Lib/Dashboard/Tools/CanonicalTypeAdapter.php",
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
        index: 12333usize,
        id: "700e0199ea0378f9",
        pattern: "^\\|---LINE:([0-9]+)---\\|$",
        engine: "PHP PCRE2",
        url: "https://github.com/laravel/framework/blob/bdc52237f0b7999916e5f09dd179e3f415762dd0/src/Illuminate/Foundation/Exceptions/Renderer/Mappers/BladeMapper.php",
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
        index: 8622usize,
        id: "f0c2d37fc51cbe55",
        pattern: "^\"([a-zA-Z0-9._+=-]+)\"$",
        engine: "PHP PCRE2",
        url: "https://github.com/roundcube/roundcubemail/blob/3283b0e9e86f38e73d8f3736857d48ab9c175867/program/lib/Roundcube/rcube_mime.php",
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
        index: 8676usize,
        id: "89bb29aeb6c50cb4",
        pattern: "^#([0-9a-f]{3,8})$",
        engine: "PHP PCRE2",
        url: "https://github.com/WordPress/wordpress-develop/blob/3f5fdc537810c3b11f8084f3d35398edad5f8f35/src/wp-includes/class-wp-duotone.php",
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
        index: 11896usize,
        id: "0a2b3161c8505721",
        pattern: "^\\[([0-9]{2}):([0-9]{2})\\]$",
        engine: "PHP PCRE2",
        url: "https://github.com/WordPress/wordpress-develop/blob/3f5fdc537810c3b11f8084f3d35398edad5f8f35/src/wp-includes/ID3/module.tag.lyrics3.php",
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
        index: 10569usize,
        id: "3871b129a2cf9eb4",
        pattern: "^<(?<pri>[0-9]{1,3})>",
        engine: "Ruby Onigmo",
        url: "https://github.com/fluent/fluentd/blob/ed864f0e8dfae73a276d7f563cc3bb22f0a39df7/lib/fluent/plugin/parser_syslog.rb",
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
        index: 12686usize,
        id: "70c168badf056947",
        pattern: "^join([a-zA-Z]*?)Using$",
        engine: "PHP PCRE2",
        url: "https://github.com/matomo-org/matomo/blob/0dc026007b69a7da2294e3f8ae51270937ec9206/libs/Zend/Db/Select.php",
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
        index: 11725usize,
        id: "6d18f8a175ab6761",
        pattern: "^\\(([ \\t]*)(void)([ \\t]*)\\)$",
        engine: "PHP PCRE2",
        url: "https://github.com/nikic/PHP-Parser/blob/1aa08bf07171e5237490f05e9db648f50abfce0a/lib/PhpParser/Lexer/TokenEmulator/VoidCastEmulator.php",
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
        index: 7070usize,
        id: "21c576e040d0a3b5",
        pattern: "\\A0[xX][0-9A-Fa-f]+\\z",
        engine: "PHP PCRE2",
        url: "https://github.com/phpstan/phpstan-src/blob/65fd60974698cc523962a1100ae47c5152a8a20f/src/Type/Php/FilterFunctionReturnTypeHelper.php",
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
        index: 7069usize,
        id: "519e3f88c204430d",
        pattern: "\\A0[oO][0-7]+\\z",
        engine: "PHP PCRE2",
        url: "https://github.com/phpstan/phpstan-src/blob/65fd60974698cc523962a1100ae47c5152a8a20f/src/Type/Php/FilterFunctionReturnTypeHelper.php",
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
        index: 10525usize,
        id: "3748050f92b04698",
        pattern: "^4[0-9AB][1-9A-HJ-NP-Za-km-z]{93}$",
        engine: "PHP PCRE2",
        url: "https://github.com/MISP/MISP/blob/843b67445060e4da71ebf75cc4a9646c301f749d/app/Lib/Tools/FinancialTool.php",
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
        index: 12902usize,
        id: "0eeea27835256c40",
        pattern: "^user-[1-9][0-9]*$",
        engine: "PHP PCRE2",
        url: "https://github.com/WordPress/wordpress-develop/blob/3f5fdc537810c3b11f8084f3d35398edad5f8f35/src/wp-includes/kses.php",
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
        index: 12749usize,
        id: "e392c3d126637ae6",
        pattern: "^oc_field_[a-z][a-zA-Z0-9_]*$",
        engine: "PHP PCRE2",
        url: "https://github.com/octobercms/october/blob/22c0725ad6f2de7bcbf01745decdcd0c67338f62/modules/dashboard/classes/ReportDimensionField.php",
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
        index: 10326usize,
        id: "80088ee03cccbab3",
        pattern: "^--[ -]\\r?\\n",
        engine: "PHP PCRE2",
        url: "https://github.com/roundcube/roundcubemail/blob/3283b0e9e86f38e73d8f3736857d48ab9c175867/program/include/rcmail_sendmail.php",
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
        index: 12752usize,
        id: "7e185b82e38b9d3c",
        pattern: "^on[a-z0-9_]+",
        engine: "PHP PCRE2",
        url: "https://github.com/octobercms/october/blob/22c0725ad6f2de7bcbf01745decdcd0c67338f62/modules/dashboard/classes/VueReportWidgetBase.php",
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
        index: 10840usize,
        id: "faa4ec4fe0ceede2",
        pattern: "^SELECT[[:space:]]+",
        engine: "PHP PCRE2",
        url: "https://github.com/phpmyadmin/phpmyadmin/blob/3d9563c5ea5f1b1b8cedc3a5e4dbb5baaa0efde1/src/Html/Generator.php",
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
        index: 12944usize,
        id: "01a2efdeae832f75",
        pattern: "^w_[A-Za-z0-9_]+$",
        engine: "PHP PCRE2",
        url: "https://github.com/MISP/MISP/blob/843b67445060e4da71ebf75cc4a9646c301f749d/app/Controller/DashboardsController.php",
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
        index: 12438usize,
        id: "09c7364f25578431",
        pattern: "^data-[a-z0-9_-]+$",
        engine: "PHP PCRE2",
        url: "https://github.com/WordPress/wordpress-develop/blob/3f5fdc537810c3b11f8084f3d35398edad5f8f35/src/wp-includes/kses.php",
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
        index: 10691usize,
        id: "34603ca2da32cbf8",
        pattern: "^CWE-[0-9]+$",
        engine: "PHP PCRE2",
        url: "https://github.com/MISP/MISP/blob/843b67445060e4da71ebf75cc4a9646c301f749d/app/Lib/Tools/AttributeValidationTool.php",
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
        index: 12422usize,
        id: "51e9797ae29403dd",
        pattern: "^collection_[0-9]+$",
        engine: "PHP PCRE2",
        url: "https://github.com/MISP/MISP/blob/843b67445060e4da71ebf75cc4a9646c301f749d/app/Controller/EventReportsController.php",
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
        index: 10327usize,
        id: "91daa73f94e93346",
        pattern: "^--[a-zA-Z0-9-_]+$",
        engine: "PHP PCRE2",
        url: "https://github.com/WordPress/wordpress-develop/blob/3f5fdc537810c3b11f8084f3d35398edad5f8f35/src/wp-includes/kses.php",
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
        index: 10542usize,
        id: "9336a36906aafb5c",
        pattern: "^::[A-Za-z0-9]+$",
        engine: "PHP PCRE2",
        url: "https://github.com/vimeo/psalm/blob/7385c402699026d000ccce5f96415257c0ccc0d0/src/Psalm/Internal/Analyzer/Statements/Expression/CallAnalyzer.php",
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
        index: 12714usize,
        id: "ab2e1482a4f4f2e4",
        pattern: "^mid:[0-9]+$",
        engine: "PHP PCRE2",
        url: "https://github.com/roundcube/roundcubemail/blob/3283b0e9e86f38e73d8f3736857d48ab9c175867/program/actions/mail/compose.php",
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
        index: 10507usize,
        id: "acf791f5e369f090",
        pattern: "^0x[0-9a-f]+$",
        engine: "PHP PCRE2",
        url: "https://github.com/phpmyadmin/phpmyadmin/blob/3d9563c5ea5f1b1b8cedc3a5e4dbb5baaa0efde1/src/Import/Import.php",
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
        index: 11913usize,
        id: "7d5997589ec1af11",
        pattern: "^\\[COPYUID [0-9]+ ([0-9,:]+) ([0-9,:]+)\\]",
        engine: "PHP PCRE2",
        url: "https://github.com/roundcube/roundcubemail/blob/3283b0e9e86f38e73d8f3736857d48ab9c175867/program/lib/Roundcube/rcube_imap_generic.php",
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
        index: 11750usize,
        id: "e7f288ddb781c3ed",
        pattern: "^\\* OK \\[COPYUID [0-9]+ ([0-9,:]+) ([0-9,:]+)\\]",
        engine: "PHP PCRE2",
        url: "https://github.com/roundcube/roundcubemail/blob/3283b0e9e86f38e73d8f3736857d48ab9c175867/program/lib/Roundcube/rcube_imap_generic.php",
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
        index: 11912usize,
        id: "0a207b84f80b0cda",
        pattern: "^\\[APPENDUID [0-9]+ ([0-9]+)\\]",
        engine: "PHP PCRE2",
        url: "https://github.com/roundcube/roundcubemail/blob/3283b0e9e86f38e73d8f3736857d48ab9c175867/program/lib/Roundcube/rcube_imap_generic.php",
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
        index: 10740usize,
        id: "06b08489324723f3",
        pattern: "^HTTP\\/[0-9\\.]+ 200 ",
        engine: "PHP PCRE2",
        url: "https://github.com/bcit-ci/CodeIgniter/blob/3658d731eaabe6117298a105ffb5b9dd59e190ce/system/libraries/Xmlrpc.php",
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
        index: 10648usize,
        id: "7249b2cf305bba32",
        pattern: "^@@ [0-9 ,+-]+ @@",
        engine: "PHP PCRE2",
        url: "https://github.com/roundcube/roundcubemail/blob/3283b0e9e86f38e73d8f3736857d48ab9c175867/program/lib/Roundcube/rcube_text2html.php",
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
        index: 12456usize,
        id: "7b78ae7138437109",
        pattern: "^data:[a-z\\/_-]+;base64,",
        engine: "PHP PCRE2",
        url: "https://github.com/roundcube/roundcubemail/blob/3283b0e9e86f38e73d8f3736857d48ab9c175867/program/lib/Roundcube/rcube_vcard.php",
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
    fn setup_native_4a9fecddcea76dbb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_4A9FECDDCEA76DBB,
        GROUP_NAME,
        "count_pcre_p_0_9_d_4a9fecddcea76dbb"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_4a9fecddcea76dbb)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_4a9fecddcea76dbb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_4a9fecddcea76dbb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_4a9fecddcea76dbb)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_4a9fecddcea76dbb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_4a9fecddcea76dbb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_4a9fecddcea76dbb)]
    #[bench::zero_run(args = (7usize), setup = setup_native_4a9fecddcea76dbb)]
    #[bench::space_run(args = (8usize), setup = setup_native_4a9fecddcea76dbb)]
    #[bench::newline_run(args = (9usize), setup = setup_native_4a9fecddcea76dbb)]
    #[bench::alternating(args = (10usize), setup = setup_native_4a9fecddcea76dbb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_4a9fecddcea76dbb)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_4a9fecddcea76dbb)]
    fn native_4a9fecddcea76dbb(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_4a9fecddcea76dbb"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4a9fecddcea76dbb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4A9FECDDCEA76DBB,
        GROUP_NAME,
        "count_rust_p_0_9_d_4a9fecddcea76dbb"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4a9fecddcea76dbb)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4a9fecddcea76dbb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4a9fecddcea76dbb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4a9fecddcea76dbb)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4a9fecddcea76dbb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4a9fecddcea76dbb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4a9fecddcea76dbb)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4a9fecddcea76dbb)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4a9fecddcea76dbb)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4a9fecddcea76dbb)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4a9fecddcea76dbb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4a9fecddcea76dbb)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4a9fecddcea76dbb)]
    fn rust_4a9fecddcea76dbb(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4a9fecddcea76dbb"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4a9fecddcea76dbb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4A9FECDDCEA76DBB,
        GROUP_NAME,
        "count_rust_p_0_9_d_4a9fecddcea76dbb"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4a9fecddcea76dbb)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4a9fecddcea76dbb)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4a9fecddcea76dbb)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4a9fecddcea76dbb)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4a9fecddcea76dbb)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4a9fecddcea76dbb)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4a9fecddcea76dbb)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4a9fecddcea76dbb)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4a9fecddcea76dbb)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4a9fecddcea76dbb)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4a9fecddcea76dbb)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4a9fecddcea76dbb)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4a9fecddcea76dbb)]
    fn reference_4a9fecddcea76dbb(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4a9fecddcea76dbb"
        );
        std::hint::black_box(result)
    }
    fn setup_native_4acc5addcecd6390(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_4ACC5ADDCECD6390,
        GROUP_NAME,
        "count_pcre_p_0_9_w_4acc5addcecd6390"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_4acc5addcecd6390)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_4acc5addcecd6390)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_4acc5addcecd6390)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_4acc5addcecd6390)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_4acc5addcecd6390)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_4acc5addcecd6390)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_4acc5addcecd6390)]
    #[bench::zero_run(args = (7usize), setup = setup_native_4acc5addcecd6390)]
    #[bench::space_run(args = (8usize), setup = setup_native_4acc5addcecd6390)]
    #[bench::newline_run(args = (9usize), setup = setup_native_4acc5addcecd6390)]
    #[bench::alternating(args = (10usize), setup = setup_native_4acc5addcecd6390)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_4acc5addcecd6390)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_4acc5addcecd6390)]
    fn native_4acc5addcecd6390(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_4acc5addcecd6390"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4acc5addcecd6390(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4ACC5ADDCECD6390,
        GROUP_NAME,
        "count_rust_p_0_9_w_4acc5addcecd6390"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4acc5addcecd6390)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4acc5addcecd6390)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4acc5addcecd6390)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4acc5addcecd6390)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4acc5addcecd6390)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4acc5addcecd6390)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4acc5addcecd6390)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4acc5addcecd6390)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4acc5addcecd6390)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4acc5addcecd6390)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4acc5addcecd6390)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4acc5addcecd6390)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4acc5addcecd6390)]
    fn rust_4acc5addcecd6390(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4acc5addcecd6390"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4acc5addcecd6390(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4ACC5ADDCECD6390,
        GROUP_NAME,
        "count_rust_p_0_9_w_4acc5addcecd6390"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4acc5addcecd6390)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4acc5addcecd6390)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4acc5addcecd6390)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4acc5addcecd6390)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4acc5addcecd6390)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4acc5addcecd6390)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4acc5addcecd6390)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4acc5addcecd6390)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4acc5addcecd6390)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4acc5addcecd6390)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4acc5addcecd6390)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4acc5addcecd6390)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4acc5addcecd6390)]
    fn reference_4acc5addcecd6390(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4acc5addcecd6390"
        );
        std::hint::black_box(result)
    }
    fn setup_native_5ed0e2fdfaeccf21(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_5ED0E2FDFAECCF21,
        GROUP_NAME,
        "count_pcre_pt_0_9_h_5ed0e2fdfaeccf21"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_5ed0e2fdfaeccf21)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_5ed0e2fdfaeccf21)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_5ed0e2fdfaeccf21)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_5ed0e2fdfaeccf21)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_5ed0e2fdfaeccf21)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_5ed0e2fdfaeccf21)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_5ed0e2fdfaeccf21)]
    #[bench::zero_run(args = (7usize), setup = setup_native_5ed0e2fdfaeccf21)]
    #[bench::space_run(args = (8usize), setup = setup_native_5ed0e2fdfaeccf21)]
    #[bench::newline_run(args = (9usize), setup = setup_native_5ed0e2fdfaeccf21)]
    #[bench::alternating(args = (10usize), setup = setup_native_5ed0e2fdfaeccf21)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_5ed0e2fdfaeccf21)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_5ed0e2fdfaeccf21)]
    fn native_5ed0e2fdfaeccf21(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_5ed0e2fdfaeccf21"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5ed0e2fdfaeccf21(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5ED0E2FDFAECCF21,
        GROUP_NAME,
        "count_rust_pt_0_9_h_5ed0e2fdfaeccf21"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5ed0e2fdfaeccf21)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5ed0e2fdfaeccf21)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5ed0e2fdfaeccf21)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5ed0e2fdfaeccf21)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5ed0e2fdfaeccf21)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5ed0e2fdfaeccf21)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5ed0e2fdfaeccf21)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5ed0e2fdfaeccf21)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5ed0e2fdfaeccf21)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5ed0e2fdfaeccf21)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5ed0e2fdfaeccf21)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5ed0e2fdfaeccf21)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5ed0e2fdfaeccf21)]
    fn rust_5ed0e2fdfaeccf21(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5ed0e2fdfaeccf21"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5ed0e2fdfaeccf21(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5ED0E2FDFAECCF21,
        GROUP_NAME,
        "count_rust_pt_0_9_h_5ed0e2fdfaeccf21"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5ed0e2fdfaeccf21)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5ed0e2fdfaeccf21)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5ed0e2fdfaeccf21)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5ed0e2fdfaeccf21)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5ed0e2fdfaeccf21)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5ed0e2fdfaeccf21)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5ed0e2fdfaeccf21)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5ed0e2fdfaeccf21)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5ed0e2fdfaeccf21)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5ed0e2fdfaeccf21)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5ed0e2fdfaeccf21)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5ed0e2fdfaeccf21)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5ed0e2fdfaeccf21)]
    fn reference_5ed0e2fdfaeccf21(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5ed0e2fdfaeccf21"
        );
        std::hint::black_box(result)
    }
    fn setup_native_700e0199ea0378f9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_700E0199EA0378F9,
        GROUP_NAME,
        "count_pcre_line_0_9_700e0199ea0378f9"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_700e0199ea0378f9)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_700e0199ea0378f9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_700e0199ea0378f9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_700e0199ea0378f9)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_700e0199ea0378f9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_700e0199ea0378f9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_700e0199ea0378f9)]
    #[bench::zero_run(args = (7usize), setup = setup_native_700e0199ea0378f9)]
    #[bench::space_run(args = (8usize), setup = setup_native_700e0199ea0378f9)]
    #[bench::newline_run(args = (9usize), setup = setup_native_700e0199ea0378f9)]
    #[bench::alternating(args = (10usize), setup = setup_native_700e0199ea0378f9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_700e0199ea0378f9)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_700e0199ea0378f9)]
    fn native_700e0199ea0378f9(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_700e0199ea0378f9"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_700e0199ea0378f9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_700E0199EA0378F9,
        GROUP_NAME,
        "count_rust_line_0_9_700e0199ea0378f9"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_700e0199ea0378f9)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_700e0199ea0378f9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_700e0199ea0378f9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_700e0199ea0378f9)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_700e0199ea0378f9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_700e0199ea0378f9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_700e0199ea0378f9)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_700e0199ea0378f9)]
    #[bench::space_run(args = (8usize), setup = setup_rust_700e0199ea0378f9)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_700e0199ea0378f9)]
    #[bench::alternating(args = (10usize), setup = setup_rust_700e0199ea0378f9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_700e0199ea0378f9)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_700e0199ea0378f9)]
    fn rust_700e0199ea0378f9(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_700e0199ea0378f9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_700e0199ea0378f9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_700E0199EA0378F9,
        GROUP_NAME,
        "count_rust_line_0_9_700e0199ea0378f9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_700e0199ea0378f9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_700e0199ea0378f9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_700e0199ea0378f9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_700e0199ea0378f9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_700e0199ea0378f9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_700e0199ea0378f9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_700e0199ea0378f9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_700e0199ea0378f9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_700e0199ea0378f9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_700e0199ea0378f9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_700e0199ea0378f9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_700e0199ea0378f9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_700e0199ea0378f9)]
    fn reference_700e0199ea0378f9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_700e0199ea0378f9"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f0c2d37fc51cbe55(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F0C2D37FC51CBE55,
        GROUP_NAME,
        "count_pcre_a_za_z0_9_f0c2d37fc51cbe55"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f0c2d37fc51cbe55)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f0c2d37fc51cbe55)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f0c2d37fc51cbe55)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f0c2d37fc51cbe55)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f0c2d37fc51cbe55)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f0c2d37fc51cbe55)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f0c2d37fc51cbe55)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f0c2d37fc51cbe55)]
    #[bench::space_run(args = (8usize), setup = setup_native_f0c2d37fc51cbe55)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f0c2d37fc51cbe55)]
    #[bench::alternating(args = (10usize), setup = setup_native_f0c2d37fc51cbe55)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f0c2d37fc51cbe55)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f0c2d37fc51cbe55)]
    fn native_f0c2d37fc51cbe55(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f0c2d37fc51cbe55"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f0c2d37fc51cbe55(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F0C2D37FC51CBE55,
        GROUP_NAME,
        "count_rust_a_za_z0_9_f0c2d37fc51cbe55"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f0c2d37fc51cbe55)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f0c2d37fc51cbe55)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f0c2d37fc51cbe55)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f0c2d37fc51cbe55)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f0c2d37fc51cbe55)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f0c2d37fc51cbe55)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f0c2d37fc51cbe55)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f0c2d37fc51cbe55)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f0c2d37fc51cbe55)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f0c2d37fc51cbe55)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f0c2d37fc51cbe55)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f0c2d37fc51cbe55)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f0c2d37fc51cbe55)]
    fn rust_f0c2d37fc51cbe55(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f0c2d37fc51cbe55"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f0c2d37fc51cbe55(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F0C2D37FC51CBE55,
        GROUP_NAME,
        "count_rust_a_za_z0_9_f0c2d37fc51cbe55"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f0c2d37fc51cbe55)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f0c2d37fc51cbe55)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f0c2d37fc51cbe55)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f0c2d37fc51cbe55)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f0c2d37fc51cbe55)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f0c2d37fc51cbe55)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f0c2d37fc51cbe55)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f0c2d37fc51cbe55)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f0c2d37fc51cbe55)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f0c2d37fc51cbe55)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f0c2d37fc51cbe55)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f0c2d37fc51cbe55)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f0c2d37fc51cbe55)]
    fn reference_f0c2d37fc51cbe55(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f0c2d37fc51cbe55"
        );
        std::hint::black_box(result)
    }
    fn setup_native_89bb29aeb6c50cb4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_89BB29AEB6C50CB4,
        GROUP_NAME,
        "count_pcre_0_9a_f_3_89bb29aeb6c50cb4"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_89bb29aeb6c50cb4)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_89bb29aeb6c50cb4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_89bb29aeb6c50cb4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_89bb29aeb6c50cb4)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_89bb29aeb6c50cb4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_89bb29aeb6c50cb4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_89bb29aeb6c50cb4)]
    #[bench::zero_run(args = (7usize), setup = setup_native_89bb29aeb6c50cb4)]
    #[bench::space_run(args = (8usize), setup = setup_native_89bb29aeb6c50cb4)]
    #[bench::newline_run(args = (9usize), setup = setup_native_89bb29aeb6c50cb4)]
    #[bench::alternating(args = (10usize), setup = setup_native_89bb29aeb6c50cb4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_89bb29aeb6c50cb4)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_89bb29aeb6c50cb4)]
    fn native_89bb29aeb6c50cb4(input: support::Input) -> usize {
        let result = native_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_89bb29aeb6c50cb4"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_89bb29aeb6c50cb4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_89BB29AEB6C50CB4,
        GROUP_NAME,
        "count_rust_0_9a_f_3_89bb29aeb6c50cb4"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_89bb29aeb6c50cb4)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_89bb29aeb6c50cb4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_89bb29aeb6c50cb4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_89bb29aeb6c50cb4)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_89bb29aeb6c50cb4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_89bb29aeb6c50cb4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_89bb29aeb6c50cb4)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_89bb29aeb6c50cb4)]
    #[bench::space_run(args = (8usize), setup = setup_rust_89bb29aeb6c50cb4)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_89bb29aeb6c50cb4)]
    #[bench::alternating(args = (10usize), setup = setup_rust_89bb29aeb6c50cb4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_89bb29aeb6c50cb4)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_89bb29aeb6c50cb4)]
    fn rust_89bb29aeb6c50cb4(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_89bb29aeb6c50cb4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_89bb29aeb6c50cb4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_89BB29AEB6C50CB4,
        GROUP_NAME,
        "count_rust_0_9a_f_3_89bb29aeb6c50cb4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_89bb29aeb6c50cb4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_89bb29aeb6c50cb4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_89bb29aeb6c50cb4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_89bb29aeb6c50cb4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_89bb29aeb6c50cb4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_89bb29aeb6c50cb4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_89bb29aeb6c50cb4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_89bb29aeb6c50cb4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_89bb29aeb6c50cb4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_89bb29aeb6c50cb4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_89bb29aeb6c50cb4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_89bb29aeb6c50cb4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_89bb29aeb6c50cb4)]
    fn reference_89bb29aeb6c50cb4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_89bb29aeb6c50cb4"
        );
        std::hint::black_box(result)
    }
    fn setup_native_0a2b3161c8505721(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_0A2B3161C8505721,
        GROUP_NAME,
        "count_pcre_0_9_2_0_0a2b3161c8505721"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_0a2b3161c8505721)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_0a2b3161c8505721)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_0a2b3161c8505721)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_0a2b3161c8505721)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_0a2b3161c8505721)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_0a2b3161c8505721)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_0a2b3161c8505721)]
    #[bench::zero_run(args = (7usize), setup = setup_native_0a2b3161c8505721)]
    #[bench::space_run(args = (8usize), setup = setup_native_0a2b3161c8505721)]
    #[bench::newline_run(args = (9usize), setup = setup_native_0a2b3161c8505721)]
    #[bench::alternating(args = (10usize), setup = setup_native_0a2b3161c8505721)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_0a2b3161c8505721)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_0a2b3161c8505721)]
    fn native_0a2b3161c8505721(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_0a2b3161c8505721"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0a2b3161c8505721(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0A2B3161C8505721,
        GROUP_NAME,
        "count_rust_0_9_2_0_0a2b3161c8505721"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0a2b3161c8505721)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0a2b3161c8505721)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0a2b3161c8505721)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0a2b3161c8505721)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0a2b3161c8505721)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0a2b3161c8505721)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0a2b3161c8505721)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0a2b3161c8505721)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0a2b3161c8505721)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0a2b3161c8505721)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0a2b3161c8505721)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0a2b3161c8505721)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0a2b3161c8505721)]
    fn rust_0a2b3161c8505721(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0a2b3161c8505721"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0a2b3161c8505721(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0A2B3161C8505721,
        GROUP_NAME,
        "count_rust_0_9_2_0_0a2b3161c8505721"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0a2b3161c8505721)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0a2b3161c8505721)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0a2b3161c8505721)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0a2b3161c8505721)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0a2b3161c8505721)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0a2b3161c8505721)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0a2b3161c8505721)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0a2b3161c8505721)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0a2b3161c8505721)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0a2b3161c8505721)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0a2b3161c8505721)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0a2b3161c8505721)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0a2b3161c8505721)]
    fn reference_0a2b3161c8505721(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0a2b3161c8505721"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3871b129a2cf9eb4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3871B129A2CF9EB4,
        GROUP_NAME,
        "count_rust_pri_0_9_1_3871b129a2cf9eb4"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3871b129a2cf9eb4)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3871b129a2cf9eb4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3871b129a2cf9eb4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3871b129a2cf9eb4)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3871b129a2cf9eb4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3871b129a2cf9eb4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3871b129a2cf9eb4)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3871b129a2cf9eb4)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3871b129a2cf9eb4)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3871b129a2cf9eb4)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3871b129a2cf9eb4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3871b129a2cf9eb4)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3871b129a2cf9eb4)]
    fn rust_3871b129a2cf9eb4(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3871b129a2cf9eb4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3871b129a2cf9eb4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3871B129A2CF9EB4,
        GROUP_NAME,
        "count_rust_pri_0_9_1_3871b129a2cf9eb4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3871b129a2cf9eb4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3871b129a2cf9eb4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3871b129a2cf9eb4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3871b129a2cf9eb4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3871b129a2cf9eb4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3871b129a2cf9eb4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3871b129a2cf9eb4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3871b129a2cf9eb4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3871b129a2cf9eb4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3871b129a2cf9eb4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3871b129a2cf9eb4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3871b129a2cf9eb4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3871b129a2cf9eb4)]
    fn reference_3871b129a2cf9eb4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3871b129a2cf9eb4"
        );
        std::hint::black_box(result)
    }
    fn setup_native_70c168badf056947(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_70C168BADF056947,
        GROUP_NAME,
        "count_pcre_join_a_za_z_70c168badf056947"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_70c168badf056947)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_70c168badf056947)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_70c168badf056947)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_70c168badf056947)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_70c168badf056947)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_70c168badf056947)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_70c168badf056947)]
    #[bench::zero_run(args = (7usize), setup = setup_native_70c168badf056947)]
    #[bench::space_run(args = (8usize), setup = setup_native_70c168badf056947)]
    #[bench::newline_run(args = (9usize), setup = setup_native_70c168badf056947)]
    #[bench::alternating(args = (10usize), setup = setup_native_70c168badf056947)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_70c168badf056947)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_70c168badf056947)]
    fn native_70c168badf056947(input: support::Input) -> usize {
        let result = native_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_70c168badf056947"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_70c168badf056947(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_70C168BADF056947,
        GROUP_NAME,
        "count_rust_join_a_za_z_70c168badf056947"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_70c168badf056947)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_70c168badf056947)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_70c168badf056947)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_70c168badf056947)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_70c168badf056947)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_70c168badf056947)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_70c168badf056947)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_70c168badf056947)]
    #[bench::space_run(args = (8usize), setup = setup_rust_70c168badf056947)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_70c168badf056947)]
    #[bench::alternating(args = (10usize), setup = setup_rust_70c168badf056947)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_70c168badf056947)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_70c168badf056947)]
    fn rust_70c168badf056947(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_70c168badf056947"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_70c168badf056947(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_70C168BADF056947,
        GROUP_NAME,
        "count_rust_join_a_za_z_70c168badf056947"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_70c168badf056947)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_70c168badf056947)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_70c168badf056947)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_70c168badf056947)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_70c168badf056947)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_70c168badf056947)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_70c168badf056947)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_70c168badf056947)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_70c168badf056947)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_70c168badf056947)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_70c168badf056947)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_70c168badf056947)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_70c168badf056947)]
    fn reference_70c168badf056947(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_70c168badf056947"
        );
        std::hint::black_box(result)
    }
    fn setup_native_6d18f8a175ab6761(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_6D18F8A175AB6761,
        GROUP_NAME,
        "count_pcre_t_void_t_6d18f8a175ab6761"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_6d18f8a175ab6761)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_6d18f8a175ab6761)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_6d18f8a175ab6761)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_6d18f8a175ab6761)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_6d18f8a175ab6761)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_6d18f8a175ab6761)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_6d18f8a175ab6761)]
    #[bench::zero_run(args = (7usize), setup = setup_native_6d18f8a175ab6761)]
    #[bench::space_run(args = (8usize), setup = setup_native_6d18f8a175ab6761)]
    #[bench::newline_run(args = (9usize), setup = setup_native_6d18f8a175ab6761)]
    #[bench::alternating(args = (10usize), setup = setup_native_6d18f8a175ab6761)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_6d18f8a175ab6761)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_6d18f8a175ab6761)]
    fn native_6d18f8a175ab6761(input: support::Input) -> usize {
        let result = native_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_6d18f8a175ab6761"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6d18f8a175ab6761(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6D18F8A175AB6761,
        GROUP_NAME,
        "count_rust_t_void_t_6d18f8a175ab6761"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6d18f8a175ab6761)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6d18f8a175ab6761)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6d18f8a175ab6761)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6d18f8a175ab6761)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6d18f8a175ab6761)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6d18f8a175ab6761)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6d18f8a175ab6761)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6d18f8a175ab6761)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6d18f8a175ab6761)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6d18f8a175ab6761)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6d18f8a175ab6761)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6d18f8a175ab6761)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6d18f8a175ab6761)]
    fn rust_6d18f8a175ab6761(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6d18f8a175ab6761"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6d18f8a175ab6761(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6D18F8A175AB6761,
        GROUP_NAME,
        "count_rust_t_void_t_6d18f8a175ab6761"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6d18f8a175ab6761)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6d18f8a175ab6761)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6d18f8a175ab6761)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6d18f8a175ab6761)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6d18f8a175ab6761)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6d18f8a175ab6761)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6d18f8a175ab6761)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6d18f8a175ab6761)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6d18f8a175ab6761)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6d18f8a175ab6761)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6d18f8a175ab6761)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6d18f8a175ab6761)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6d18f8a175ab6761)]
    fn reference_6d18f8a175ab6761(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6d18f8a175ab6761"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_21c576e040d0a3b5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_21C576E040D0A3B5,
        GROUP_NAME,
        "count_rust_a0_xx_0_9a_21c576e040d0a3b5"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_21c576e040d0a3b5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_21c576e040d0a3b5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_21c576e040d0a3b5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_21c576e040d0a3b5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_21c576e040d0a3b5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_21c576e040d0a3b5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_21c576e040d0a3b5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_21c576e040d0a3b5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_21c576e040d0a3b5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_21c576e040d0a3b5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_21c576e040d0a3b5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_21c576e040d0a3b5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_21c576e040d0a3b5)]
    fn rust_21c576e040d0a3b5(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_21c576e040d0a3b5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_21c576e040d0a3b5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_21C576E040D0A3B5,
        GROUP_NAME,
        "count_rust_a0_xx_0_9a_21c576e040d0a3b5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_21c576e040d0a3b5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_21c576e040d0a3b5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_21c576e040d0a3b5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_21c576e040d0a3b5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_21c576e040d0a3b5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_21c576e040d0a3b5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_21c576e040d0a3b5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_21c576e040d0a3b5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_21c576e040d0a3b5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_21c576e040d0a3b5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_21c576e040d0a3b5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_21c576e040d0a3b5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_21c576e040d0a3b5)]
    fn reference_21c576e040d0a3b5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_21c576e040d0a3b5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_519e3f88c204430d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_519E3F88C204430D,
        GROUP_NAME,
        "count_rust_a0_oo_0_7_519e3f88c204430d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_519e3f88c204430d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_519e3f88c204430d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_519e3f88c204430d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_519e3f88c204430d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_519e3f88c204430d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_519e3f88c204430d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_519e3f88c204430d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_519e3f88c204430d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_519e3f88c204430d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_519e3f88c204430d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_519e3f88c204430d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_519e3f88c204430d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_519e3f88c204430d)]
    fn rust_519e3f88c204430d(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_519e3f88c204430d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_519e3f88c204430d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_519E3F88C204430D,
        GROUP_NAME,
        "count_rust_a0_oo_0_7_519e3f88c204430d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_519e3f88c204430d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_519e3f88c204430d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_519e3f88c204430d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_519e3f88c204430d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_519e3f88c204430d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_519e3f88c204430d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_519e3f88c204430d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_519e3f88c204430d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_519e3f88c204430d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_519e3f88c204430d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_519e3f88c204430d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_519e3f88c204430d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_519e3f88c204430d)]
    fn reference_519e3f88c204430d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_519e3f88c204430d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_3748050f92b04698(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_3748050F92B04698,
        GROUP_NAME,
        "count_pcre_4_0_9ab_1_3748050f92b04698"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_3748050f92b04698)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_3748050f92b04698)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_3748050f92b04698)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_3748050f92b04698)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_3748050f92b04698)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_3748050f92b04698)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_3748050f92b04698)]
    #[bench::zero_run(args = (7usize), setup = setup_native_3748050f92b04698)]
    #[bench::space_run(args = (8usize), setup = setup_native_3748050f92b04698)]
    #[bench::newline_run(args = (9usize), setup = setup_native_3748050f92b04698)]
    #[bench::alternating(args = (10usize), setup = setup_native_3748050f92b04698)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_3748050f92b04698)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_3748050f92b04698)]
    fn native_3748050f92b04698(input: support::Input) -> usize {
        let result = native_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_3748050f92b04698"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3748050f92b04698(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3748050F92B04698,
        GROUP_NAME,
        "count_rust_4_0_9ab_1_3748050f92b04698"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3748050f92b04698)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3748050f92b04698)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3748050f92b04698)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3748050f92b04698)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3748050f92b04698)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3748050f92b04698)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3748050f92b04698)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3748050f92b04698)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3748050f92b04698)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3748050f92b04698)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3748050f92b04698)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3748050f92b04698)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3748050f92b04698)]
    fn rust_3748050f92b04698(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3748050f92b04698"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3748050f92b04698(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3748050F92B04698,
        GROUP_NAME,
        "count_rust_4_0_9ab_1_3748050f92b04698"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3748050f92b04698)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3748050f92b04698)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3748050f92b04698)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3748050f92b04698)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3748050f92b04698)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3748050f92b04698)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3748050f92b04698)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3748050f92b04698)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3748050f92b04698)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3748050f92b04698)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3748050f92b04698)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3748050f92b04698)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3748050f92b04698)]
    fn reference_3748050f92b04698(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3748050f92b04698"
        );
        std::hint::black_box(result)
    }
    fn setup_native_0eeea27835256c40(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_0EEEA27835256C40,
        GROUP_NAME,
        "count_pcre_user_1_9_0_0eeea27835256c40"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_0eeea27835256c40)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_0eeea27835256c40)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_0eeea27835256c40)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_0eeea27835256c40)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_0eeea27835256c40)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_0eeea27835256c40)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_0eeea27835256c40)]
    #[bench::zero_run(args = (7usize), setup = setup_native_0eeea27835256c40)]
    #[bench::space_run(args = (8usize), setup = setup_native_0eeea27835256c40)]
    #[bench::newline_run(args = (9usize), setup = setup_native_0eeea27835256c40)]
    #[bench::alternating(args = (10usize), setup = setup_native_0eeea27835256c40)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_0eeea27835256c40)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_0eeea27835256c40)]
    fn native_0eeea27835256c40(input: support::Input) -> usize {
        let result = native_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_0eeea27835256c40"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0eeea27835256c40(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0EEEA27835256C40,
        GROUP_NAME,
        "count_rust_user_1_9_0_0eeea27835256c40"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0eeea27835256c40)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0eeea27835256c40)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0eeea27835256c40)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0eeea27835256c40)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0eeea27835256c40)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0eeea27835256c40)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0eeea27835256c40)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0eeea27835256c40)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0eeea27835256c40)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0eeea27835256c40)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0eeea27835256c40)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0eeea27835256c40)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0eeea27835256c40)]
    fn rust_0eeea27835256c40(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0eeea27835256c40"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0eeea27835256c40(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0EEEA27835256C40,
        GROUP_NAME,
        "count_rust_user_1_9_0_0eeea27835256c40"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0eeea27835256c40)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0eeea27835256c40)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0eeea27835256c40)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0eeea27835256c40)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0eeea27835256c40)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0eeea27835256c40)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0eeea27835256c40)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0eeea27835256c40)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0eeea27835256c40)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0eeea27835256c40)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0eeea27835256c40)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0eeea27835256c40)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0eeea27835256c40)]
    fn reference_0eeea27835256c40(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0eeea27835256c40"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e392c3d126637ae6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E392C3D126637AE6,
        GROUP_NAME,
        "count_pcre_oc_field_a_z_e392c3d126637ae6"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e392c3d126637ae6)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e392c3d126637ae6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e392c3d126637ae6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e392c3d126637ae6)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e392c3d126637ae6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e392c3d126637ae6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e392c3d126637ae6)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e392c3d126637ae6)]
    #[bench::space_run(args = (8usize), setup = setup_native_e392c3d126637ae6)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e392c3d126637ae6)]
    #[bench::alternating(args = (10usize), setup = setup_native_e392c3d126637ae6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e392c3d126637ae6)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e392c3d126637ae6)]
    fn native_e392c3d126637ae6(input: support::Input) -> usize {
        let result = native_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e392c3d126637ae6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e392c3d126637ae6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E392C3D126637AE6,
        GROUP_NAME,
        "count_rust_oc_field_a_z_e392c3d126637ae6"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e392c3d126637ae6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e392c3d126637ae6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e392c3d126637ae6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e392c3d126637ae6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e392c3d126637ae6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e392c3d126637ae6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e392c3d126637ae6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e392c3d126637ae6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e392c3d126637ae6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e392c3d126637ae6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e392c3d126637ae6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e392c3d126637ae6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e392c3d126637ae6)]
    fn rust_e392c3d126637ae6(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e392c3d126637ae6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e392c3d126637ae6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E392C3D126637AE6,
        GROUP_NAME,
        "count_rust_oc_field_a_z_e392c3d126637ae6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e392c3d126637ae6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e392c3d126637ae6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e392c3d126637ae6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e392c3d126637ae6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e392c3d126637ae6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e392c3d126637ae6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e392c3d126637ae6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e392c3d126637ae6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e392c3d126637ae6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e392c3d126637ae6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e392c3d126637ae6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e392c3d126637ae6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e392c3d126637ae6)]
    fn reference_e392c3d126637ae6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e392c3d126637ae6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_80088ee03cccbab3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_80088EE03CCCBAB3, GROUP_NAME, "count_rust_r_n_80088ee03cccbab3")]
    #[bench::empty(args = (0usize), setup = setup_rust_80088ee03cccbab3)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_80088ee03cccbab3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_80088ee03cccbab3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_80088ee03cccbab3)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_80088ee03cccbab3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_80088ee03cccbab3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_80088ee03cccbab3)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_80088ee03cccbab3)]
    #[bench::space_run(args = (8usize), setup = setup_rust_80088ee03cccbab3)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_80088ee03cccbab3)]
    #[bench::alternating(args = (10usize), setup = setup_rust_80088ee03cccbab3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_80088ee03cccbab3)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_80088ee03cccbab3)]
    fn rust_80088ee03cccbab3(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_80088ee03cccbab3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_80088ee03cccbab3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_80088EE03CCCBAB3,
        GROUP_NAME,
        "count_rust_r_n_80088ee03cccbab3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_80088ee03cccbab3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_80088ee03cccbab3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_80088ee03cccbab3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_80088ee03cccbab3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_80088ee03cccbab3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_80088ee03cccbab3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_80088ee03cccbab3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_80088ee03cccbab3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_80088ee03cccbab3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_80088ee03cccbab3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_80088ee03cccbab3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_80088ee03cccbab3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_80088ee03cccbab3)]
    fn reference_80088ee03cccbab3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_80088ee03cccbab3"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7e185b82e38b9d3c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7E185B82E38B9D3C,
        GROUP_NAME,
        "count_rust_on_a_z0_9_7e185b82e38b9d3c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7e185b82e38b9d3c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7e185b82e38b9d3c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7e185b82e38b9d3c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7e185b82e38b9d3c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7e185b82e38b9d3c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7e185b82e38b9d3c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7e185b82e38b9d3c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7e185b82e38b9d3c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7e185b82e38b9d3c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7e185b82e38b9d3c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7e185b82e38b9d3c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7e185b82e38b9d3c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7e185b82e38b9d3c)]
    fn rust_7e185b82e38b9d3c(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7e185b82e38b9d3c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7e185b82e38b9d3c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7E185B82E38B9D3C,
        GROUP_NAME,
        "count_rust_on_a_z0_9_7e185b82e38b9d3c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7e185b82e38b9d3c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7e185b82e38b9d3c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7e185b82e38b9d3c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7e185b82e38b9d3c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7e185b82e38b9d3c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7e185b82e38b9d3c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7e185b82e38b9d3c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7e185b82e38b9d3c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7e185b82e38b9d3c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7e185b82e38b9d3c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7e185b82e38b9d3c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7e185b82e38b9d3c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7e185b82e38b9d3c)]
    fn reference_7e185b82e38b9d3c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7e185b82e38b9d3c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_faa4ec4fe0ceede2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_FAA4EC4FE0CEEDE2,
        GROUP_NAME,
        "count_rust_select_space_faa4ec4fe0ceede2"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_faa4ec4fe0ceede2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_faa4ec4fe0ceede2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_faa4ec4fe0ceede2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_faa4ec4fe0ceede2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_faa4ec4fe0ceede2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_faa4ec4fe0ceede2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_faa4ec4fe0ceede2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_faa4ec4fe0ceede2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_faa4ec4fe0ceede2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_faa4ec4fe0ceede2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_faa4ec4fe0ceede2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_faa4ec4fe0ceede2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_faa4ec4fe0ceede2)]
    fn rust_faa4ec4fe0ceede2(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_faa4ec4fe0ceede2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_faa4ec4fe0ceede2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FAA4EC4FE0CEEDE2,
        GROUP_NAME,
        "count_rust_select_space_faa4ec4fe0ceede2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_faa4ec4fe0ceede2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_faa4ec4fe0ceede2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_faa4ec4fe0ceede2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_faa4ec4fe0ceede2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_faa4ec4fe0ceede2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_faa4ec4fe0ceede2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_faa4ec4fe0ceede2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_faa4ec4fe0ceede2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_faa4ec4fe0ceede2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_faa4ec4fe0ceede2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_faa4ec4fe0ceede2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_faa4ec4fe0ceede2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_faa4ec4fe0ceede2)]
    fn reference_faa4ec4fe0ceede2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_faa4ec4fe0ceede2"
        );
        std::hint::black_box(result)
    }
    fn setup_native_01a2efdeae832f75(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_01A2EFDEAE832F75,
        GROUP_NAME,
        "count_pcre_w_a_za_z0_01a2efdeae832f75"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_01a2efdeae832f75)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_01a2efdeae832f75)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_01a2efdeae832f75)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_01a2efdeae832f75)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_01a2efdeae832f75)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_01a2efdeae832f75)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_01a2efdeae832f75)]
    #[bench::zero_run(args = (7usize), setup = setup_native_01a2efdeae832f75)]
    #[bench::space_run(args = (8usize), setup = setup_native_01a2efdeae832f75)]
    #[bench::newline_run(args = (9usize), setup = setup_native_01a2efdeae832f75)]
    #[bench::alternating(args = (10usize), setup = setup_native_01a2efdeae832f75)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_01a2efdeae832f75)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_01a2efdeae832f75)]
    fn native_01a2efdeae832f75(input: support::Input) -> usize {
        let result = native_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_01a2efdeae832f75"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_01a2efdeae832f75(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_01A2EFDEAE832F75,
        GROUP_NAME,
        "count_rust_w_a_za_z0_01a2efdeae832f75"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_01a2efdeae832f75)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_01a2efdeae832f75)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_01a2efdeae832f75)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_01a2efdeae832f75)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_01a2efdeae832f75)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_01a2efdeae832f75)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_01a2efdeae832f75)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_01a2efdeae832f75)]
    #[bench::space_run(args = (8usize), setup = setup_rust_01a2efdeae832f75)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_01a2efdeae832f75)]
    #[bench::alternating(args = (10usize), setup = setup_rust_01a2efdeae832f75)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_01a2efdeae832f75)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_01a2efdeae832f75)]
    fn rust_01a2efdeae832f75(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_01a2efdeae832f75"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_01a2efdeae832f75(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_01A2EFDEAE832F75,
        GROUP_NAME,
        "count_rust_w_a_za_z0_01a2efdeae832f75"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_01a2efdeae832f75)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_01a2efdeae832f75)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_01a2efdeae832f75)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_01a2efdeae832f75)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_01a2efdeae832f75)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_01a2efdeae832f75)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_01a2efdeae832f75)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_01a2efdeae832f75)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_01a2efdeae832f75)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_01a2efdeae832f75)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_01a2efdeae832f75)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_01a2efdeae832f75)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_01a2efdeae832f75)]
    fn reference_01a2efdeae832f75(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_01a2efdeae832f75"
        );
        std::hint::black_box(result)
    }
    fn setup_native_09c7364f25578431(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_09C7364F25578431,
        GROUP_NAME,
        "count_pcre_data_a_z0_9_09c7364f25578431"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_09c7364f25578431)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_09c7364f25578431)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_09c7364f25578431)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_09c7364f25578431)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_09c7364f25578431)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_09c7364f25578431)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_09c7364f25578431)]
    #[bench::zero_run(args = (7usize), setup = setup_native_09c7364f25578431)]
    #[bench::space_run(args = (8usize), setup = setup_native_09c7364f25578431)]
    #[bench::newline_run(args = (9usize), setup = setup_native_09c7364f25578431)]
    #[bench::alternating(args = (10usize), setup = setup_native_09c7364f25578431)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_09c7364f25578431)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_09c7364f25578431)]
    fn native_09c7364f25578431(input: support::Input) -> usize {
        let result = native_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_09c7364f25578431"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_09c7364f25578431(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_09C7364F25578431,
        GROUP_NAME,
        "count_rust_data_a_z0_9_09c7364f25578431"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_09c7364f25578431)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_09c7364f25578431)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_09c7364f25578431)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_09c7364f25578431)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_09c7364f25578431)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_09c7364f25578431)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_09c7364f25578431)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_09c7364f25578431)]
    #[bench::space_run(args = (8usize), setup = setup_rust_09c7364f25578431)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_09c7364f25578431)]
    #[bench::alternating(args = (10usize), setup = setup_rust_09c7364f25578431)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_09c7364f25578431)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_09c7364f25578431)]
    fn rust_09c7364f25578431(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_09c7364f25578431"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_09c7364f25578431(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_09C7364F25578431,
        GROUP_NAME,
        "count_rust_data_a_z0_9_09c7364f25578431"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_09c7364f25578431)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_09c7364f25578431)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_09c7364f25578431)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_09c7364f25578431)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_09c7364f25578431)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_09c7364f25578431)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_09c7364f25578431)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_09c7364f25578431)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_09c7364f25578431)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_09c7364f25578431)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_09c7364f25578431)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_09c7364f25578431)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_09c7364f25578431)]
    fn reference_09c7364f25578431(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_09c7364f25578431"
        );
        std::hint::black_box(result)
    }
    fn setup_native_34603ca2da32cbf8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_34603CA2DA32CBF8,
        GROUP_NAME,
        "count_pcre_cwe_0_9_34603ca2da32cbf8"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_34603ca2da32cbf8)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_34603ca2da32cbf8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_34603ca2da32cbf8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_34603ca2da32cbf8)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_34603ca2da32cbf8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_34603ca2da32cbf8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_34603ca2da32cbf8)]
    #[bench::zero_run(args = (7usize), setup = setup_native_34603ca2da32cbf8)]
    #[bench::space_run(args = (8usize), setup = setup_native_34603ca2da32cbf8)]
    #[bench::newline_run(args = (9usize), setup = setup_native_34603ca2da32cbf8)]
    #[bench::alternating(args = (10usize), setup = setup_native_34603ca2da32cbf8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_34603ca2da32cbf8)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_34603ca2da32cbf8)]
    fn native_34603ca2da32cbf8(input: support::Input) -> usize {
        let result = native_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_34603ca2da32cbf8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_34603ca2da32cbf8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_34603CA2DA32CBF8,
        GROUP_NAME,
        "count_rust_cwe_0_9_34603ca2da32cbf8"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_34603ca2da32cbf8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_34603ca2da32cbf8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_34603ca2da32cbf8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_34603ca2da32cbf8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_34603ca2da32cbf8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_34603ca2da32cbf8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_34603ca2da32cbf8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_34603ca2da32cbf8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_34603ca2da32cbf8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_34603ca2da32cbf8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_34603ca2da32cbf8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_34603ca2da32cbf8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_34603ca2da32cbf8)]
    fn rust_34603ca2da32cbf8(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_34603ca2da32cbf8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_34603ca2da32cbf8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_34603CA2DA32CBF8,
        GROUP_NAME,
        "count_rust_cwe_0_9_34603ca2da32cbf8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_34603ca2da32cbf8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_34603ca2da32cbf8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_34603ca2da32cbf8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_34603ca2da32cbf8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_34603ca2da32cbf8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_34603ca2da32cbf8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_34603ca2da32cbf8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_34603ca2da32cbf8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_34603ca2da32cbf8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_34603ca2da32cbf8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_34603ca2da32cbf8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_34603ca2da32cbf8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_34603ca2da32cbf8)]
    fn reference_34603ca2da32cbf8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_34603ca2da32cbf8"
        );
        std::hint::black_box(result)
    }
    fn setup_native_51e9797ae29403dd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_51E9797AE29403DD,
        GROUP_NAME,
        "count_pcre_collection_0_9_51e9797ae29403dd"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_51e9797ae29403dd)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_51e9797ae29403dd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_51e9797ae29403dd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_51e9797ae29403dd)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_51e9797ae29403dd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_51e9797ae29403dd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_51e9797ae29403dd)]
    #[bench::zero_run(args = (7usize), setup = setup_native_51e9797ae29403dd)]
    #[bench::space_run(args = (8usize), setup = setup_native_51e9797ae29403dd)]
    #[bench::newline_run(args = (9usize), setup = setup_native_51e9797ae29403dd)]
    #[bench::alternating(args = (10usize), setup = setup_native_51e9797ae29403dd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_51e9797ae29403dd)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_51e9797ae29403dd)]
    fn native_51e9797ae29403dd(input: support::Input) -> usize {
        let result = native_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_51e9797ae29403dd"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_51e9797ae29403dd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_51E9797AE29403DD,
        GROUP_NAME,
        "count_rust_collection_0_9_51e9797ae29403dd"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_51e9797ae29403dd)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_51e9797ae29403dd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_51e9797ae29403dd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_51e9797ae29403dd)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_51e9797ae29403dd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_51e9797ae29403dd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_51e9797ae29403dd)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_51e9797ae29403dd)]
    #[bench::space_run(args = (8usize), setup = setup_rust_51e9797ae29403dd)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_51e9797ae29403dd)]
    #[bench::alternating(args = (10usize), setup = setup_rust_51e9797ae29403dd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_51e9797ae29403dd)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_51e9797ae29403dd)]
    fn rust_51e9797ae29403dd(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_51e9797ae29403dd"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_51e9797ae29403dd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_51E9797AE29403DD,
        GROUP_NAME,
        "count_rust_collection_0_9_51e9797ae29403dd"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_51e9797ae29403dd)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_51e9797ae29403dd)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_51e9797ae29403dd)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_51e9797ae29403dd)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_51e9797ae29403dd)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_51e9797ae29403dd)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_51e9797ae29403dd)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_51e9797ae29403dd)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_51e9797ae29403dd)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_51e9797ae29403dd)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_51e9797ae29403dd)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_51e9797ae29403dd)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_51e9797ae29403dd)]
    fn reference_51e9797ae29403dd(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_51e9797ae29403dd"
        );
        std::hint::black_box(result)
    }
    fn setup_native_91daa73f94e93346(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_91DAA73F94E93346,
        GROUP_NAME,
        "count_pcre_a_za_z0_9_91daa73f94e93346"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_91daa73f94e93346)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_91daa73f94e93346)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_91daa73f94e93346)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_91daa73f94e93346)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_91daa73f94e93346)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_91daa73f94e93346)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_91daa73f94e93346)]
    #[bench::zero_run(args = (7usize), setup = setup_native_91daa73f94e93346)]
    #[bench::space_run(args = (8usize), setup = setup_native_91daa73f94e93346)]
    #[bench::newline_run(args = (9usize), setup = setup_native_91daa73f94e93346)]
    #[bench::alternating(args = (10usize), setup = setup_native_91daa73f94e93346)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_91daa73f94e93346)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_91daa73f94e93346)]
    fn native_91daa73f94e93346(input: support::Input) -> usize {
        let result = native_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_91daa73f94e93346"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_91daa73f94e93346(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_91DAA73F94E93346,
        GROUP_NAME,
        "count_rust_a_za_z0_9_91daa73f94e93346"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_91daa73f94e93346)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_91daa73f94e93346)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_91daa73f94e93346)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_91daa73f94e93346)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_91daa73f94e93346)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_91daa73f94e93346)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_91daa73f94e93346)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_91daa73f94e93346)]
    #[bench::space_run(args = (8usize), setup = setup_rust_91daa73f94e93346)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_91daa73f94e93346)]
    #[bench::alternating(args = (10usize), setup = setup_rust_91daa73f94e93346)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_91daa73f94e93346)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_91daa73f94e93346)]
    fn rust_91daa73f94e93346(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_91daa73f94e93346"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_91daa73f94e93346(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_91DAA73F94E93346,
        GROUP_NAME,
        "count_rust_a_za_z0_9_91daa73f94e93346"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_91daa73f94e93346)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_91daa73f94e93346)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_91daa73f94e93346)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_91daa73f94e93346)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_91daa73f94e93346)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_91daa73f94e93346)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_91daa73f94e93346)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_91daa73f94e93346)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_91daa73f94e93346)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_91daa73f94e93346)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_91daa73f94e93346)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_91daa73f94e93346)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_91daa73f94e93346)]
    fn reference_91daa73f94e93346(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_91daa73f94e93346"
        );
        std::hint::black_box(result)
    }
    fn setup_native_9336a36906aafb5c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_9336A36906AAFB5C,
        GROUP_NAME,
        "count_pcre_a_za_z0_9_9336a36906aafb5c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_9336a36906aafb5c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_9336a36906aafb5c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_9336a36906aafb5c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_9336a36906aafb5c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_9336a36906aafb5c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_9336a36906aafb5c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_9336a36906aafb5c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_9336a36906aafb5c)]
    #[bench::space_run(args = (8usize), setup = setup_native_9336a36906aafb5c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_9336a36906aafb5c)]
    #[bench::alternating(args = (10usize), setup = setup_native_9336a36906aafb5c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_9336a36906aafb5c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_9336a36906aafb5c)]
    fn native_9336a36906aafb5c(input: support::Input) -> usize {
        let result = native_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_9336a36906aafb5c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9336a36906aafb5c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9336A36906AAFB5C,
        GROUP_NAME,
        "count_rust_a_za_z0_9_9336a36906aafb5c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9336a36906aafb5c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9336a36906aafb5c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9336a36906aafb5c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9336a36906aafb5c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9336a36906aafb5c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9336a36906aafb5c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9336a36906aafb5c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9336a36906aafb5c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9336a36906aafb5c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9336a36906aafb5c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9336a36906aafb5c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9336a36906aafb5c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9336a36906aafb5c)]
    fn rust_9336a36906aafb5c(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9336a36906aafb5c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9336a36906aafb5c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9336A36906AAFB5C,
        GROUP_NAME,
        "count_rust_a_za_z0_9_9336a36906aafb5c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9336a36906aafb5c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9336a36906aafb5c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9336a36906aafb5c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9336a36906aafb5c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9336a36906aafb5c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9336a36906aafb5c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9336a36906aafb5c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9336a36906aafb5c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9336a36906aafb5c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9336a36906aafb5c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9336a36906aafb5c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9336a36906aafb5c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9336a36906aafb5c)]
    fn reference_9336a36906aafb5c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9336a36906aafb5c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ab2e1482a4f4f2e4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_AB2E1482A4F4F2E4,
        GROUP_NAME,
        "count_pcre_mid_0_9_ab2e1482a4f4f2e4"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ab2e1482a4f4f2e4)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ab2e1482a4f4f2e4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ab2e1482a4f4f2e4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ab2e1482a4f4f2e4)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ab2e1482a4f4f2e4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ab2e1482a4f4f2e4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ab2e1482a4f4f2e4)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ab2e1482a4f4f2e4)]
    #[bench::space_run(args = (8usize), setup = setup_native_ab2e1482a4f4f2e4)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ab2e1482a4f4f2e4)]
    #[bench::alternating(args = (10usize), setup = setup_native_ab2e1482a4f4f2e4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ab2e1482a4f4f2e4)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ab2e1482a4f4f2e4)]
    fn native_ab2e1482a4f4f2e4(input: support::Input) -> usize {
        let result = native_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ab2e1482a4f4f2e4"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ab2e1482a4f4f2e4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_AB2E1482A4F4F2E4,
        GROUP_NAME,
        "count_rust_mid_0_9_ab2e1482a4f4f2e4"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ab2e1482a4f4f2e4)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ab2e1482a4f4f2e4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ab2e1482a4f4f2e4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ab2e1482a4f4f2e4)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ab2e1482a4f4f2e4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ab2e1482a4f4f2e4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ab2e1482a4f4f2e4)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ab2e1482a4f4f2e4)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ab2e1482a4f4f2e4)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ab2e1482a4f4f2e4)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ab2e1482a4f4f2e4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ab2e1482a4f4f2e4)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ab2e1482a4f4f2e4)]
    fn rust_ab2e1482a4f4f2e4(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ab2e1482a4f4f2e4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ab2e1482a4f4f2e4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_AB2E1482A4F4F2E4,
        GROUP_NAME,
        "count_rust_mid_0_9_ab2e1482a4f4f2e4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ab2e1482a4f4f2e4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ab2e1482a4f4f2e4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ab2e1482a4f4f2e4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ab2e1482a4f4f2e4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ab2e1482a4f4f2e4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ab2e1482a4f4f2e4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ab2e1482a4f4f2e4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ab2e1482a4f4f2e4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ab2e1482a4f4f2e4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ab2e1482a4f4f2e4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ab2e1482a4f4f2e4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ab2e1482a4f4f2e4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ab2e1482a4f4f2e4)]
    fn reference_ab2e1482a4f4f2e4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ab2e1482a4f4f2e4"
        );
        std::hint::black_box(result)
    }
    fn setup_native_acf791f5e369f090(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_ACF791F5E369F090,
        GROUP_NAME,
        "count_pcre_0x_0_9a_f_acf791f5e369f090"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_acf791f5e369f090)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_acf791f5e369f090)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_acf791f5e369f090)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_acf791f5e369f090)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_acf791f5e369f090)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_acf791f5e369f090)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_acf791f5e369f090)]
    #[bench::zero_run(args = (7usize), setup = setup_native_acf791f5e369f090)]
    #[bench::space_run(args = (8usize), setup = setup_native_acf791f5e369f090)]
    #[bench::newline_run(args = (9usize), setup = setup_native_acf791f5e369f090)]
    #[bench::alternating(args = (10usize), setup = setup_native_acf791f5e369f090)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_acf791f5e369f090)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_acf791f5e369f090)]
    fn native_acf791f5e369f090(input: support::Input) -> usize {
        let result = native_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_acf791f5e369f090"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_acf791f5e369f090(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_ACF791F5E369F090,
        GROUP_NAME,
        "count_rust_0x_0_9a_f_acf791f5e369f090"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_acf791f5e369f090)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_acf791f5e369f090)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_acf791f5e369f090)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_acf791f5e369f090)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_acf791f5e369f090)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_acf791f5e369f090)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_acf791f5e369f090)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_acf791f5e369f090)]
    #[bench::space_run(args = (8usize), setup = setup_rust_acf791f5e369f090)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_acf791f5e369f090)]
    #[bench::alternating(args = (10usize), setup = setup_rust_acf791f5e369f090)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_acf791f5e369f090)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_acf791f5e369f090)]
    fn rust_acf791f5e369f090(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_acf791f5e369f090"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_acf791f5e369f090(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_ACF791F5E369F090,
        GROUP_NAME,
        "count_rust_0x_0_9a_f_acf791f5e369f090"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_acf791f5e369f090)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_acf791f5e369f090)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_acf791f5e369f090)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_acf791f5e369f090)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_acf791f5e369f090)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_acf791f5e369f090)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_acf791f5e369f090)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_acf791f5e369f090)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_acf791f5e369f090)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_acf791f5e369f090)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_acf791f5e369f090)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_acf791f5e369f090)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_acf791f5e369f090)]
    fn reference_acf791f5e369f090(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_acf791f5e369f090"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7d5997589ec1af11(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7D5997589EC1AF11,
        GROUP_NAME,
        "count_rust_copyuid_0_9_0_7d5997589ec1af11"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7d5997589ec1af11)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7d5997589ec1af11)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7d5997589ec1af11)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7d5997589ec1af11)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7d5997589ec1af11)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7d5997589ec1af11)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7d5997589ec1af11)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7d5997589ec1af11)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7d5997589ec1af11)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7d5997589ec1af11)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7d5997589ec1af11)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7d5997589ec1af11)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7d5997589ec1af11)]
    fn rust_7d5997589ec1af11(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7d5997589ec1af11"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7d5997589ec1af11(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7D5997589EC1AF11,
        GROUP_NAME,
        "count_rust_copyuid_0_9_0_7d5997589ec1af11"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7d5997589ec1af11)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7d5997589ec1af11)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7d5997589ec1af11)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7d5997589ec1af11)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7d5997589ec1af11)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7d5997589ec1af11)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7d5997589ec1af11)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7d5997589ec1af11)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7d5997589ec1af11)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7d5997589ec1af11)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7d5997589ec1af11)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7d5997589ec1af11)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7d5997589ec1af11)]
    fn reference_7d5997589ec1af11(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7d5997589ec1af11"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e7f288ddb781c3ed(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E7F288DDB781C3ED,
        GROUP_NAME,
        "count_rust_ok_copyuid_0_9_e7f288ddb781c3ed"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e7f288ddb781c3ed)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e7f288ddb781c3ed)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e7f288ddb781c3ed)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e7f288ddb781c3ed)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e7f288ddb781c3ed)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e7f288ddb781c3ed)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e7f288ddb781c3ed)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e7f288ddb781c3ed)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e7f288ddb781c3ed)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e7f288ddb781c3ed)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e7f288ddb781c3ed)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e7f288ddb781c3ed)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e7f288ddb781c3ed)]
    fn rust_e7f288ddb781c3ed(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e7f288ddb781c3ed"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e7f288ddb781c3ed(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E7F288DDB781C3ED,
        GROUP_NAME,
        "count_rust_ok_copyuid_0_9_e7f288ddb781c3ed"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e7f288ddb781c3ed)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e7f288ddb781c3ed)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e7f288ddb781c3ed)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e7f288ddb781c3ed)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e7f288ddb781c3ed)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e7f288ddb781c3ed)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e7f288ddb781c3ed)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e7f288ddb781c3ed)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e7f288ddb781c3ed)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e7f288ddb781c3ed)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e7f288ddb781c3ed)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e7f288ddb781c3ed)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e7f288ddb781c3ed)]
    fn reference_e7f288ddb781c3ed(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e7f288ddb781c3ed"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0a207b84f80b0cda(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0A207B84F80B0CDA,
        GROUP_NAME,
        "count_rust_appenduid_0_9_0_0a207b84f80b0cda"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0a207b84f80b0cda)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0a207b84f80b0cda)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0a207b84f80b0cda)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0a207b84f80b0cda)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0a207b84f80b0cda)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0a207b84f80b0cda)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0a207b84f80b0cda)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0a207b84f80b0cda)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0a207b84f80b0cda)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0a207b84f80b0cda)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0a207b84f80b0cda)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0a207b84f80b0cda)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0a207b84f80b0cda)]
    fn rust_0a207b84f80b0cda(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0a207b84f80b0cda"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0a207b84f80b0cda(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0A207B84F80B0CDA,
        GROUP_NAME,
        "count_rust_appenduid_0_9_0_0a207b84f80b0cda"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0a207b84f80b0cda)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0a207b84f80b0cda)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0a207b84f80b0cda)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0a207b84f80b0cda)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0a207b84f80b0cda)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0a207b84f80b0cda)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0a207b84f80b0cda)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0a207b84f80b0cda)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0a207b84f80b0cda)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0a207b84f80b0cda)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0a207b84f80b0cda)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0a207b84f80b0cda)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0a207b84f80b0cda)]
    fn reference_0a207b84f80b0cda(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0a207b84f80b0cda"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_06b08489324723f3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_06B08489324723F3,
        GROUP_NAME,
        "count_rust_http_0_9_200_06b08489324723f3"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_06b08489324723f3)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_06b08489324723f3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_06b08489324723f3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_06b08489324723f3)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_06b08489324723f3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_06b08489324723f3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_06b08489324723f3)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_06b08489324723f3)]
    #[bench::space_run(args = (8usize), setup = setup_rust_06b08489324723f3)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_06b08489324723f3)]
    #[bench::alternating(args = (10usize), setup = setup_rust_06b08489324723f3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_06b08489324723f3)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_06b08489324723f3)]
    fn rust_06b08489324723f3(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_06b08489324723f3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_06b08489324723f3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_06B08489324723F3,
        GROUP_NAME,
        "count_rust_http_0_9_200_06b08489324723f3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_06b08489324723f3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_06b08489324723f3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_06b08489324723f3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_06b08489324723f3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_06b08489324723f3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_06b08489324723f3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_06b08489324723f3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_06b08489324723f3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_06b08489324723f3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_06b08489324723f3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_06b08489324723f3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_06b08489324723f3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_06b08489324723f3)]
    fn reference_06b08489324723f3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_06b08489324723f3"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7249b2cf305bba32(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_7249B2CF305BBA32, GROUP_NAME, "count_rust_0_9_7249b2cf305bba32")]
    #[bench::empty(args = (0usize), setup = setup_rust_7249b2cf305bba32)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7249b2cf305bba32)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7249b2cf305bba32)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7249b2cf305bba32)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7249b2cf305bba32)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7249b2cf305bba32)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7249b2cf305bba32)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7249b2cf305bba32)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7249b2cf305bba32)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7249b2cf305bba32)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7249b2cf305bba32)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7249b2cf305bba32)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7249b2cf305bba32)]
    fn rust_7249b2cf305bba32(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7249b2cf305bba32"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7249b2cf305bba32(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7249B2CF305BBA32,
        GROUP_NAME,
        "count_rust_0_9_7249b2cf305bba32"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7249b2cf305bba32)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7249b2cf305bba32)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7249b2cf305bba32)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7249b2cf305bba32)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7249b2cf305bba32)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7249b2cf305bba32)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7249b2cf305bba32)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7249b2cf305bba32)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7249b2cf305bba32)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7249b2cf305bba32)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7249b2cf305bba32)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7249b2cf305bba32)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7249b2cf305bba32)]
    fn reference_7249b2cf305bba32(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7249b2cf305bba32"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7b78ae7138437109(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7B78AE7138437109,
        GROUP_NAME,
        "count_rust_data_a_z_base64_7b78ae7138437109"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7b78ae7138437109)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7b78ae7138437109)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7b78ae7138437109)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7b78ae7138437109)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7b78ae7138437109)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7b78ae7138437109)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7b78ae7138437109)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7b78ae7138437109)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7b78ae7138437109)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7b78ae7138437109)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7b78ae7138437109)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7b78ae7138437109)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7b78ae7138437109)]
    fn rust_7b78ae7138437109(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7b78ae7138437109"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7b78ae7138437109(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7B78AE7138437109,
        GROUP_NAME,
        "count_rust_data_a_z_base64_7b78ae7138437109"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7b78ae7138437109)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7b78ae7138437109)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7b78ae7138437109)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7b78ae7138437109)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7b78ae7138437109)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7b78ae7138437109)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7b78ae7138437109)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7b78ae7138437109)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7b78ae7138437109)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7b78ae7138437109)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7b78ae7138437109)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7b78ae7138437109)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7b78ae7138437109)]
    fn reference_7b78ae7138437109(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7b78ae7138437109"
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
                criterion::BenchmarkId::new(NATIVE_4A9FECDDCEA76DBB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_4a9fecddcea76dbb(regime);
                    bencher.iter(|| native_4a9fecddcea76dbb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4A9FECDDCEA76DBB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4a9fecddcea76dbb(regime);
                    bencher.iter(|| rust_4a9fecddcea76dbb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4A9FECDDCEA76DBB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4a9fecddcea76dbb(regime);
                    bencher.iter(|| reference_4a9fecddcea76dbb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_4ACC5ADDCECD6390.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_4acc5addcecd6390(regime);
                    bencher.iter(|| native_4acc5addcecd6390(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4ACC5ADDCECD6390.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4acc5addcecd6390(regime);
                    bencher.iter(|| rust_4acc5addcecd6390(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4ACC5ADDCECD6390.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4acc5addcecd6390(regime);
                    bencher.iter(|| reference_4acc5addcecd6390(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_5ED0E2FDFAECCF21.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_5ed0e2fdfaeccf21(regime);
                    bencher.iter(|| native_5ed0e2fdfaeccf21(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5ED0E2FDFAECCF21.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5ed0e2fdfaeccf21(regime);
                    bencher.iter(|| rust_5ed0e2fdfaeccf21(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5ED0E2FDFAECCF21.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5ed0e2fdfaeccf21(regime);
                    bencher.iter(|| reference_5ed0e2fdfaeccf21(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_700E0199EA0378F9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_700e0199ea0378f9(regime);
                    bencher.iter(|| native_700e0199ea0378f9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_700E0199EA0378F9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_700e0199ea0378f9(regime);
                    bencher.iter(|| rust_700e0199ea0378f9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_700E0199EA0378F9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_700e0199ea0378f9(regime);
                    bencher.iter(|| reference_700e0199ea0378f9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F0C2D37FC51CBE55.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f0c2d37fc51cbe55(regime);
                    bencher.iter(|| native_f0c2d37fc51cbe55(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F0C2D37FC51CBE55.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f0c2d37fc51cbe55(regime);
                    bencher.iter(|| rust_f0c2d37fc51cbe55(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F0C2D37FC51CBE55.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f0c2d37fc51cbe55(regime);
                    bencher.iter(|| reference_f0c2d37fc51cbe55(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_89BB29AEB6C50CB4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_89bb29aeb6c50cb4(regime);
                    bencher.iter(|| native_89bb29aeb6c50cb4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_89BB29AEB6C50CB4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_89bb29aeb6c50cb4(regime);
                    bencher.iter(|| rust_89bb29aeb6c50cb4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_89BB29AEB6C50CB4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_89bb29aeb6c50cb4(regime);
                    bencher.iter(|| reference_89bb29aeb6c50cb4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_0A2B3161C8505721.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_0a2b3161c8505721(regime);
                    bencher.iter(|| native_0a2b3161c8505721(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0A2B3161C8505721.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0a2b3161c8505721(regime);
                    bencher.iter(|| rust_0a2b3161c8505721(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0A2B3161C8505721.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0a2b3161c8505721(regime);
                    bencher.iter(|| reference_0a2b3161c8505721(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3871B129A2CF9EB4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3871b129a2cf9eb4(regime);
                    bencher.iter(|| rust_3871b129a2cf9eb4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3871B129A2CF9EB4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3871b129a2cf9eb4(regime);
                    bencher.iter(|| reference_3871b129a2cf9eb4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_70C168BADF056947.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_70c168badf056947(regime);
                    bencher.iter(|| native_70c168badf056947(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_70C168BADF056947.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_70c168badf056947(regime);
                    bencher.iter(|| rust_70c168badf056947(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_70C168BADF056947.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_70c168badf056947(regime);
                    bencher.iter(|| reference_70c168badf056947(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_6D18F8A175AB6761.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_6d18f8a175ab6761(regime);
                    bencher.iter(|| native_6d18f8a175ab6761(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6D18F8A175AB6761.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6d18f8a175ab6761(regime);
                    bencher.iter(|| rust_6d18f8a175ab6761(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6D18F8A175AB6761.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6d18f8a175ab6761(regime);
                    bencher.iter(|| reference_6d18f8a175ab6761(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_21C576E040D0A3B5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_21c576e040d0a3b5(regime);
                    bencher.iter(|| rust_21c576e040d0a3b5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_21C576E040D0A3B5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_21c576e040d0a3b5(regime);
                    bencher.iter(|| reference_21c576e040d0a3b5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_519E3F88C204430D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_519e3f88c204430d(regime);
                    bencher.iter(|| rust_519e3f88c204430d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_519E3F88C204430D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_519e3f88c204430d(regime);
                    bencher.iter(|| reference_519e3f88c204430d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_3748050F92B04698.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_3748050f92b04698(regime);
                    bencher.iter(|| native_3748050f92b04698(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3748050F92B04698.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3748050f92b04698(regime);
                    bencher.iter(|| rust_3748050f92b04698(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3748050F92B04698.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3748050f92b04698(regime);
                    bencher.iter(|| reference_3748050f92b04698(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_0EEEA27835256C40.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_0eeea27835256c40(regime);
                    bencher.iter(|| native_0eeea27835256c40(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0EEEA27835256C40.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0eeea27835256c40(regime);
                    bencher.iter(|| rust_0eeea27835256c40(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0EEEA27835256C40.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0eeea27835256c40(regime);
                    bencher.iter(|| reference_0eeea27835256c40(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E392C3D126637AE6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e392c3d126637ae6(regime);
                    bencher.iter(|| native_e392c3d126637ae6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E392C3D126637AE6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e392c3d126637ae6(regime);
                    bencher.iter(|| rust_e392c3d126637ae6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E392C3D126637AE6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e392c3d126637ae6(regime);
                    bencher.iter(|| reference_e392c3d126637ae6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_80088EE03CCCBAB3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_80088ee03cccbab3(regime);
                    bencher.iter(|| rust_80088ee03cccbab3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_80088EE03CCCBAB3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_80088ee03cccbab3(regime);
                    bencher.iter(|| reference_80088ee03cccbab3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7E185B82E38B9D3C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7e185b82e38b9d3c(regime);
                    bencher.iter(|| rust_7e185b82e38b9d3c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7E185B82E38B9D3C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7e185b82e38b9d3c(regime);
                    bencher.iter(|| reference_7e185b82e38b9d3c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FAA4EC4FE0CEEDE2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_faa4ec4fe0ceede2(regime);
                    bencher.iter(|| rust_faa4ec4fe0ceede2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FAA4EC4FE0CEEDE2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_faa4ec4fe0ceede2(regime);
                    bencher.iter(|| reference_faa4ec4fe0ceede2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_01A2EFDEAE832F75.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_01a2efdeae832f75(regime);
                    bencher.iter(|| native_01a2efdeae832f75(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_01A2EFDEAE832F75.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_01a2efdeae832f75(regime);
                    bencher.iter(|| rust_01a2efdeae832f75(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_01A2EFDEAE832F75.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_01a2efdeae832f75(regime);
                    bencher.iter(|| reference_01a2efdeae832f75(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_09C7364F25578431.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_09c7364f25578431(regime);
                    bencher.iter(|| native_09c7364f25578431(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_09C7364F25578431.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_09c7364f25578431(regime);
                    bencher.iter(|| rust_09c7364f25578431(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_09C7364F25578431.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_09c7364f25578431(regime);
                    bencher.iter(|| reference_09c7364f25578431(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_34603CA2DA32CBF8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_34603ca2da32cbf8(regime);
                    bencher.iter(|| native_34603ca2da32cbf8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_34603CA2DA32CBF8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_34603ca2da32cbf8(regime);
                    bencher.iter(|| rust_34603ca2da32cbf8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_34603CA2DA32CBF8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_34603ca2da32cbf8(regime);
                    bencher.iter(|| reference_34603ca2da32cbf8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_51E9797AE29403DD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_51e9797ae29403dd(regime);
                    bencher.iter(|| native_51e9797ae29403dd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_51E9797AE29403DD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_51e9797ae29403dd(regime);
                    bencher.iter(|| rust_51e9797ae29403dd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_51E9797AE29403DD.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_51e9797ae29403dd(regime);
                    bencher.iter(|| reference_51e9797ae29403dd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_91DAA73F94E93346.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_91daa73f94e93346(regime);
                    bencher.iter(|| native_91daa73f94e93346(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_91DAA73F94E93346.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_91daa73f94e93346(regime);
                    bencher.iter(|| rust_91daa73f94e93346(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_91DAA73F94E93346.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_91daa73f94e93346(regime);
                    bencher.iter(|| reference_91daa73f94e93346(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_9336A36906AAFB5C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_9336a36906aafb5c(regime);
                    bencher.iter(|| native_9336a36906aafb5c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9336A36906AAFB5C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9336a36906aafb5c(regime);
                    bencher.iter(|| rust_9336a36906aafb5c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9336A36906AAFB5C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9336a36906aafb5c(regime);
                    bencher.iter(|| reference_9336a36906aafb5c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_AB2E1482A4F4F2E4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ab2e1482a4f4f2e4(regime);
                    bencher.iter(|| native_ab2e1482a4f4f2e4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_AB2E1482A4F4F2E4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ab2e1482a4f4f2e4(regime);
                    bencher.iter(|| rust_ab2e1482a4f4f2e4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_AB2E1482A4F4F2E4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ab2e1482a4f4f2e4(regime);
                    bencher.iter(|| reference_ab2e1482a4f4f2e4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_ACF791F5E369F090.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_acf791f5e369f090(regime);
                    bencher.iter(|| native_acf791f5e369f090(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_ACF791F5E369F090.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_acf791f5e369f090(regime);
                    bencher.iter(|| rust_acf791f5e369f090(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_ACF791F5E369F090.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_acf791f5e369f090(regime);
                    bencher.iter(|| reference_acf791f5e369f090(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7D5997589EC1AF11.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7d5997589ec1af11(regime);
                    bencher.iter(|| rust_7d5997589ec1af11(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7D5997589EC1AF11.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7d5997589ec1af11(regime);
                    bencher.iter(|| reference_7d5997589ec1af11(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E7F288DDB781C3ED.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e7f288ddb781c3ed(regime);
                    bencher.iter(|| rust_e7f288ddb781c3ed(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E7F288DDB781C3ED.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e7f288ddb781c3ed(regime);
                    bencher.iter(|| reference_e7f288ddb781c3ed(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0A207B84F80B0CDA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0a207b84f80b0cda(regime);
                    bencher.iter(|| rust_0a207b84f80b0cda(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0A207B84F80B0CDA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0a207b84f80b0cda(regime);
                    bencher.iter(|| reference_0a207b84f80b0cda(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_06B08489324723F3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_06b08489324723f3(regime);
                    bencher.iter(|| rust_06b08489324723f3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_06B08489324723F3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_06b08489324723f3(regime);
                    bencher.iter(|| reference_06b08489324723f3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7249B2CF305BBA32.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7249b2cf305bba32(regime);
                    bencher.iter(|| rust_7249b2cf305bba32(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7249B2CF305BBA32.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7249b2cf305bba32(regime);
                    bencher.iter(|| reference_7249b2cf305bba32(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7B78AE7138437109.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7b78ae7138437109(regime);
                    bencher.iter(|| rust_7b78ae7138437109(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7B78AE7138437109.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7b78ae7138437109(regime);
                    bencher.iter(|| reference_7b78ae7138437109(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_4A9FECDDCEA76DBB , RUST_4A9FECDDCEA76DBB , REFERENCE_4A9FECDDCEA76DBB , NATIVE_4ACC5ADDCECD6390 , RUST_4ACC5ADDCECD6390 , REFERENCE_4ACC5ADDCECD6390 , NATIVE_5ED0E2FDFAECCF21 , RUST_5ED0E2FDFAECCF21 , REFERENCE_5ED0E2FDFAECCF21 , NATIVE_700E0199EA0378F9 , RUST_700E0199EA0378F9 , REFERENCE_700E0199EA0378F9 , NATIVE_F0C2D37FC51CBE55 , RUST_F0C2D37FC51CBE55 , REFERENCE_F0C2D37FC51CBE55 , NATIVE_89BB29AEB6C50CB4 , RUST_89BB29AEB6C50CB4 , REFERENCE_89BB29AEB6C50CB4 , NATIVE_0A2B3161C8505721 , RUST_0A2B3161C8505721 , REFERENCE_0A2B3161C8505721 , RUST_3871B129A2CF9EB4 , REFERENCE_3871B129A2CF9EB4 , NATIVE_70C168BADF056947 , RUST_70C168BADF056947 , REFERENCE_70C168BADF056947 , NATIVE_6D18F8A175AB6761 , RUST_6D18F8A175AB6761 , REFERENCE_6D18F8A175AB6761 , RUST_21C576E040D0A3B5 , REFERENCE_21C576E040D0A3B5 , RUST_519E3F88C204430D , REFERENCE_519E3F88C204430D , NATIVE_3748050F92B04698 , RUST_3748050F92B04698 , REFERENCE_3748050F92B04698 , NATIVE_0EEEA27835256C40 , RUST_0EEEA27835256C40 , REFERENCE_0EEEA27835256C40 , NATIVE_E392C3D126637AE6 , RUST_E392C3D126637AE6 , REFERENCE_E392C3D126637AE6 , RUST_80088EE03CCCBAB3 , REFERENCE_80088EE03CCCBAB3 , RUST_7E185B82E38B9D3C , REFERENCE_7E185B82E38B9D3C , RUST_FAA4EC4FE0CEEDE2 , REFERENCE_FAA4EC4FE0CEEDE2 , NATIVE_01A2EFDEAE832F75 , RUST_01A2EFDEAE832F75 , REFERENCE_01A2EFDEAE832F75 , NATIVE_09C7364F25578431 , RUST_09C7364F25578431 , REFERENCE_09C7364F25578431 , NATIVE_34603CA2DA32CBF8 , RUST_34603CA2DA32CBF8 , REFERENCE_34603CA2DA32CBF8 , NATIVE_51E9797AE29403DD , RUST_51E9797AE29403DD , REFERENCE_51E9797AE29403DD , NATIVE_91DAA73F94E93346 , RUST_91DAA73F94E93346 , REFERENCE_91DAA73F94E93346 , NATIVE_9336A36906AAFB5C , RUST_9336A36906AAFB5C , REFERENCE_9336A36906AAFB5C , NATIVE_AB2E1482A4F4F2E4 , RUST_AB2E1482A4F4F2E4 , REFERENCE_AB2E1482A4F4F2E4 , NATIVE_ACF791F5E369F090 , RUST_ACF791F5E369F090 , REFERENCE_ACF791F5E369F090 , RUST_7D5997589EC1AF11 , REFERENCE_7D5997589EC1AF11 , RUST_E7F288DDB781C3ED , REFERENCE_E7F288DDB781C3ED , RUST_0A207B84F80B0CDA , REFERENCE_0A207B84F80B0CDA , RUST_06B08489324723F3 , REFERENCE_06B08489324723F3 , RUST_7249B2CF305BBA32 , REFERENCE_7249B2CF305BBA32 , RUST_7B78AE7138437109 , REFERENCE_7B78AE7138437109] , } , } ,);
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
