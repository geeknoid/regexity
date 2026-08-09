//! Count workloads for related pcre expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_pcre_repeat_ascii_008";
regexity::regex!(
    Native0,
    "\\{ ?47, 98, 105, 110, 47, 98, 97, 115, 104",
    dialect = Pcre
);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(
    Rust0,
    "\\{ ?47, 98, 105, 110, 47, 98, 97, 115, 104",
    dialect = Rust
);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(Native1, "\\{ ?47, 98, 105, 110, 47, 98, 97", dialect = Pcre);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "\\{ ?47, 98, 105, 110, 47, 98, 97", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(Native2, "\\{ ?99, 109, 100}", dialect = Pcre);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, "\\{ ?99, 109, 100}", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(Native3, "https?://api\\.rubyonrails\\.org", dialect = Pcre);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Rust3, "https?://api\\.rubyonrails\\.org", dialect = Rust);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(Native4, "\\{ ?103, 101, 116, 82, 117, 110", dialect = Pcre);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Rust4, "\\{ ?103, 101, 116, 82, 117, 110", dialect = Rust);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(Native5, "## ? '<arg>' : s#[:=]i", dialect = Pcre);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Rust5, "## ? '<arg>' : s#[:=]i", dialect = Rust);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(Native6, "re?st(\\.txt)?", dialect = Pcre);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Rust6, "re?st(\\.txt)?", dialect = Rust);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(
    Native7,
    "p[\\^]?o[\\^]?w[\\^]?e[\\^]?r[\\^]?s[\\^]?h[\\^]?e[\\^]?l\\^l",
    dialect = Pcre
);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(
    Rust7,
    "p[\\^]?o[\\^]?w[\\^]?e[\\^]?r[\\^]?s[\\^]?h[\\^]?e[\\^]?l\\^l",
    dialect = Rust
);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(
    Native8,
    "p\\^o[\\^]?w[\\^]?e[\\^]?r[\\^]?s[\\^]?h[\\^]?e[\\^]?l[\\^]?l",
    dialect = Pcre
);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(
    Rust8,
    "p\\^o[\\^]?w[\\^]?e[\\^]?r[\\^]?s[\\^]?h[\\^]?e[\\^]?l[\\^]?l",
    dialect = Rust
);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(Native9, "[a-zA-Z0-9:_]+", dialect = Pcre);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Rust9, "[a-zA-Z0-9:_]+", dialect = Rust);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(Native10, "[\\x00-\\x1F\\x7F]+", dialect = Pcre);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Rust10, "[\\x00-\\x1F\\x7F]+", dialect = Rust);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(Native11, "[a-z0-9\\-.]+", dialect = Pcre);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Rust11, "[a-z0-9\\-.]+", dialect = Rust);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(Native12, "[0-9a-zA-Z_\\\\\\\\]+", dialect = Pcre);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Rust12, "[0-9a-zA-Z_\\\\\\\\]+", dialect = Rust);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(Native13, "[a-zA-Z0-9]+", dialect = Pcre);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(Rust13, "[a-zA-Z0-9]+", dialect = Rust);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(Native14, "[\\\\\\/:\"*?&<>|]+", dialect = Pcre);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(Rust14, "[\\\\\\/:\"*?&<>|]+", dialect = Rust);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(Native15, "[[:blank:]\\r]+", dialect = Pcre);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Rust15, "[[:blank:]\\r]+", dialect = Rust);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(Native16, "(90){2,20}", dialect = Pcre);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(Rust16, "(90){2,20}", dialect = Rust);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(Native17, "[0-9a-fA-F]{256}", dialect = Pcre);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(Rust17, "[0-9a-fA-F]{256}", dialect = Rust);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(Native18, "[\\x01-\\x7F]{44}", dialect = Pcre);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(Rust18, "[\\x01-\\x7F]{44}", dialect = Rust);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(Native19, "[0-9a-fA-F]{128}", dialect = Pcre);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(Rust19, "[0-9a-fA-F]{128}", dialect = Rust);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(Native20, "[[:xdigit:]]{31,80}", dialect = Pcre);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(Rust20, "[[:xdigit:]]{31,80}", dialect = Rust);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(Native21, "[0-9a-fA-F]{48}", dialect = Pcre);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(Rust21, "[0-9a-fA-F]{48}", dialect = Rust);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(Native22, "[0-9a-fA-F]{64}", dialect = Pcre);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(Rust22, "[0-9a-fA-F]{64}", dialect = Rust);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(Native23, "[0-9A-F]{2,4}", dialect = Pcre);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(Rust23, "[0-9A-F]{2,4}", dialect = Rust);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(Native24, "[0-9a-fA-F]{20}", dialect = Pcre);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(Rust24, "[0-9a-fA-F]{20}", dialect = Rust);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(Native25, "[0-9a-fA-F]{32}", dialect = Pcre);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(Rust25, "[0-9a-fA-F]{32}", dialect = Rust);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(Native26, "[a-z0-9]{40}", dialect = Pcre);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(Rust26, "[a-z0-9]{40}", dialect = Rust);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(Native27, "[39 30]{2,20}", dialect = Pcre);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(Rust27, "[39 30]{2,20}", dialect = Rust);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(Native28, "[ \\{\\}\\)\\],;]*", dialect = Pcre);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(Rust28, "[ \\{\\}\\)\\],;]*", dialect = Rust);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(Native29, "[A-Za-z0-9_]{0,63}", dialect = Pcre);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(Rust29, "[A-Za-z0-9_]{0,63}", dialect = Rust);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
static ENTRIES: [support::Entry; 30usize] = [
    support::Entry {
        local: 0usize,
        index: 8430usize,
        id: "c935bbd54ac29137",
        pattern: "\\{ ?47, 98, 105, 110, 47, 98, 97, 115, 104",
        engine: "YARA regex",
        url: "https://github.com/Neo23x0/signature-base/blob/e737ebd96c27a52ee99485d4d3e02e9c256d1d3a/yara/gen_webshells.yar",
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
        index: 8429usize,
        id: "cb03fcb98b6fddcb",
        pattern: "\\{ ?47, 98, 105, 110, 47, 98, 97",
        engine: "YARA regex",
        url: "https://github.com/Neo23x0/signature-base/blob/e737ebd96c27a52ee99485d4d3e02e9c256d1d3a/yara/gen_webshells.yar",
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
        index: 8432usize,
        id: "e694a7d352db457b",
        pattern: "\\{ ?99, 109, 100}",
        engine: "YARA regex",
        url: "https://github.com/Neo23x0/signature-base/blob/e737ebd96c27a52ee99485d4d3e02e9c256d1d3a/yara/gen_webshells.yar",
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
        index: 13427usize,
        id: "f1d0188121200c97",
        pattern: "https?://api\\.rubyonrails\\.org",
        engine: "Ruby Onigmo",
        url: "https://github.com/rails/rails/blob/e1f496d774049d0125b6128525d1bd3bff10e8f8/guides/rails_guides/markdown/renderer.rb",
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
        index: 8427usize,
        id: "fbf4a8e0abb4a7ec",
        pattern: "\\{ ?103, 101, 116, 82, 117, 110",
        engine: "YARA regex",
        url: "https://github.com/Neo23x0/signature-base/blob/e737ebd96c27a52ee99485d4d3e02e9c256d1d3a/yara/gen_webshells.yar",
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
        index: 305usize,
        id: "fecce1553bb5977a",
        pattern: "## ? '<arg>' : s#[:=]i",
        engine: "Perl Regexp",
        url: "https://github.com/git/git/blob/f78ce2f7b6df702f93d40b85d6bda92a3f65da79/git-svn.perl",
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
        index: 13686usize,
        id: "a08a74fcb45c74d4",
        pattern: "re?st(\\.txt)?",
        engine: "Ruby Onigmo",
        url: "https://github.com/gitlabhq/gitlabhq/blob/97b62765a0f7057825987fa10b274a48b677b047/app/models/wiki.rb",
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
        index: 13619usize,
        id: "3a86efb29f04c136",
        pattern: "p[\\^]?o[\\^]?w[\\^]?e[\\^]?r[\\^]?s[\\^]?h[\\^]?e[\\^]?l\\^l",
        engine: "YARA regex",
        url: "https://github.com/Neo23x0/signature-base/blob/e737ebd96c27a52ee99485d4d3e02e9c256d1d3a/yara/gen_powershell_obfuscation.yar",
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
        index: 13620usize,
        id: "ea8e0b8a1d324420",
        pattern: "p\\^o[\\^]?w[\\^]?e[\\^]?r[\\^]?s[\\^]?h[\\^]?e[\\^]?l[\\^]?l",
        engine: "YARA regex",
        url: "https://github.com/Neo23x0/signature-base/blob/e737ebd96c27a52ee99485d4d3e02e9c256d1d3a/yara/gen_powershell_obfuscation.yar",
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
        index: 6155usize,
        id: "021eaea057641dd3",
        pattern: "[a-zA-Z0-9:_]+",
        engine: "PHP PCRE2",
        url: "https://github.com/roundcube/roundcubemail/blob/3283b0e9e86f38e73d8f3736857d48ab9c175867/plugins/managesieve/lib/Roundcube/rcube_sieve_script.php",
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
        index: 5810usize,
        id: "06048a17ff3db393",
        pattern: "[\\x00-\\x1F\\x7F]+",
        engine: "Perl Regexp",
        url: "https://github.com/bugzilla/bugzilla/blob/5756ec67b506c20ff4b2c32d80e6fcf35e536b76/Bugzilla/Util.pm",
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
        index: 6133usize,
        id: "20f1da1d1436cfb7",
        pattern: "[a-z0-9\\-.]+",
        engine: "Ruby Onigmo",
        url: "https://github.com/sinatra/sinatra/blob/cb22afd7902b566b6eaba6c4ea89739494a65d12/rack-protection/lib/rack/protection/host_authorization.rb",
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
        index: 5518usize,
        id: "4562f13d65b72911",
        pattern: "[0-9a-zA-Z_\\\\\\\\]+",
        engine: "W3C XML Schema regex",
        url: "https://github.com/magento/data-migration-tool/blob/06126f33b1972f138aef2464f9e15f193a3df730/etc/map.xsd",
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
        index: 6163usize,
        id: "8cceb9af7e4ae1d4",
        pattern: "[a-zA-Z0-9]+",
        engine: "PHP PCRE2",
        url: "https://github.com/WordPress/wordpress-develop/blob/3f5fdc537810c3b11f8084f3d35398edad5f8f35/src/wp-includes/shortcodes.php",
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
        index: 5667usize,
        id: "ab46e00c295a3564",
        pattern: "[\\\\\\/:\"*?&<>|]+",
        engine: "PHP PCRE2",
        url: "https://github.com/getgrav/grav/blob/893845561609a74f92cc08a2dd6ed458bcf3734c/system/src/Grav/Console/Gpm/InstallCommand.php",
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
        index: 5610usize,
        id: "b0b1b491c8322448",
        pattern: "[[:blank:]\\r]+",
        engine: "Ruby Onigmo",
        url: "https://github.com/puppetlabs/puppet/blob/e227c27540975c25aa22d533a52424a9d2fc886a/lib/puppet/pops/parser/lexer2.rb",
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
        index: 758usize,
        id: "cce96bba5397e609",
        pattern: "(90){2,20}",
        engine: "YARA regex",
        url: "https://github.com/Yara-Rules/rules/blob/0f93570194a80d2f2032869055808b0ddcdfb360/maldocs/maldoc_somerules.yar",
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
        index: 5503usize,
        id: "21d1c0a8ee5cd9cc",
        pattern: "[0-9a-fA-F]{256}",
        engine: "YARA regex",
        url: "https://github.com/Yara-Rules/rules/blob/0f93570194a80d2f2032869055808b0ddcdfb360/crypto/crypto_signatures.yar",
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
        index: 5820usize,
        id: "3a5d38016f7b6488",
        pattern: "[\\x01-\\x7F]{44}",
        engine: "YARA regex",
        url: "https://github.com/Yara-Rules/rules/blob/0f93570194a80d2f2032869055808b0ddcdfb360/cve_rules/CVE-2017-11882.yar",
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
        index: 5501usize,
        id: "45c44ba07649da50",
        pattern: "[0-9a-fA-F]{128}",
        engine: "YARA regex",
        url: "https://github.com/Yara-Rules/rules/blob/0f93570194a80d2f2032869055808b0ddcdfb360/crypto/crypto_signatures.yar",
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
        index: 5614usize,
        id: "76c3e6f4034d34fc",
        pattern: "[[:xdigit:]]{31,80}",
        engine: "PHP PCRE2",
        url: "https://github.com/matomo-org/matomo/blob/0dc026007b69a7da2294e3f8ae51270937ec9206/core/Twig.php",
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
        index: 5505usize,
        id: "88fa7d5631a43f5f",
        pattern: "[0-9a-fA-F]{48}",
        engine: "YARA regex",
        url: "https://github.com/Yara-Rules/rules/blob/0f93570194a80d2f2032869055808b0ddcdfb360/crypto/crypto_signatures.yar",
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
        index: 5506usize,
        id: "9afed3563c0b7e81",
        pattern: "[0-9a-fA-F]{64}",
        engine: "YARA regex",
        url: "https://github.com/Yara-Rules/rules/blob/0f93570194a80d2f2032869055808b0ddcdfb360/crypto/crypto_signatures.yar",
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
        index: 5482usize,
        id: "bca3efd2193c0849",
        pattern: "[0-9A-F]{2,4}",
        engine: "W3C XML Schema regex",
        url: "https://github.com/gematik/api-telematik/blob/31dd17b7dbe76ba6016318a2dfdd028e63598419/ext/charset.xsd",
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
        index: 5502usize,
        id: "bd4577564f5a6a51",
        pattern: "[0-9a-fA-F]{20}",
        engine: "YARA regex",
        url: "https://github.com/Yara-Rules/rules/blob/0f93570194a80d2f2032869055808b0ddcdfb360/crypto/crypto_signatures.yar",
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
        index: 5504usize,
        id: "c6629c5654a4c768",
        pattern: "[0-9a-fA-F]{32}",
        engine: "YARA regex",
        url: "https://github.com/Yara-Rules/rules/blob/0f93570194a80d2f2032869055808b0ddcdfb360/crypto/crypto_signatures.yar",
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
        index: 6140usize,
        id: "ca79e6c286fcd967",
        pattern: "[a-z0-9]{40}",
        engine: "PHP PCRE2",
        url: "https://github.com/MISP/MISP/blob/843b67445060e4da71ebf75cc4a9646c301f749d/app/Model/AppModel.php",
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
        index: 5523usize,
        id: "d2087e728dde48b4",
        pattern: "[39 30]{2,20}",
        engine: "YARA regex",
        url: "https://github.com/Yara-Rules/rules/blob/0f93570194a80d2f2032869055808b0ddcdfb360/maldocs/maldoc_somerules.yar",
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
        index: 5314usize,
        id: "ad652a062762848e",
        pattern: "[ \\{\\}\\)\\],;]*",
        engine: "Perl Regexp",
        url: "https://github.com/bestpractical/rt/blob/9bfed949a4e5cff52260fac4493723c74819ee74/lib/RT/I18N/Extract.pm",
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
        index: 5585usize,
        id: "a109a3e1fe58cd41",
        pattern: "[A-Za-z0-9_]{0,63}",
        engine: "W3C XML Schema regex",
        url: "https://github.com/Autodesk/AutomaticComponentToolkit/blob/33422936d34156d0d683e8ab363a8e10b14491c6/Source/ACT.xsd",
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
];
mod measurements {
    use super::*;
    fn setup_rust_c935bbd54ac29137(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C935BBD54AC29137,
        GROUP_NAME,
        "count_rust_47_98_105_110_c935bbd54ac29137"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c935bbd54ac29137)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c935bbd54ac29137)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c935bbd54ac29137)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c935bbd54ac29137)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c935bbd54ac29137)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c935bbd54ac29137)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c935bbd54ac29137)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c935bbd54ac29137)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c935bbd54ac29137)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c935bbd54ac29137)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c935bbd54ac29137)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c935bbd54ac29137)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c935bbd54ac29137)]
    fn rust_c935bbd54ac29137(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c935bbd54ac29137"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c935bbd54ac29137(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C935BBD54AC29137,
        GROUP_NAME,
        "count_rust_47_98_105_110_c935bbd54ac29137"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c935bbd54ac29137)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c935bbd54ac29137)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c935bbd54ac29137)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c935bbd54ac29137)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c935bbd54ac29137)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c935bbd54ac29137)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c935bbd54ac29137)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c935bbd54ac29137)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c935bbd54ac29137)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c935bbd54ac29137)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c935bbd54ac29137)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c935bbd54ac29137)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c935bbd54ac29137)]
    fn reference_c935bbd54ac29137(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c935bbd54ac29137"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_cb03fcb98b6fddcb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_CB03FCB98B6FDDCB,
        GROUP_NAME,
        "count_rust_47_98_105_110_cb03fcb98b6fddcb"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_cb03fcb98b6fddcb)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_cb03fcb98b6fddcb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_cb03fcb98b6fddcb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_cb03fcb98b6fddcb)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_cb03fcb98b6fddcb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_cb03fcb98b6fddcb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_cb03fcb98b6fddcb)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_cb03fcb98b6fddcb)]
    #[bench::space_run(args = (8usize), setup = setup_rust_cb03fcb98b6fddcb)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_cb03fcb98b6fddcb)]
    #[bench::alternating(args = (10usize), setup = setup_rust_cb03fcb98b6fddcb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_cb03fcb98b6fddcb)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_cb03fcb98b6fddcb)]
    fn rust_cb03fcb98b6fddcb(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_cb03fcb98b6fddcb"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_cb03fcb98b6fddcb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CB03FCB98B6FDDCB,
        GROUP_NAME,
        "count_rust_47_98_105_110_cb03fcb98b6fddcb"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_cb03fcb98b6fddcb)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_cb03fcb98b6fddcb)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_cb03fcb98b6fddcb)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_cb03fcb98b6fddcb)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_cb03fcb98b6fddcb)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_cb03fcb98b6fddcb)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_cb03fcb98b6fddcb)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_cb03fcb98b6fddcb)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_cb03fcb98b6fddcb)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_cb03fcb98b6fddcb)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_cb03fcb98b6fddcb)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_cb03fcb98b6fddcb)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_cb03fcb98b6fddcb)]
    fn reference_cb03fcb98b6fddcb(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_cb03fcb98b6fddcb"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e694a7d352db457b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E694A7D352DB457B,
        GROUP_NAME,
        "count_rust_99_109_100_e694a7d352db457b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e694a7d352db457b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e694a7d352db457b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e694a7d352db457b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e694a7d352db457b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e694a7d352db457b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e694a7d352db457b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e694a7d352db457b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e694a7d352db457b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e694a7d352db457b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e694a7d352db457b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e694a7d352db457b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e694a7d352db457b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e694a7d352db457b)]
    fn rust_e694a7d352db457b(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e694a7d352db457b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e694a7d352db457b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E694A7D352DB457B,
        GROUP_NAME,
        "count_rust_99_109_100_e694a7d352db457b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e694a7d352db457b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e694a7d352db457b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e694a7d352db457b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e694a7d352db457b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e694a7d352db457b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e694a7d352db457b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e694a7d352db457b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e694a7d352db457b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e694a7d352db457b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e694a7d352db457b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e694a7d352db457b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e694a7d352db457b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e694a7d352db457b)]
    fn reference_e694a7d352db457b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e694a7d352db457b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f1d0188121200c97(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F1D0188121200C97,
        GROUP_NAME,
        "count_rust_https_api_rubyonrails_org_f1d0188121200c97"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f1d0188121200c97)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f1d0188121200c97)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f1d0188121200c97)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f1d0188121200c97)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f1d0188121200c97)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f1d0188121200c97)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f1d0188121200c97)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f1d0188121200c97)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f1d0188121200c97)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f1d0188121200c97)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f1d0188121200c97)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f1d0188121200c97)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f1d0188121200c97)]
    fn rust_f1d0188121200c97(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f1d0188121200c97"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f1d0188121200c97(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F1D0188121200C97,
        GROUP_NAME,
        "count_rust_https_api_rubyonrails_org_f1d0188121200c97"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f1d0188121200c97)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f1d0188121200c97)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f1d0188121200c97)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f1d0188121200c97)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f1d0188121200c97)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f1d0188121200c97)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f1d0188121200c97)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f1d0188121200c97)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f1d0188121200c97)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f1d0188121200c97)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f1d0188121200c97)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f1d0188121200c97)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f1d0188121200c97)]
    fn reference_f1d0188121200c97(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f1d0188121200c97"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_fbf4a8e0abb4a7ec(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_FBF4A8E0ABB4A7EC,
        GROUP_NAME,
        "count_rust_103_101_116_82_fbf4a8e0abb4a7ec"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_fbf4a8e0abb4a7ec)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_fbf4a8e0abb4a7ec)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_fbf4a8e0abb4a7ec)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_fbf4a8e0abb4a7ec)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_fbf4a8e0abb4a7ec)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_fbf4a8e0abb4a7ec)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_fbf4a8e0abb4a7ec)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_fbf4a8e0abb4a7ec)]
    #[bench::space_run(args = (8usize), setup = setup_rust_fbf4a8e0abb4a7ec)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_fbf4a8e0abb4a7ec)]
    #[bench::alternating(args = (10usize), setup = setup_rust_fbf4a8e0abb4a7ec)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_fbf4a8e0abb4a7ec)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_fbf4a8e0abb4a7ec)]
    fn rust_fbf4a8e0abb4a7ec(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_fbf4a8e0abb4a7ec"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_fbf4a8e0abb4a7ec(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FBF4A8E0ABB4A7EC,
        GROUP_NAME,
        "count_rust_103_101_116_82_fbf4a8e0abb4a7ec"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_fbf4a8e0abb4a7ec)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_fbf4a8e0abb4a7ec)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_fbf4a8e0abb4a7ec)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_fbf4a8e0abb4a7ec)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_fbf4a8e0abb4a7ec)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_fbf4a8e0abb4a7ec)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_fbf4a8e0abb4a7ec)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_fbf4a8e0abb4a7ec)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_fbf4a8e0abb4a7ec)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_fbf4a8e0abb4a7ec)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_fbf4a8e0abb4a7ec)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_fbf4a8e0abb4a7ec)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_fbf4a8e0abb4a7ec)]
    fn reference_fbf4a8e0abb4a7ec(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_fbf4a8e0abb4a7ec"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_fecce1553bb5977a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_FECCE1553BB5977A,
        GROUP_NAME,
        "count_rust_arg_s_i_fecce1553bb5977a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_fecce1553bb5977a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_fecce1553bb5977a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_fecce1553bb5977a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_fecce1553bb5977a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_fecce1553bb5977a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_fecce1553bb5977a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_fecce1553bb5977a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_fecce1553bb5977a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_fecce1553bb5977a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_fecce1553bb5977a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_fecce1553bb5977a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_fecce1553bb5977a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_fecce1553bb5977a)]
    fn rust_fecce1553bb5977a(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_fecce1553bb5977a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_fecce1553bb5977a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FECCE1553BB5977A,
        GROUP_NAME,
        "count_rust_arg_s_i_fecce1553bb5977a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_fecce1553bb5977a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_fecce1553bb5977a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_fecce1553bb5977a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_fecce1553bb5977a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_fecce1553bb5977a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_fecce1553bb5977a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_fecce1553bb5977a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_fecce1553bb5977a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_fecce1553bb5977a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_fecce1553bb5977a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_fecce1553bb5977a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_fecce1553bb5977a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_fecce1553bb5977a)]
    fn reference_fecce1553bb5977a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_fecce1553bb5977a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a08a74fcb45c74d4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A08A74FCB45C74D4,
        GROUP_NAME,
        "count_rust_re_st_txt_a08a74fcb45c74d4"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a08a74fcb45c74d4)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a08a74fcb45c74d4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a08a74fcb45c74d4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a08a74fcb45c74d4)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a08a74fcb45c74d4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a08a74fcb45c74d4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a08a74fcb45c74d4)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a08a74fcb45c74d4)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a08a74fcb45c74d4)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a08a74fcb45c74d4)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a08a74fcb45c74d4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a08a74fcb45c74d4)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a08a74fcb45c74d4)]
    fn rust_a08a74fcb45c74d4(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a08a74fcb45c74d4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a08a74fcb45c74d4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A08A74FCB45C74D4,
        GROUP_NAME,
        "count_rust_re_st_txt_a08a74fcb45c74d4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a08a74fcb45c74d4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a08a74fcb45c74d4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a08a74fcb45c74d4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a08a74fcb45c74d4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a08a74fcb45c74d4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a08a74fcb45c74d4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a08a74fcb45c74d4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a08a74fcb45c74d4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a08a74fcb45c74d4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a08a74fcb45c74d4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a08a74fcb45c74d4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a08a74fcb45c74d4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a08a74fcb45c74d4)]
    fn reference_a08a74fcb45c74d4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a08a74fcb45c74d4"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3a86efb29f04c136(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3A86EFB29F04C136,
        GROUP_NAME,
        "count_rust_p_o_w_e_3a86efb29f04c136"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3a86efb29f04c136)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3a86efb29f04c136)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3a86efb29f04c136)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3a86efb29f04c136)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3a86efb29f04c136)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3a86efb29f04c136)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3a86efb29f04c136)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3a86efb29f04c136)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3a86efb29f04c136)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3a86efb29f04c136)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3a86efb29f04c136)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3a86efb29f04c136)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3a86efb29f04c136)]
    fn rust_3a86efb29f04c136(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3a86efb29f04c136"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3a86efb29f04c136(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3A86EFB29F04C136,
        GROUP_NAME,
        "count_rust_p_o_w_e_3a86efb29f04c136"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3a86efb29f04c136)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3a86efb29f04c136)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3a86efb29f04c136)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3a86efb29f04c136)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3a86efb29f04c136)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3a86efb29f04c136)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3a86efb29f04c136)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3a86efb29f04c136)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3a86efb29f04c136)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3a86efb29f04c136)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3a86efb29f04c136)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3a86efb29f04c136)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3a86efb29f04c136)]
    fn reference_3a86efb29f04c136(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3a86efb29f04c136"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ea8e0b8a1d324420(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_EA8E0B8A1D324420,
        GROUP_NAME,
        "count_rust_p_o_w_e_ea8e0b8a1d324420"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ea8e0b8a1d324420)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ea8e0b8a1d324420)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ea8e0b8a1d324420)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ea8e0b8a1d324420)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ea8e0b8a1d324420)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ea8e0b8a1d324420)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ea8e0b8a1d324420)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ea8e0b8a1d324420)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ea8e0b8a1d324420)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ea8e0b8a1d324420)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ea8e0b8a1d324420)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ea8e0b8a1d324420)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ea8e0b8a1d324420)]
    fn rust_ea8e0b8a1d324420(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ea8e0b8a1d324420"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ea8e0b8a1d324420(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_EA8E0B8A1D324420,
        GROUP_NAME,
        "count_rust_p_o_w_e_ea8e0b8a1d324420"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ea8e0b8a1d324420)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ea8e0b8a1d324420)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ea8e0b8a1d324420)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ea8e0b8a1d324420)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ea8e0b8a1d324420)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ea8e0b8a1d324420)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ea8e0b8a1d324420)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ea8e0b8a1d324420)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ea8e0b8a1d324420)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ea8e0b8a1d324420)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ea8e0b8a1d324420)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ea8e0b8a1d324420)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ea8e0b8a1d324420)]
    fn reference_ea8e0b8a1d324420(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ea8e0b8a1d324420"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_021eaea057641dd3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_021EAEA057641DD3,
        GROUP_NAME,
        "count_rust_a_za_z0_9_021eaea057641dd3"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_021eaea057641dd3)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_021eaea057641dd3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_021eaea057641dd3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_021eaea057641dd3)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_021eaea057641dd3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_021eaea057641dd3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_021eaea057641dd3)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_021eaea057641dd3)]
    #[bench::space_run(args = (8usize), setup = setup_rust_021eaea057641dd3)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_021eaea057641dd3)]
    #[bench::alternating(args = (10usize), setup = setup_rust_021eaea057641dd3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_021eaea057641dd3)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_021eaea057641dd3)]
    fn rust_021eaea057641dd3(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_021eaea057641dd3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_021eaea057641dd3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_021EAEA057641DD3,
        GROUP_NAME,
        "count_rust_a_za_z0_9_021eaea057641dd3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_021eaea057641dd3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_021eaea057641dd3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_021eaea057641dd3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_021eaea057641dd3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_021eaea057641dd3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_021eaea057641dd3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_021eaea057641dd3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_021eaea057641dd3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_021eaea057641dd3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_021eaea057641dd3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_021eaea057641dd3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_021eaea057641dd3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_021eaea057641dd3)]
    fn reference_021eaea057641dd3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_021eaea057641dd3"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_06048a17ff3db393(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_06048A17FF3DB393,
        GROUP_NAME,
        "count_rust_x00_x1f_x7f_06048a17ff3db393"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_06048a17ff3db393)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_06048a17ff3db393)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_06048a17ff3db393)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_06048a17ff3db393)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_06048a17ff3db393)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_06048a17ff3db393)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_06048a17ff3db393)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_06048a17ff3db393)]
    #[bench::space_run(args = (8usize), setup = setup_rust_06048a17ff3db393)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_06048a17ff3db393)]
    #[bench::alternating(args = (10usize), setup = setup_rust_06048a17ff3db393)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_06048a17ff3db393)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_06048a17ff3db393)]
    fn rust_06048a17ff3db393(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_06048a17ff3db393"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_06048a17ff3db393(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_06048A17FF3DB393,
        GROUP_NAME,
        "count_rust_x00_x1f_x7f_06048a17ff3db393"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_06048a17ff3db393)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_06048a17ff3db393)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_06048a17ff3db393)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_06048a17ff3db393)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_06048a17ff3db393)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_06048a17ff3db393)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_06048a17ff3db393)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_06048a17ff3db393)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_06048a17ff3db393)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_06048a17ff3db393)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_06048a17ff3db393)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_06048a17ff3db393)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_06048a17ff3db393)]
    fn reference_06048a17ff3db393(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_06048a17ff3db393"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_20f1da1d1436cfb7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_20F1DA1D1436CFB7,
        GROUP_NAME,
        "count_rust_a_z0_9_20f1da1d1436cfb7"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_20f1da1d1436cfb7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_20f1da1d1436cfb7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_20f1da1d1436cfb7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_20f1da1d1436cfb7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_20f1da1d1436cfb7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_20f1da1d1436cfb7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_20f1da1d1436cfb7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_20f1da1d1436cfb7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_20f1da1d1436cfb7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_20f1da1d1436cfb7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_20f1da1d1436cfb7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_20f1da1d1436cfb7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_20f1da1d1436cfb7)]
    fn rust_20f1da1d1436cfb7(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_20f1da1d1436cfb7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_20f1da1d1436cfb7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_20F1DA1D1436CFB7,
        GROUP_NAME,
        "count_rust_a_z0_9_20f1da1d1436cfb7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_20f1da1d1436cfb7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_20f1da1d1436cfb7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_20f1da1d1436cfb7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_20f1da1d1436cfb7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_20f1da1d1436cfb7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_20f1da1d1436cfb7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_20f1da1d1436cfb7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_20f1da1d1436cfb7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_20f1da1d1436cfb7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_20f1da1d1436cfb7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_20f1da1d1436cfb7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_20f1da1d1436cfb7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_20f1da1d1436cfb7)]
    fn reference_20f1da1d1436cfb7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_20f1da1d1436cfb7"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4562f13d65b72911(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4562F13D65B72911,
        GROUP_NAME,
        "count_rust_0_9a_za_z_4562f13d65b72911"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4562f13d65b72911)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4562f13d65b72911)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4562f13d65b72911)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4562f13d65b72911)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4562f13d65b72911)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4562f13d65b72911)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4562f13d65b72911)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4562f13d65b72911)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4562f13d65b72911)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4562f13d65b72911)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4562f13d65b72911)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4562f13d65b72911)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4562f13d65b72911)]
    fn rust_4562f13d65b72911(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4562f13d65b72911"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4562f13d65b72911(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4562F13D65B72911,
        GROUP_NAME,
        "count_rust_0_9a_za_z_4562f13d65b72911"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4562f13d65b72911)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4562f13d65b72911)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4562f13d65b72911)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4562f13d65b72911)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4562f13d65b72911)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4562f13d65b72911)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4562f13d65b72911)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4562f13d65b72911)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4562f13d65b72911)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4562f13d65b72911)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4562f13d65b72911)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4562f13d65b72911)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4562f13d65b72911)]
    fn reference_4562f13d65b72911(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4562f13d65b72911"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8cceb9af7e4ae1d4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8CCEB9AF7E4AE1D4,
        GROUP_NAME,
        "count_rust_a_za_z0_9_8cceb9af7e4ae1d4"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8cceb9af7e4ae1d4)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8cceb9af7e4ae1d4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8cceb9af7e4ae1d4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8cceb9af7e4ae1d4)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8cceb9af7e4ae1d4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8cceb9af7e4ae1d4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8cceb9af7e4ae1d4)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8cceb9af7e4ae1d4)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8cceb9af7e4ae1d4)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8cceb9af7e4ae1d4)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8cceb9af7e4ae1d4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8cceb9af7e4ae1d4)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8cceb9af7e4ae1d4)]
    fn rust_8cceb9af7e4ae1d4(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8cceb9af7e4ae1d4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8cceb9af7e4ae1d4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8CCEB9AF7E4AE1D4,
        GROUP_NAME,
        "count_rust_a_za_z0_9_8cceb9af7e4ae1d4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8cceb9af7e4ae1d4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8cceb9af7e4ae1d4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8cceb9af7e4ae1d4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8cceb9af7e4ae1d4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8cceb9af7e4ae1d4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8cceb9af7e4ae1d4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8cceb9af7e4ae1d4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8cceb9af7e4ae1d4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8cceb9af7e4ae1d4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8cceb9af7e4ae1d4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8cceb9af7e4ae1d4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8cceb9af7e4ae1d4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8cceb9af7e4ae1d4)]
    fn reference_8cceb9af7e4ae1d4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8cceb9af7e4ae1d4"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ab46e00c295a3564(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_AB46E00C295A3564,
        GROUP_NAME,
        "count_rust_pattern_ab46e00c295a3564"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ab46e00c295a3564)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ab46e00c295a3564)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ab46e00c295a3564)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ab46e00c295a3564)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ab46e00c295a3564)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ab46e00c295a3564)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ab46e00c295a3564)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ab46e00c295a3564)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ab46e00c295a3564)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ab46e00c295a3564)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ab46e00c295a3564)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ab46e00c295a3564)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ab46e00c295a3564)]
    fn rust_ab46e00c295a3564(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ab46e00c295a3564"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ab46e00c295a3564(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_AB46E00C295A3564,
        GROUP_NAME,
        "count_rust_pattern_ab46e00c295a3564"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ab46e00c295a3564)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ab46e00c295a3564)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ab46e00c295a3564)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ab46e00c295a3564)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ab46e00c295a3564)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ab46e00c295a3564)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ab46e00c295a3564)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ab46e00c295a3564)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ab46e00c295a3564)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ab46e00c295a3564)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ab46e00c295a3564)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ab46e00c295a3564)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ab46e00c295a3564)]
    fn reference_ab46e00c295a3564(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ab46e00c295a3564"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b0b1b491c8322448(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B0B1B491C8322448,
        GROUP_NAME,
        "count_rust_blank_r_b0b1b491c8322448"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b0b1b491c8322448)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b0b1b491c8322448)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b0b1b491c8322448)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b0b1b491c8322448)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b0b1b491c8322448)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b0b1b491c8322448)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b0b1b491c8322448)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b0b1b491c8322448)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b0b1b491c8322448)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b0b1b491c8322448)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b0b1b491c8322448)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b0b1b491c8322448)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b0b1b491c8322448)]
    fn rust_b0b1b491c8322448(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b0b1b491c8322448"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b0b1b491c8322448(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B0B1B491C8322448,
        GROUP_NAME,
        "count_rust_blank_r_b0b1b491c8322448"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b0b1b491c8322448)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b0b1b491c8322448)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b0b1b491c8322448)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b0b1b491c8322448)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b0b1b491c8322448)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b0b1b491c8322448)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b0b1b491c8322448)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b0b1b491c8322448)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b0b1b491c8322448)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b0b1b491c8322448)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b0b1b491c8322448)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b0b1b491c8322448)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b0b1b491c8322448)]
    fn reference_b0b1b491c8322448(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b0b1b491c8322448"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_cce96bba5397e609(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_CCE96BBA5397E609,
        GROUP_NAME,
        "count_rust_90_2_20_cce96bba5397e609"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_cce96bba5397e609)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_cce96bba5397e609)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_cce96bba5397e609)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_cce96bba5397e609)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_cce96bba5397e609)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_cce96bba5397e609)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_cce96bba5397e609)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_cce96bba5397e609)]
    #[bench::space_run(args = (8usize), setup = setup_rust_cce96bba5397e609)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_cce96bba5397e609)]
    #[bench::alternating(args = (10usize), setup = setup_rust_cce96bba5397e609)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_cce96bba5397e609)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_cce96bba5397e609)]
    fn rust_cce96bba5397e609(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_cce96bba5397e609"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_cce96bba5397e609(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CCE96BBA5397E609,
        GROUP_NAME,
        "count_rust_90_2_20_cce96bba5397e609"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_cce96bba5397e609)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_cce96bba5397e609)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_cce96bba5397e609)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_cce96bba5397e609)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_cce96bba5397e609)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_cce96bba5397e609)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_cce96bba5397e609)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_cce96bba5397e609)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_cce96bba5397e609)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_cce96bba5397e609)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_cce96bba5397e609)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_cce96bba5397e609)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_cce96bba5397e609)]
    fn reference_cce96bba5397e609(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_cce96bba5397e609"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_21d1c0a8ee5cd9cc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_21D1C0A8EE5CD9CC,
        GROUP_NAME,
        "count_rust_0_9a_fa_f_21d1c0a8ee5cd9cc"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_21d1c0a8ee5cd9cc)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_21d1c0a8ee5cd9cc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_21d1c0a8ee5cd9cc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_21d1c0a8ee5cd9cc)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_21d1c0a8ee5cd9cc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_21d1c0a8ee5cd9cc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_21d1c0a8ee5cd9cc)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_21d1c0a8ee5cd9cc)]
    #[bench::space_run(args = (8usize), setup = setup_rust_21d1c0a8ee5cd9cc)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_21d1c0a8ee5cd9cc)]
    #[bench::alternating(args = (10usize), setup = setup_rust_21d1c0a8ee5cd9cc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_21d1c0a8ee5cd9cc)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_21d1c0a8ee5cd9cc)]
    fn rust_21d1c0a8ee5cd9cc(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_21d1c0a8ee5cd9cc"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_21d1c0a8ee5cd9cc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_21D1C0A8EE5CD9CC,
        GROUP_NAME,
        "count_rust_0_9a_fa_f_21d1c0a8ee5cd9cc"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_21d1c0a8ee5cd9cc)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_21d1c0a8ee5cd9cc)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_21d1c0a8ee5cd9cc)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_21d1c0a8ee5cd9cc)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_21d1c0a8ee5cd9cc)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_21d1c0a8ee5cd9cc)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_21d1c0a8ee5cd9cc)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_21d1c0a8ee5cd9cc)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_21d1c0a8ee5cd9cc)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_21d1c0a8ee5cd9cc)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_21d1c0a8ee5cd9cc)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_21d1c0a8ee5cd9cc)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_21d1c0a8ee5cd9cc)]
    fn reference_21d1c0a8ee5cd9cc(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_21d1c0a8ee5cd9cc"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3a5d38016f7b6488(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3A5D38016F7B6488,
        GROUP_NAME,
        "count_rust_x01_x7f_44_3a5d38016f7b6488"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3a5d38016f7b6488)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3a5d38016f7b6488)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3a5d38016f7b6488)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3a5d38016f7b6488)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3a5d38016f7b6488)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3a5d38016f7b6488)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3a5d38016f7b6488)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3a5d38016f7b6488)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3a5d38016f7b6488)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3a5d38016f7b6488)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3a5d38016f7b6488)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3a5d38016f7b6488)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3a5d38016f7b6488)]
    fn rust_3a5d38016f7b6488(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3a5d38016f7b6488"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3a5d38016f7b6488(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3A5D38016F7B6488,
        GROUP_NAME,
        "count_rust_x01_x7f_44_3a5d38016f7b6488"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3a5d38016f7b6488)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3a5d38016f7b6488)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3a5d38016f7b6488)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3a5d38016f7b6488)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3a5d38016f7b6488)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3a5d38016f7b6488)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3a5d38016f7b6488)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3a5d38016f7b6488)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3a5d38016f7b6488)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3a5d38016f7b6488)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3a5d38016f7b6488)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3a5d38016f7b6488)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3a5d38016f7b6488)]
    fn reference_3a5d38016f7b6488(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3a5d38016f7b6488"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_45c44ba07649da50(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_45C44BA07649DA50,
        GROUP_NAME,
        "count_rust_0_9a_fa_f_45c44ba07649da50"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_45c44ba07649da50)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_45c44ba07649da50)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_45c44ba07649da50)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_45c44ba07649da50)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_45c44ba07649da50)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_45c44ba07649da50)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_45c44ba07649da50)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_45c44ba07649da50)]
    #[bench::space_run(args = (8usize), setup = setup_rust_45c44ba07649da50)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_45c44ba07649da50)]
    #[bench::alternating(args = (10usize), setup = setup_rust_45c44ba07649da50)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_45c44ba07649da50)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_45c44ba07649da50)]
    fn rust_45c44ba07649da50(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_45c44ba07649da50"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_45c44ba07649da50(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_45C44BA07649DA50,
        GROUP_NAME,
        "count_rust_0_9a_fa_f_45c44ba07649da50"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_45c44ba07649da50)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_45c44ba07649da50)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_45c44ba07649da50)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_45c44ba07649da50)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_45c44ba07649da50)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_45c44ba07649da50)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_45c44ba07649da50)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_45c44ba07649da50)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_45c44ba07649da50)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_45c44ba07649da50)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_45c44ba07649da50)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_45c44ba07649da50)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_45c44ba07649da50)]
    fn reference_45c44ba07649da50(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_45c44ba07649da50"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_76c3e6f4034d34fc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_76C3E6F4034D34FC,
        GROUP_NAME,
        "count_rust_xdigit_31_80_76c3e6f4034d34fc"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_76c3e6f4034d34fc)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_76c3e6f4034d34fc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_76c3e6f4034d34fc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_76c3e6f4034d34fc)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_76c3e6f4034d34fc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_76c3e6f4034d34fc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_76c3e6f4034d34fc)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_76c3e6f4034d34fc)]
    #[bench::space_run(args = (8usize), setup = setup_rust_76c3e6f4034d34fc)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_76c3e6f4034d34fc)]
    #[bench::alternating(args = (10usize), setup = setup_rust_76c3e6f4034d34fc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_76c3e6f4034d34fc)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_76c3e6f4034d34fc)]
    fn rust_76c3e6f4034d34fc(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_76c3e6f4034d34fc"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_76c3e6f4034d34fc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_76C3E6F4034D34FC,
        GROUP_NAME,
        "count_rust_xdigit_31_80_76c3e6f4034d34fc"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_76c3e6f4034d34fc)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_76c3e6f4034d34fc)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_76c3e6f4034d34fc)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_76c3e6f4034d34fc)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_76c3e6f4034d34fc)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_76c3e6f4034d34fc)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_76c3e6f4034d34fc)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_76c3e6f4034d34fc)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_76c3e6f4034d34fc)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_76c3e6f4034d34fc)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_76c3e6f4034d34fc)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_76c3e6f4034d34fc)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_76c3e6f4034d34fc)]
    fn reference_76c3e6f4034d34fc(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_76c3e6f4034d34fc"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_88fa7d5631a43f5f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_88FA7D5631A43F5F,
        GROUP_NAME,
        "count_rust_0_9a_fa_f_88fa7d5631a43f5f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_88fa7d5631a43f5f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_88fa7d5631a43f5f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_88fa7d5631a43f5f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_88fa7d5631a43f5f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_88fa7d5631a43f5f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_88fa7d5631a43f5f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_88fa7d5631a43f5f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_88fa7d5631a43f5f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_88fa7d5631a43f5f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_88fa7d5631a43f5f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_88fa7d5631a43f5f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_88fa7d5631a43f5f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_88fa7d5631a43f5f)]
    fn rust_88fa7d5631a43f5f(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_88fa7d5631a43f5f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_88fa7d5631a43f5f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_88FA7D5631A43F5F,
        GROUP_NAME,
        "count_rust_0_9a_fa_f_88fa7d5631a43f5f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_88fa7d5631a43f5f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_88fa7d5631a43f5f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_88fa7d5631a43f5f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_88fa7d5631a43f5f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_88fa7d5631a43f5f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_88fa7d5631a43f5f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_88fa7d5631a43f5f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_88fa7d5631a43f5f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_88fa7d5631a43f5f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_88fa7d5631a43f5f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_88fa7d5631a43f5f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_88fa7d5631a43f5f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_88fa7d5631a43f5f)]
    fn reference_88fa7d5631a43f5f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_88fa7d5631a43f5f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9afed3563c0b7e81(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9AFED3563C0B7E81,
        GROUP_NAME,
        "count_rust_0_9a_fa_f_9afed3563c0b7e81"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9afed3563c0b7e81)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9afed3563c0b7e81)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9afed3563c0b7e81)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9afed3563c0b7e81)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9afed3563c0b7e81)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9afed3563c0b7e81)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9afed3563c0b7e81)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9afed3563c0b7e81)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9afed3563c0b7e81)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9afed3563c0b7e81)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9afed3563c0b7e81)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9afed3563c0b7e81)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9afed3563c0b7e81)]
    fn rust_9afed3563c0b7e81(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9afed3563c0b7e81"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9afed3563c0b7e81(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9AFED3563C0B7E81,
        GROUP_NAME,
        "count_rust_0_9a_fa_f_9afed3563c0b7e81"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9afed3563c0b7e81)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9afed3563c0b7e81)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9afed3563c0b7e81)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9afed3563c0b7e81)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9afed3563c0b7e81)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9afed3563c0b7e81)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9afed3563c0b7e81)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9afed3563c0b7e81)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9afed3563c0b7e81)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9afed3563c0b7e81)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9afed3563c0b7e81)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9afed3563c0b7e81)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9afed3563c0b7e81)]
    fn reference_9afed3563c0b7e81(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9afed3563c0b7e81"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_bca3efd2193c0849(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_BCA3EFD2193C0849,
        GROUP_NAME,
        "count_rust_0_9a_f_2_bca3efd2193c0849"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_bca3efd2193c0849)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_bca3efd2193c0849)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_bca3efd2193c0849)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_bca3efd2193c0849)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_bca3efd2193c0849)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_bca3efd2193c0849)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_bca3efd2193c0849)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_bca3efd2193c0849)]
    #[bench::space_run(args = (8usize), setup = setup_rust_bca3efd2193c0849)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_bca3efd2193c0849)]
    #[bench::alternating(args = (10usize), setup = setup_rust_bca3efd2193c0849)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_bca3efd2193c0849)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_bca3efd2193c0849)]
    fn rust_bca3efd2193c0849(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_bca3efd2193c0849"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_bca3efd2193c0849(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BCA3EFD2193C0849,
        GROUP_NAME,
        "count_rust_0_9a_f_2_bca3efd2193c0849"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_bca3efd2193c0849)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_bca3efd2193c0849)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_bca3efd2193c0849)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_bca3efd2193c0849)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_bca3efd2193c0849)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_bca3efd2193c0849)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_bca3efd2193c0849)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_bca3efd2193c0849)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_bca3efd2193c0849)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_bca3efd2193c0849)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_bca3efd2193c0849)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_bca3efd2193c0849)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_bca3efd2193c0849)]
    fn reference_bca3efd2193c0849(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_bca3efd2193c0849"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_bd4577564f5a6a51(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_BD4577564F5A6A51,
        GROUP_NAME,
        "count_rust_0_9a_fa_f_bd4577564f5a6a51"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_bd4577564f5a6a51)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_bd4577564f5a6a51)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_bd4577564f5a6a51)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_bd4577564f5a6a51)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_bd4577564f5a6a51)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_bd4577564f5a6a51)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_bd4577564f5a6a51)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_bd4577564f5a6a51)]
    #[bench::space_run(args = (8usize), setup = setup_rust_bd4577564f5a6a51)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_bd4577564f5a6a51)]
    #[bench::alternating(args = (10usize), setup = setup_rust_bd4577564f5a6a51)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_bd4577564f5a6a51)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_bd4577564f5a6a51)]
    fn rust_bd4577564f5a6a51(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_bd4577564f5a6a51"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_bd4577564f5a6a51(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BD4577564F5A6A51,
        GROUP_NAME,
        "count_rust_0_9a_fa_f_bd4577564f5a6a51"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_bd4577564f5a6a51)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_bd4577564f5a6a51)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_bd4577564f5a6a51)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_bd4577564f5a6a51)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_bd4577564f5a6a51)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_bd4577564f5a6a51)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_bd4577564f5a6a51)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_bd4577564f5a6a51)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_bd4577564f5a6a51)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_bd4577564f5a6a51)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_bd4577564f5a6a51)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_bd4577564f5a6a51)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_bd4577564f5a6a51)]
    fn reference_bd4577564f5a6a51(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_bd4577564f5a6a51"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c6629c5654a4c768(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C6629C5654A4C768,
        GROUP_NAME,
        "count_rust_0_9a_fa_f_c6629c5654a4c768"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c6629c5654a4c768)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c6629c5654a4c768)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c6629c5654a4c768)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c6629c5654a4c768)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c6629c5654a4c768)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c6629c5654a4c768)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c6629c5654a4c768)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c6629c5654a4c768)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c6629c5654a4c768)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c6629c5654a4c768)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c6629c5654a4c768)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c6629c5654a4c768)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c6629c5654a4c768)]
    fn rust_c6629c5654a4c768(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c6629c5654a4c768"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c6629c5654a4c768(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C6629C5654A4C768,
        GROUP_NAME,
        "count_rust_0_9a_fa_f_c6629c5654a4c768"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c6629c5654a4c768)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c6629c5654a4c768)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c6629c5654a4c768)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c6629c5654a4c768)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c6629c5654a4c768)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c6629c5654a4c768)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c6629c5654a4c768)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c6629c5654a4c768)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c6629c5654a4c768)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c6629c5654a4c768)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c6629c5654a4c768)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c6629c5654a4c768)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c6629c5654a4c768)]
    fn reference_c6629c5654a4c768(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c6629c5654a4c768"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ca79e6c286fcd967(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_CA79E6C286FCD967,
        GROUP_NAME,
        "count_rust_a_z0_9_40_ca79e6c286fcd967"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ca79e6c286fcd967)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ca79e6c286fcd967)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ca79e6c286fcd967)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ca79e6c286fcd967)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ca79e6c286fcd967)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ca79e6c286fcd967)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ca79e6c286fcd967)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ca79e6c286fcd967)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ca79e6c286fcd967)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ca79e6c286fcd967)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ca79e6c286fcd967)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ca79e6c286fcd967)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ca79e6c286fcd967)]
    fn rust_ca79e6c286fcd967(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ca79e6c286fcd967"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ca79e6c286fcd967(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CA79E6C286FCD967,
        GROUP_NAME,
        "count_rust_a_z0_9_40_ca79e6c286fcd967"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ca79e6c286fcd967)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ca79e6c286fcd967)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ca79e6c286fcd967)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ca79e6c286fcd967)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ca79e6c286fcd967)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ca79e6c286fcd967)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ca79e6c286fcd967)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ca79e6c286fcd967)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ca79e6c286fcd967)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ca79e6c286fcd967)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ca79e6c286fcd967)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ca79e6c286fcd967)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ca79e6c286fcd967)]
    fn reference_ca79e6c286fcd967(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ca79e6c286fcd967"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d2087e728dde48b4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D2087E728DDE48B4,
        GROUP_NAME,
        "count_rust_39_30_2_20_d2087e728dde48b4"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d2087e728dde48b4)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d2087e728dde48b4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d2087e728dde48b4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d2087e728dde48b4)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d2087e728dde48b4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d2087e728dde48b4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d2087e728dde48b4)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d2087e728dde48b4)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d2087e728dde48b4)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d2087e728dde48b4)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d2087e728dde48b4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d2087e728dde48b4)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d2087e728dde48b4)]
    fn rust_d2087e728dde48b4(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d2087e728dde48b4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d2087e728dde48b4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D2087E728DDE48B4,
        GROUP_NAME,
        "count_rust_39_30_2_20_d2087e728dde48b4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d2087e728dde48b4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d2087e728dde48b4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d2087e728dde48b4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d2087e728dde48b4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d2087e728dde48b4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d2087e728dde48b4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d2087e728dde48b4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d2087e728dde48b4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d2087e728dde48b4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d2087e728dde48b4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d2087e728dde48b4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d2087e728dde48b4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d2087e728dde48b4)]
    fn reference_d2087e728dde48b4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d2087e728dde48b4"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ad652a062762848e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_AD652A062762848E,
        GROUP_NAME,
        "count_rust_pattern_ad652a062762848e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ad652a062762848e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ad652a062762848e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ad652a062762848e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ad652a062762848e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ad652a062762848e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ad652a062762848e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ad652a062762848e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ad652a062762848e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ad652a062762848e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ad652a062762848e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ad652a062762848e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ad652a062762848e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ad652a062762848e)]
    fn rust_ad652a062762848e(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ad652a062762848e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ad652a062762848e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_AD652A062762848E,
        GROUP_NAME,
        "count_rust_pattern_ad652a062762848e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ad652a062762848e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ad652a062762848e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ad652a062762848e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ad652a062762848e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ad652a062762848e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ad652a062762848e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ad652a062762848e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ad652a062762848e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ad652a062762848e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ad652a062762848e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ad652a062762848e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ad652a062762848e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ad652a062762848e)]
    fn reference_ad652a062762848e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ad652a062762848e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a109a3e1fe58cd41(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A109A3E1FE58CD41,
        GROUP_NAME,
        "count_rust_a_za_z0_9_a109a3e1fe58cd41"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a109a3e1fe58cd41)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a109a3e1fe58cd41)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a109a3e1fe58cd41)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a109a3e1fe58cd41)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a109a3e1fe58cd41)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a109a3e1fe58cd41)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a109a3e1fe58cd41)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a109a3e1fe58cd41)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a109a3e1fe58cd41)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a109a3e1fe58cd41)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a109a3e1fe58cd41)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a109a3e1fe58cd41)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a109a3e1fe58cd41)]
    fn rust_a109a3e1fe58cd41(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a109a3e1fe58cd41"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a109a3e1fe58cd41(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A109A3E1FE58CD41,
        GROUP_NAME,
        "count_rust_a_za_z0_9_a109a3e1fe58cd41"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a109a3e1fe58cd41)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a109a3e1fe58cd41)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a109a3e1fe58cd41)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a109a3e1fe58cd41)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a109a3e1fe58cd41)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a109a3e1fe58cd41)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a109a3e1fe58cd41)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a109a3e1fe58cd41)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a109a3e1fe58cd41)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a109a3e1fe58cd41)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a109a3e1fe58cd41)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a109a3e1fe58cd41)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a109a3e1fe58cd41)]
    fn reference_a109a3e1fe58cd41(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a109a3e1fe58cd41"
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
                criterion::BenchmarkId::new(RUST_C935BBD54AC29137.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c935bbd54ac29137(regime);
                    bencher.iter(|| rust_c935bbd54ac29137(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C935BBD54AC29137.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c935bbd54ac29137(regime);
                    bencher.iter(|| reference_c935bbd54ac29137(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CB03FCB98B6FDDCB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_cb03fcb98b6fddcb(regime);
                    bencher.iter(|| rust_cb03fcb98b6fddcb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CB03FCB98B6FDDCB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_cb03fcb98b6fddcb(regime);
                    bencher.iter(|| reference_cb03fcb98b6fddcb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E694A7D352DB457B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e694a7d352db457b(regime);
                    bencher.iter(|| rust_e694a7d352db457b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E694A7D352DB457B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e694a7d352db457b(regime);
                    bencher.iter(|| reference_e694a7d352db457b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F1D0188121200C97.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f1d0188121200c97(regime);
                    bencher.iter(|| rust_f1d0188121200c97(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F1D0188121200C97.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f1d0188121200c97(regime);
                    bencher.iter(|| reference_f1d0188121200c97(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FBF4A8E0ABB4A7EC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_fbf4a8e0abb4a7ec(regime);
                    bencher.iter(|| rust_fbf4a8e0abb4a7ec(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FBF4A8E0ABB4A7EC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_fbf4a8e0abb4a7ec(regime);
                    bencher.iter(|| reference_fbf4a8e0abb4a7ec(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FECCE1553BB5977A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_fecce1553bb5977a(regime);
                    bencher.iter(|| rust_fecce1553bb5977a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FECCE1553BB5977A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_fecce1553bb5977a(regime);
                    bencher.iter(|| reference_fecce1553bb5977a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A08A74FCB45C74D4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a08a74fcb45c74d4(regime);
                    bencher.iter(|| rust_a08a74fcb45c74d4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A08A74FCB45C74D4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a08a74fcb45c74d4(regime);
                    bencher.iter(|| reference_a08a74fcb45c74d4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3A86EFB29F04C136.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3a86efb29f04c136(regime);
                    bencher.iter(|| rust_3a86efb29f04c136(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3A86EFB29F04C136.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3a86efb29f04c136(regime);
                    bencher.iter(|| reference_3a86efb29f04c136(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_EA8E0B8A1D324420.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ea8e0b8a1d324420(regime);
                    bencher.iter(|| rust_ea8e0b8a1d324420(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_EA8E0B8A1D324420.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ea8e0b8a1d324420(regime);
                    bencher.iter(|| reference_ea8e0b8a1d324420(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_021EAEA057641DD3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_021eaea057641dd3(regime);
                    bencher.iter(|| rust_021eaea057641dd3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_021EAEA057641DD3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_021eaea057641dd3(regime);
                    bencher.iter(|| reference_021eaea057641dd3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_06048A17FF3DB393.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_06048a17ff3db393(regime);
                    bencher.iter(|| rust_06048a17ff3db393(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_06048A17FF3DB393.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_06048a17ff3db393(regime);
                    bencher.iter(|| reference_06048a17ff3db393(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_20F1DA1D1436CFB7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_20f1da1d1436cfb7(regime);
                    bencher.iter(|| rust_20f1da1d1436cfb7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_20F1DA1D1436CFB7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_20f1da1d1436cfb7(regime);
                    bencher.iter(|| reference_20f1da1d1436cfb7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4562F13D65B72911.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4562f13d65b72911(regime);
                    bencher.iter(|| rust_4562f13d65b72911(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4562F13D65B72911.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4562f13d65b72911(regime);
                    bencher.iter(|| reference_4562f13d65b72911(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8CCEB9AF7E4AE1D4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8cceb9af7e4ae1d4(regime);
                    bencher.iter(|| rust_8cceb9af7e4ae1d4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8CCEB9AF7E4AE1D4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8cceb9af7e4ae1d4(regime);
                    bencher.iter(|| reference_8cceb9af7e4ae1d4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_AB46E00C295A3564.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ab46e00c295a3564(regime);
                    bencher.iter(|| rust_ab46e00c295a3564(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_AB46E00C295A3564.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ab46e00c295a3564(regime);
                    bencher.iter(|| reference_ab46e00c295a3564(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B0B1B491C8322448.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b0b1b491c8322448(regime);
                    bencher.iter(|| rust_b0b1b491c8322448(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B0B1B491C8322448.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b0b1b491c8322448(regime);
                    bencher.iter(|| reference_b0b1b491c8322448(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CCE96BBA5397E609.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_cce96bba5397e609(regime);
                    bencher.iter(|| rust_cce96bba5397e609(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CCE96BBA5397E609.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_cce96bba5397e609(regime);
                    bencher.iter(|| reference_cce96bba5397e609(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_21D1C0A8EE5CD9CC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_21d1c0a8ee5cd9cc(regime);
                    bencher.iter(|| rust_21d1c0a8ee5cd9cc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_21D1C0A8EE5CD9CC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_21d1c0a8ee5cd9cc(regime);
                    bencher.iter(|| reference_21d1c0a8ee5cd9cc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3A5D38016F7B6488.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3a5d38016f7b6488(regime);
                    bencher.iter(|| rust_3a5d38016f7b6488(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3A5D38016F7B6488.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3a5d38016f7b6488(regime);
                    bencher.iter(|| reference_3a5d38016f7b6488(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_45C44BA07649DA50.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_45c44ba07649da50(regime);
                    bencher.iter(|| rust_45c44ba07649da50(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_45C44BA07649DA50.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_45c44ba07649da50(regime);
                    bencher.iter(|| reference_45c44ba07649da50(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_76C3E6F4034D34FC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_76c3e6f4034d34fc(regime);
                    bencher.iter(|| rust_76c3e6f4034d34fc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_76C3E6F4034D34FC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_76c3e6f4034d34fc(regime);
                    bencher.iter(|| reference_76c3e6f4034d34fc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_88FA7D5631A43F5F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_88fa7d5631a43f5f(regime);
                    bencher.iter(|| rust_88fa7d5631a43f5f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_88FA7D5631A43F5F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_88fa7d5631a43f5f(regime);
                    bencher.iter(|| reference_88fa7d5631a43f5f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9AFED3563C0B7E81.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9afed3563c0b7e81(regime);
                    bencher.iter(|| rust_9afed3563c0b7e81(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9AFED3563C0B7E81.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9afed3563c0b7e81(regime);
                    bencher.iter(|| reference_9afed3563c0b7e81(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BCA3EFD2193C0849.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_bca3efd2193c0849(regime);
                    bencher.iter(|| rust_bca3efd2193c0849(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BCA3EFD2193C0849.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_bca3efd2193c0849(regime);
                    bencher.iter(|| reference_bca3efd2193c0849(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BD4577564F5A6A51.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_bd4577564f5a6a51(regime);
                    bencher.iter(|| rust_bd4577564f5a6a51(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BD4577564F5A6A51.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_bd4577564f5a6a51(regime);
                    bencher.iter(|| reference_bd4577564f5a6a51(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C6629C5654A4C768.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c6629c5654a4c768(regime);
                    bencher.iter(|| rust_c6629c5654a4c768(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C6629C5654A4C768.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c6629c5654a4c768(regime);
                    bencher.iter(|| reference_c6629c5654a4c768(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CA79E6C286FCD967.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ca79e6c286fcd967(regime);
                    bencher.iter(|| rust_ca79e6c286fcd967(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CA79E6C286FCD967.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ca79e6c286fcd967(regime);
                    bencher.iter(|| reference_ca79e6c286fcd967(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D2087E728DDE48B4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d2087e728dde48b4(regime);
                    bencher.iter(|| rust_d2087e728dde48b4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D2087E728DDE48B4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d2087e728dde48b4(regime);
                    bencher.iter(|| reference_d2087e728dde48b4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_AD652A062762848E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ad652a062762848e(regime);
                    bencher.iter(|| rust_ad652a062762848e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_AD652A062762848E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ad652a062762848e(regime);
                    bencher.iter(|| reference_ad652a062762848e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A109A3E1FE58CD41.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a109a3e1fe58cd41(regime);
                    bencher.iter(|| rust_a109a3e1fe58cd41(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A109A3E1FE58CD41.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a109a3e1fe58cd41(regime);
                    bencher.iter(|| reference_a109a3e1fe58cd41(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [RUST_C935BBD54AC29137 , REFERENCE_C935BBD54AC29137 , RUST_CB03FCB98B6FDDCB , REFERENCE_CB03FCB98B6FDDCB , RUST_E694A7D352DB457B , REFERENCE_E694A7D352DB457B , RUST_F1D0188121200C97 , REFERENCE_F1D0188121200C97 , RUST_FBF4A8E0ABB4A7EC , REFERENCE_FBF4A8E0ABB4A7EC , RUST_FECCE1553BB5977A , REFERENCE_FECCE1553BB5977A , RUST_A08A74FCB45C74D4 , REFERENCE_A08A74FCB45C74D4 , RUST_3A86EFB29F04C136 , REFERENCE_3A86EFB29F04C136 , RUST_EA8E0B8A1D324420 , REFERENCE_EA8E0B8A1D324420 , RUST_021EAEA057641DD3 , REFERENCE_021EAEA057641DD3 , RUST_06048A17FF3DB393 , REFERENCE_06048A17FF3DB393 , RUST_20F1DA1D1436CFB7 , REFERENCE_20F1DA1D1436CFB7 , RUST_4562F13D65B72911 , REFERENCE_4562F13D65B72911 , RUST_8CCEB9AF7E4AE1D4 , REFERENCE_8CCEB9AF7E4AE1D4 , RUST_AB46E00C295A3564 , REFERENCE_AB46E00C295A3564 , RUST_B0B1B491C8322448 , REFERENCE_B0B1B491C8322448 , RUST_CCE96BBA5397E609 , REFERENCE_CCE96BBA5397E609 , RUST_21D1C0A8EE5CD9CC , REFERENCE_21D1C0A8EE5CD9CC , RUST_3A5D38016F7B6488 , REFERENCE_3A5D38016F7B6488 , RUST_45C44BA07649DA50 , REFERENCE_45C44BA07649DA50 , RUST_76C3E6F4034D34FC , REFERENCE_76C3E6F4034D34FC , RUST_88FA7D5631A43F5F , REFERENCE_88FA7D5631A43F5F , RUST_9AFED3563C0B7E81 , REFERENCE_9AFED3563C0B7E81 , RUST_BCA3EFD2193C0849 , REFERENCE_BCA3EFD2193C0849 , RUST_BD4577564F5A6A51 , REFERENCE_BD4577564F5A6A51 , RUST_C6629C5654A4C768 , REFERENCE_C6629C5654A4C768 , RUST_CA79E6C286FCD967 , REFERENCE_CA79E6C286FCD967 , RUST_D2087E728DDE48B4 , REFERENCE_D2087E728DDE48B4 , RUST_AD652A062762848E , REFERENCE_AD652A062762848E , RUST_A109A3E1FE58CD41 , REFERENCE_A109A3E1FE58CD41] , } , } ,);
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
