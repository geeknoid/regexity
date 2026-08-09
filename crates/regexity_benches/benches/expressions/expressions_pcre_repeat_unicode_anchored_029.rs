//! Count workloads for related pcre expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_pcre_repeat_unicode_anchored_029";
regexity::regex!(Native0, "\\( *(.+) +as +(.+)\\)$", dialect = Pcre);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "\\( *(.+) +as +(.+)\\)$", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(Native1, "\\( *(.+) +as +(.*)\\)$", dialect = Pcre);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "\\( *(.+) +as +(.*)\\)$", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(Native2, " (?:\\bby\\b)? \\s", dialect = Pcre);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, " (?:\\bby\\b)? \\s", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(Native3, "&[^;\\s]{0,6}$", dialect = Pcre);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Rust3, "&[^;\\s]{0,6}$", dialect = Rust);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(Native4, ":\\s{0,10}eval\\b", dialect = Pcre);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Rust4, ":\\s{0,10}eval\\b", dialect = Rust);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(Native5, "/wp-admin/?(.*?)$", dialect = Pcre);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Rust5, "/wp-admin/?(.*?)$", dialect = Rust);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(Native6, "/wp-admin/user/?(.*?)$", dialect = Pcre);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Rust6, "/wp-admin/user/?(.*?)$", dialect = Rust);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(Native7, "/wp-admin/network/?(.*?)$", dialect = Pcre);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Rust7, "/wp-admin/network/?(.*?)$", dialect = Rust);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(Native8, "boundary=\"?(.*)\"?$", dialect = Pcre);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Rust8, "boundary=\"?(.*)\"?$", dialect = Rust);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(
    Native9,
    "\\{%-?\\s*from\\b[^%]*\\bimport\\b([^%]*)%\\}",
    dialect = Pcre
);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(
    Rust9,
    "\\{%-?\\s*from\\b[^%]*\\bimport\\b([^%]*)%\\}",
    dialect = Rust
);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(
    Native10,
    "; ?Amazon ([^;/]{1,100}) Build\\b",
    dialect = Pcre
);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Rust10, "; ?Amazon ([^;/]{1,100}) Build\\b", dialect = Rust);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(
    Native11,
    "<optional>\\s.*?\\s=\\snew\\s(.*?)\\s]$",
    dialect = Pcre
);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(
    Rust11,
    "<optional>\\s.*?\\s=\\snew\\s(.*?)\\s]$",
    dialect = Rust
);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(Native12, " \\w::_\\w+ \\z ", dialect = Pcre);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Rust12, " \\w::_\\w+ \\z ", dialect = Rust);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
static ENTRIES: [support::Entry; 13usize] = [
    support::Entry {
        local: 0usize,
        index: 6367usize,
        id: "e8c388a4f13e1814",
        pattern: "\\( *(.+) +as +(.+)\\)$",
        engine: "PHP PCRE2",
        url: "https://github.com/laravel/framework/blob/bdc52237f0b7999916e5f09dd179e3f415762dd0/src/Illuminate/View/Compilers/Concerns/CompilesLoops.php",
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
        index: 6366usize,
        id: "c4f5c7c10ee79c8f",
        pattern: "\\( *(.+) +as +(.*)\\)$",
        engine: "PHP PCRE2",
        url: "https://github.com/laravel/framework/blob/bdc52237f0b7999916e5f09dd179e3f415762dd0/src/Illuminate/View/Compilers/Concerns/CompilesLoops.php",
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
        index: 109usize,
        id: "cd016af6707c539e",
        pattern: " (?:\\bby\\b)? \\s",
        engine: "Perl Regexp",
        url: "https://github.com/tokuhirom/Minilla/blob/422453438178b3cbbd5a8b9146e586ad6c2e74c5/lib/Minilla/Metadata.pm",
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
        index: 443usize,
        id: "84b5ddd5c55b0c0f",
        pattern: "&[^;\\s]{0,6}$",
        engine: "PHP PCRE2",
        url: "https://github.com/WordPress/wordpress-develop/blob/3f5fdc537810c3b11f8084f3d35398edad5f8f35/src/wp-includes/formatting.php",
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
        index: 3732usize,
        id: "b284083dd98e44df",
        pattern: ":\\s{0,10}eval\\b",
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
        index: 3674usize,
        id: "429ed8b83d71ab95",
        pattern: "/wp-admin/?(.*?)$",
        engine: "PHP PCRE2",
        url: "https://github.com/WordPress/wordpress-develop/blob/3f5fdc537810c3b11f8084f3d35398edad5f8f35/src/wp-includes/vars.php",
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
        index: 3676usize,
        id: "a229506802779ae1",
        pattern: "/wp-admin/user/?(.*?)$",
        engine: "PHP PCRE2",
        url: "https://github.com/WordPress/wordpress-develop/blob/3f5fdc537810c3b11f8084f3d35398edad5f8f35/src/wp-includes/vars.php",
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
        index: 3675usize,
        id: "b8b7ee9398bc0178",
        pattern: "/wp-admin/network/?(.*?)$",
        engine: "PHP PCRE2",
        url: "https://github.com/WordPress/wordpress-develop/blob/3f5fdc537810c3b11f8084f3d35398edad5f8f35/src/wp-includes/vars.php",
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
        index: 13117usize,
        id: "70926c99b80e5e5b",
        pattern: "boundary=\"?(.*)\"?$",
        engine: "PHP PCRE2",
        url: "https://github.com/yiisoft/yii2/blob/66f00d18a29b520f85e8e8f1e32d1e7e7b556cac/framework/web/MultipartFormDataParser.php",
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
        index: 8433usize,
        id: "d64ba4778d1fbfb6",
        pattern: "\\{%-?\\s*from\\b[^%]*\\bimport\\b([^%]*)%\\}",
        engine: "PHP PCRE2",
        url: "https://github.com/getgrav/grav/blob/893845561609a74f92cc08a2dd6ed458bcf3734c/system/src/Grav/Common/Security.php",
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
        index: 3765usize,
        id: "d1a4c954b15b4eac",
        pattern: "; ?Amazon ([^;/]{1,100}) Build\\b",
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
        index: 4429usize,
        id: "af82663cb0910525",
        pattern: "<optional>\\s.*?\\s=\\snew\\s(.*?)\\s]$",
        engine: "PHP PCRE2",
        url: "https://github.com/mockery/mockery/blob/c6401d35bcd28bd997382f2dae3545355ee77865/library/Mockery/Generator/StringManipulation/Pass/MethodDefinitionPass.php",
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
        index: 212usize,
        id: "d7dea33bfffd26d1",
        pattern: " \\w::_\\w+ \\z ",
        engine: "Perl Regexp",
        url: "https://github.com/Perl-Critic/Perl-Critic/blob/368a20326ab47ec7c4b800a2c943feea87cd183e/lib/Perl/Critic/Policy/Variables/ProtectPrivateVars.pm",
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
];
mod measurements {
    use super::*;
    fn setup_native_e8c388a4f13e1814(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_E8C388A4F13E1814, GROUP_NAME, "count_pcre_as_e8c388a4f13e1814")]
    #[bench::empty(args = (0usize), setup = setup_native_e8c388a4f13e1814)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e8c388a4f13e1814)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e8c388a4f13e1814)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e8c388a4f13e1814)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e8c388a4f13e1814)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e8c388a4f13e1814)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e8c388a4f13e1814)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e8c388a4f13e1814)]
    #[bench::space_run(args = (8usize), setup = setup_native_e8c388a4f13e1814)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e8c388a4f13e1814)]
    #[bench::alternating(args = (10usize), setup = setup_native_e8c388a4f13e1814)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e8c388a4f13e1814)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e8c388a4f13e1814)]
    fn native_e8c388a4f13e1814(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e8c388a4f13e1814"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e8c388a4f13e1814(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_E8C388A4F13E1814, GROUP_NAME, "count_rust_as_e8c388a4f13e1814")]
    #[bench::empty(args = (0usize), setup = setup_rust_e8c388a4f13e1814)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e8c388a4f13e1814)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e8c388a4f13e1814)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e8c388a4f13e1814)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e8c388a4f13e1814)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e8c388a4f13e1814)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e8c388a4f13e1814)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e8c388a4f13e1814)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e8c388a4f13e1814)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e8c388a4f13e1814)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e8c388a4f13e1814)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e8c388a4f13e1814)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e8c388a4f13e1814)]
    fn rust_e8c388a4f13e1814(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e8c388a4f13e1814"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e8c388a4f13e1814(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E8C388A4F13E1814,
        GROUP_NAME,
        "count_rust_as_e8c388a4f13e1814"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e8c388a4f13e1814)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e8c388a4f13e1814)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e8c388a4f13e1814)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e8c388a4f13e1814)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e8c388a4f13e1814)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e8c388a4f13e1814)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e8c388a4f13e1814)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e8c388a4f13e1814)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e8c388a4f13e1814)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e8c388a4f13e1814)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e8c388a4f13e1814)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e8c388a4f13e1814)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e8c388a4f13e1814)]
    fn reference_e8c388a4f13e1814(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e8c388a4f13e1814"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c4f5c7c10ee79c8f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_C4F5C7C10EE79C8F, GROUP_NAME, "count_pcre_as_c4f5c7c10ee79c8f")]
    #[bench::empty(args = (0usize), setup = setup_native_c4f5c7c10ee79c8f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c4f5c7c10ee79c8f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c4f5c7c10ee79c8f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c4f5c7c10ee79c8f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c4f5c7c10ee79c8f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c4f5c7c10ee79c8f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c4f5c7c10ee79c8f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c4f5c7c10ee79c8f)]
    #[bench::space_run(args = (8usize), setup = setup_native_c4f5c7c10ee79c8f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c4f5c7c10ee79c8f)]
    #[bench::alternating(args = (10usize), setup = setup_native_c4f5c7c10ee79c8f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c4f5c7c10ee79c8f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c4f5c7c10ee79c8f)]
    fn native_c4f5c7c10ee79c8f(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c4f5c7c10ee79c8f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c4f5c7c10ee79c8f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_C4F5C7C10EE79C8F, GROUP_NAME, "count_rust_as_c4f5c7c10ee79c8f")]
    #[bench::empty(args = (0usize), setup = setup_rust_c4f5c7c10ee79c8f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c4f5c7c10ee79c8f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c4f5c7c10ee79c8f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c4f5c7c10ee79c8f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c4f5c7c10ee79c8f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c4f5c7c10ee79c8f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c4f5c7c10ee79c8f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c4f5c7c10ee79c8f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c4f5c7c10ee79c8f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c4f5c7c10ee79c8f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c4f5c7c10ee79c8f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c4f5c7c10ee79c8f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c4f5c7c10ee79c8f)]
    fn rust_c4f5c7c10ee79c8f(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c4f5c7c10ee79c8f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c4f5c7c10ee79c8f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C4F5C7C10EE79C8F,
        GROUP_NAME,
        "count_rust_as_c4f5c7c10ee79c8f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c4f5c7c10ee79c8f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c4f5c7c10ee79c8f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c4f5c7c10ee79c8f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c4f5c7c10ee79c8f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c4f5c7c10ee79c8f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c4f5c7c10ee79c8f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c4f5c7c10ee79c8f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c4f5c7c10ee79c8f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c4f5c7c10ee79c8f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c4f5c7c10ee79c8f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c4f5c7c10ee79c8f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c4f5c7c10ee79c8f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c4f5c7c10ee79c8f)]
    fn reference_c4f5c7c10ee79c8f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c4f5c7c10ee79c8f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_cd016af6707c539e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_CD016AF6707C539E,
        GROUP_NAME,
        "count_rust_bby_b_s_cd016af6707c539e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_cd016af6707c539e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_cd016af6707c539e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_cd016af6707c539e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_cd016af6707c539e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_cd016af6707c539e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_cd016af6707c539e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_cd016af6707c539e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_cd016af6707c539e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_cd016af6707c539e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_cd016af6707c539e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_cd016af6707c539e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_cd016af6707c539e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_cd016af6707c539e)]
    fn rust_cd016af6707c539e(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_cd016af6707c539e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_cd016af6707c539e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CD016AF6707C539E,
        GROUP_NAME,
        "count_rust_bby_b_s_cd016af6707c539e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_cd016af6707c539e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_cd016af6707c539e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_cd016af6707c539e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_cd016af6707c539e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_cd016af6707c539e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_cd016af6707c539e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_cd016af6707c539e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_cd016af6707c539e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_cd016af6707c539e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_cd016af6707c539e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_cd016af6707c539e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_cd016af6707c539e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_cd016af6707c539e)]
    fn reference_cd016af6707c539e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_cd016af6707c539e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_84b5ddd5c55b0c0f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_84B5DDD5C55B0C0F,
        GROUP_NAME,
        "count_pcre_s_0_6_84b5ddd5c55b0c0f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_84b5ddd5c55b0c0f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_84b5ddd5c55b0c0f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_84b5ddd5c55b0c0f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_84b5ddd5c55b0c0f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_84b5ddd5c55b0c0f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_84b5ddd5c55b0c0f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_84b5ddd5c55b0c0f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_84b5ddd5c55b0c0f)]
    #[bench::space_run(args = (8usize), setup = setup_native_84b5ddd5c55b0c0f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_84b5ddd5c55b0c0f)]
    #[bench::alternating(args = (10usize), setup = setup_native_84b5ddd5c55b0c0f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_84b5ddd5c55b0c0f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_84b5ddd5c55b0c0f)]
    fn native_84b5ddd5c55b0c0f(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_84b5ddd5c55b0c0f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_84b5ddd5c55b0c0f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_84B5DDD5C55B0C0F, GROUP_NAME, "count_rust_s_0_6_84b5ddd5c55b0c0f")]
    #[bench::empty(args = (0usize), setup = setup_rust_84b5ddd5c55b0c0f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_84b5ddd5c55b0c0f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_84b5ddd5c55b0c0f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_84b5ddd5c55b0c0f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_84b5ddd5c55b0c0f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_84b5ddd5c55b0c0f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_84b5ddd5c55b0c0f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_84b5ddd5c55b0c0f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_84b5ddd5c55b0c0f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_84b5ddd5c55b0c0f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_84b5ddd5c55b0c0f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_84b5ddd5c55b0c0f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_84b5ddd5c55b0c0f)]
    fn rust_84b5ddd5c55b0c0f(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_84b5ddd5c55b0c0f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_84b5ddd5c55b0c0f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_84B5DDD5C55B0C0F,
        GROUP_NAME,
        "count_rust_s_0_6_84b5ddd5c55b0c0f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_84b5ddd5c55b0c0f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_84b5ddd5c55b0c0f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_84b5ddd5c55b0c0f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_84b5ddd5c55b0c0f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_84b5ddd5c55b0c0f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_84b5ddd5c55b0c0f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_84b5ddd5c55b0c0f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_84b5ddd5c55b0c0f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_84b5ddd5c55b0c0f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_84b5ddd5c55b0c0f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_84b5ddd5c55b0c0f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_84b5ddd5c55b0c0f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_84b5ddd5c55b0c0f)]
    fn reference_84b5ddd5c55b0c0f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_84b5ddd5c55b0c0f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b284083dd98e44df(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B284083DD98E44DF,
        GROUP_NAME,
        "count_rust_s_0_10_eval_b284083dd98e44df"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b284083dd98e44df)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b284083dd98e44df)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b284083dd98e44df)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b284083dd98e44df)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b284083dd98e44df)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b284083dd98e44df)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b284083dd98e44df)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b284083dd98e44df)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b284083dd98e44df)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b284083dd98e44df)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b284083dd98e44df)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b284083dd98e44df)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b284083dd98e44df)]
    fn rust_b284083dd98e44df(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b284083dd98e44df"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b284083dd98e44df(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B284083DD98E44DF,
        GROUP_NAME,
        "count_rust_s_0_10_eval_b284083dd98e44df"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b284083dd98e44df)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b284083dd98e44df)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b284083dd98e44df)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b284083dd98e44df)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b284083dd98e44df)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b284083dd98e44df)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b284083dd98e44df)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b284083dd98e44df)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b284083dd98e44df)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b284083dd98e44df)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b284083dd98e44df)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b284083dd98e44df)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b284083dd98e44df)]
    fn reference_b284083dd98e44df(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b284083dd98e44df"
        );
        std::hint::black_box(result)
    }
    fn setup_native_429ed8b83d71ab95(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_429ED8B83D71AB95,
        GROUP_NAME,
        "count_pcre_wp_admin_429ed8b83d71ab95"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_429ed8b83d71ab95)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_429ed8b83d71ab95)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_429ed8b83d71ab95)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_429ed8b83d71ab95)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_429ed8b83d71ab95)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_429ed8b83d71ab95)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_429ed8b83d71ab95)]
    #[bench::zero_run(args = (7usize), setup = setup_native_429ed8b83d71ab95)]
    #[bench::space_run(args = (8usize), setup = setup_native_429ed8b83d71ab95)]
    #[bench::newline_run(args = (9usize), setup = setup_native_429ed8b83d71ab95)]
    #[bench::alternating(args = (10usize), setup = setup_native_429ed8b83d71ab95)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_429ed8b83d71ab95)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_429ed8b83d71ab95)]
    fn native_429ed8b83d71ab95(input: support::Input) -> usize {
        let result = native_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_429ed8b83d71ab95"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_429ed8b83d71ab95(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_429ED8B83D71AB95,
        GROUP_NAME,
        "count_rust_wp_admin_429ed8b83d71ab95"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_429ed8b83d71ab95)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_429ed8b83d71ab95)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_429ed8b83d71ab95)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_429ed8b83d71ab95)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_429ed8b83d71ab95)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_429ed8b83d71ab95)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_429ed8b83d71ab95)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_429ed8b83d71ab95)]
    #[bench::space_run(args = (8usize), setup = setup_rust_429ed8b83d71ab95)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_429ed8b83d71ab95)]
    #[bench::alternating(args = (10usize), setup = setup_rust_429ed8b83d71ab95)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_429ed8b83d71ab95)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_429ed8b83d71ab95)]
    fn rust_429ed8b83d71ab95(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_429ed8b83d71ab95"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_429ed8b83d71ab95(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_429ED8B83D71AB95,
        GROUP_NAME,
        "count_rust_wp_admin_429ed8b83d71ab95"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_429ed8b83d71ab95)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_429ed8b83d71ab95)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_429ed8b83d71ab95)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_429ed8b83d71ab95)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_429ed8b83d71ab95)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_429ed8b83d71ab95)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_429ed8b83d71ab95)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_429ed8b83d71ab95)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_429ed8b83d71ab95)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_429ed8b83d71ab95)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_429ed8b83d71ab95)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_429ed8b83d71ab95)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_429ed8b83d71ab95)]
    fn reference_429ed8b83d71ab95(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_429ed8b83d71ab95"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a229506802779ae1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A229506802779AE1,
        GROUP_NAME,
        "count_pcre_wp_admin_user_a229506802779ae1"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a229506802779ae1)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a229506802779ae1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a229506802779ae1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a229506802779ae1)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a229506802779ae1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a229506802779ae1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a229506802779ae1)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a229506802779ae1)]
    #[bench::space_run(args = (8usize), setup = setup_native_a229506802779ae1)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a229506802779ae1)]
    #[bench::alternating(args = (10usize), setup = setup_native_a229506802779ae1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a229506802779ae1)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a229506802779ae1)]
    fn native_a229506802779ae1(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a229506802779ae1"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a229506802779ae1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A229506802779AE1,
        GROUP_NAME,
        "count_rust_wp_admin_user_a229506802779ae1"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a229506802779ae1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a229506802779ae1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a229506802779ae1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a229506802779ae1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a229506802779ae1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a229506802779ae1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a229506802779ae1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a229506802779ae1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a229506802779ae1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a229506802779ae1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a229506802779ae1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a229506802779ae1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a229506802779ae1)]
    fn rust_a229506802779ae1(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a229506802779ae1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a229506802779ae1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A229506802779AE1,
        GROUP_NAME,
        "count_rust_wp_admin_user_a229506802779ae1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a229506802779ae1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a229506802779ae1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a229506802779ae1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a229506802779ae1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a229506802779ae1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a229506802779ae1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a229506802779ae1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a229506802779ae1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a229506802779ae1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a229506802779ae1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a229506802779ae1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a229506802779ae1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a229506802779ae1)]
    fn reference_a229506802779ae1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a229506802779ae1"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b8b7ee9398bc0178(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B8B7EE9398BC0178,
        GROUP_NAME,
        "count_pcre_wp_admin_network_b8b7ee9398bc0178"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b8b7ee9398bc0178)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b8b7ee9398bc0178)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b8b7ee9398bc0178)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b8b7ee9398bc0178)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b8b7ee9398bc0178)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b8b7ee9398bc0178)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b8b7ee9398bc0178)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b8b7ee9398bc0178)]
    #[bench::space_run(args = (8usize), setup = setup_native_b8b7ee9398bc0178)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b8b7ee9398bc0178)]
    #[bench::alternating(args = (10usize), setup = setup_native_b8b7ee9398bc0178)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b8b7ee9398bc0178)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b8b7ee9398bc0178)]
    fn native_b8b7ee9398bc0178(input: support::Input) -> usize {
        let result = native_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b8b7ee9398bc0178"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b8b7ee9398bc0178(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B8B7EE9398BC0178,
        GROUP_NAME,
        "count_rust_wp_admin_network_b8b7ee9398bc0178"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b8b7ee9398bc0178)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b8b7ee9398bc0178)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b8b7ee9398bc0178)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b8b7ee9398bc0178)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b8b7ee9398bc0178)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b8b7ee9398bc0178)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b8b7ee9398bc0178)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b8b7ee9398bc0178)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b8b7ee9398bc0178)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b8b7ee9398bc0178)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b8b7ee9398bc0178)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b8b7ee9398bc0178)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b8b7ee9398bc0178)]
    fn rust_b8b7ee9398bc0178(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b8b7ee9398bc0178"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b8b7ee9398bc0178(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B8B7EE9398BC0178,
        GROUP_NAME,
        "count_rust_wp_admin_network_b8b7ee9398bc0178"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b8b7ee9398bc0178)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b8b7ee9398bc0178)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b8b7ee9398bc0178)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b8b7ee9398bc0178)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b8b7ee9398bc0178)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b8b7ee9398bc0178)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b8b7ee9398bc0178)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b8b7ee9398bc0178)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b8b7ee9398bc0178)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b8b7ee9398bc0178)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b8b7ee9398bc0178)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b8b7ee9398bc0178)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b8b7ee9398bc0178)]
    fn reference_b8b7ee9398bc0178(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b8b7ee9398bc0178"
        );
        std::hint::black_box(result)
    }
    fn setup_native_70926c99b80e5e5b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_70926C99B80E5E5B,
        GROUP_NAME,
        "count_pcre_boundary_70926c99b80e5e5b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_70926c99b80e5e5b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_70926c99b80e5e5b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_70926c99b80e5e5b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_70926c99b80e5e5b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_70926c99b80e5e5b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_70926c99b80e5e5b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_70926c99b80e5e5b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_70926c99b80e5e5b)]
    #[bench::space_run(args = (8usize), setup = setup_native_70926c99b80e5e5b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_70926c99b80e5e5b)]
    #[bench::alternating(args = (10usize), setup = setup_native_70926c99b80e5e5b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_70926c99b80e5e5b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_70926c99b80e5e5b)]
    fn native_70926c99b80e5e5b(input: support::Input) -> usize {
        let result = native_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_70926c99b80e5e5b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_70926c99b80e5e5b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_70926C99B80E5E5B,
        GROUP_NAME,
        "count_rust_boundary_70926c99b80e5e5b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_70926c99b80e5e5b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_70926c99b80e5e5b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_70926c99b80e5e5b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_70926c99b80e5e5b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_70926c99b80e5e5b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_70926c99b80e5e5b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_70926c99b80e5e5b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_70926c99b80e5e5b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_70926c99b80e5e5b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_70926c99b80e5e5b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_70926c99b80e5e5b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_70926c99b80e5e5b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_70926c99b80e5e5b)]
    fn rust_70926c99b80e5e5b(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_70926c99b80e5e5b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_70926c99b80e5e5b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_70926C99B80E5E5B,
        GROUP_NAME,
        "count_rust_boundary_70926c99b80e5e5b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_70926c99b80e5e5b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_70926c99b80e5e5b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_70926c99b80e5e5b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_70926c99b80e5e5b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_70926c99b80e5e5b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_70926c99b80e5e5b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_70926c99b80e5e5b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_70926c99b80e5e5b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_70926c99b80e5e5b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_70926c99b80e5e5b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_70926c99b80e5e5b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_70926c99b80e5e5b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_70926c99b80e5e5b)]
    fn reference_70926c99b80e5e5b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_70926c99b80e5e5b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d64ba4778d1fbfb6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D64BA4778D1FBFB6,
        GROUP_NAME,
        "count_rust_s_from_b_bimport_d64ba4778d1fbfb6"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d64ba4778d1fbfb6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d64ba4778d1fbfb6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d64ba4778d1fbfb6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d64ba4778d1fbfb6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d64ba4778d1fbfb6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d64ba4778d1fbfb6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d64ba4778d1fbfb6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d64ba4778d1fbfb6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d64ba4778d1fbfb6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d64ba4778d1fbfb6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d64ba4778d1fbfb6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d64ba4778d1fbfb6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d64ba4778d1fbfb6)]
    fn rust_d64ba4778d1fbfb6(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d64ba4778d1fbfb6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d64ba4778d1fbfb6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D64BA4778D1FBFB6,
        GROUP_NAME,
        "count_rust_s_from_b_bimport_d64ba4778d1fbfb6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d64ba4778d1fbfb6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d64ba4778d1fbfb6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d64ba4778d1fbfb6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d64ba4778d1fbfb6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d64ba4778d1fbfb6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d64ba4778d1fbfb6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d64ba4778d1fbfb6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d64ba4778d1fbfb6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d64ba4778d1fbfb6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d64ba4778d1fbfb6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d64ba4778d1fbfb6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d64ba4778d1fbfb6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d64ba4778d1fbfb6)]
    fn reference_d64ba4778d1fbfb6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d64ba4778d1fbfb6"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d1a4c954b15b4eac(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D1A4C954B15B4EAC,
        GROUP_NAME,
        "count_pcre_amazon_1_100_build_d1a4c954b15b4eac"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d1a4c954b15b4eac)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d1a4c954b15b4eac)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d1a4c954b15b4eac)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d1a4c954b15b4eac)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d1a4c954b15b4eac)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d1a4c954b15b4eac)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d1a4c954b15b4eac)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d1a4c954b15b4eac)]
    #[bench::space_run(args = (8usize), setup = setup_native_d1a4c954b15b4eac)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d1a4c954b15b4eac)]
    #[bench::alternating(args = (10usize), setup = setup_native_d1a4c954b15b4eac)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d1a4c954b15b4eac)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d1a4c954b15b4eac)]
    fn native_d1a4c954b15b4eac(input: support::Input) -> usize {
        let result = native_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d1a4c954b15b4eac"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d1a4c954b15b4eac(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D1A4C954B15B4EAC,
        GROUP_NAME,
        "count_rust_amazon_1_100_build_d1a4c954b15b4eac"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d1a4c954b15b4eac)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d1a4c954b15b4eac)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d1a4c954b15b4eac)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d1a4c954b15b4eac)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d1a4c954b15b4eac)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d1a4c954b15b4eac)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d1a4c954b15b4eac)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d1a4c954b15b4eac)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d1a4c954b15b4eac)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d1a4c954b15b4eac)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d1a4c954b15b4eac)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d1a4c954b15b4eac)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d1a4c954b15b4eac)]
    fn rust_d1a4c954b15b4eac(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d1a4c954b15b4eac"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d1a4c954b15b4eac(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D1A4C954B15B4EAC,
        GROUP_NAME,
        "count_rust_amazon_1_100_build_d1a4c954b15b4eac"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d1a4c954b15b4eac)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d1a4c954b15b4eac)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d1a4c954b15b4eac)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d1a4c954b15b4eac)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d1a4c954b15b4eac)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d1a4c954b15b4eac)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d1a4c954b15b4eac)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d1a4c954b15b4eac)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d1a4c954b15b4eac)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d1a4c954b15b4eac)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d1a4c954b15b4eac)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d1a4c954b15b4eac)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d1a4c954b15b4eac)]
    fn reference_d1a4c954b15b4eac(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d1a4c954b15b4eac"
        );
        std::hint::black_box(result)
    }
    fn setup_native_af82663cb0910525(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_AF82663CB0910525,
        GROUP_NAME,
        "count_pcre_optional_s_s_snew_af82663cb0910525"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_af82663cb0910525)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_af82663cb0910525)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_af82663cb0910525)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_af82663cb0910525)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_af82663cb0910525)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_af82663cb0910525)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_af82663cb0910525)]
    #[bench::zero_run(args = (7usize), setup = setup_native_af82663cb0910525)]
    #[bench::space_run(args = (8usize), setup = setup_native_af82663cb0910525)]
    #[bench::newline_run(args = (9usize), setup = setup_native_af82663cb0910525)]
    #[bench::alternating(args = (10usize), setup = setup_native_af82663cb0910525)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_af82663cb0910525)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_af82663cb0910525)]
    fn native_af82663cb0910525(input: support::Input) -> usize {
        let result = native_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_af82663cb0910525"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_af82663cb0910525(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_AF82663CB0910525,
        GROUP_NAME,
        "count_rust_optional_s_s_snew_af82663cb0910525"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_af82663cb0910525)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_af82663cb0910525)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_af82663cb0910525)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_af82663cb0910525)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_af82663cb0910525)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_af82663cb0910525)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_af82663cb0910525)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_af82663cb0910525)]
    #[bench::space_run(args = (8usize), setup = setup_rust_af82663cb0910525)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_af82663cb0910525)]
    #[bench::alternating(args = (10usize), setup = setup_rust_af82663cb0910525)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_af82663cb0910525)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_af82663cb0910525)]
    fn rust_af82663cb0910525(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_af82663cb0910525"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_af82663cb0910525(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_AF82663CB0910525,
        GROUP_NAME,
        "count_rust_optional_s_s_snew_af82663cb0910525"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_af82663cb0910525)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_af82663cb0910525)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_af82663cb0910525)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_af82663cb0910525)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_af82663cb0910525)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_af82663cb0910525)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_af82663cb0910525)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_af82663cb0910525)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_af82663cb0910525)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_af82663cb0910525)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_af82663cb0910525)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_af82663cb0910525)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_af82663cb0910525)]
    fn reference_af82663cb0910525(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_af82663cb0910525"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d7dea33bfffd26d1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_D7DEA33BFFFD26D1, GROUP_NAME, "count_rust_w_w_z_d7dea33bfffd26d1")]
    #[bench::empty(args = (0usize), setup = setup_rust_d7dea33bfffd26d1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d7dea33bfffd26d1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d7dea33bfffd26d1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d7dea33bfffd26d1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d7dea33bfffd26d1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d7dea33bfffd26d1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d7dea33bfffd26d1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d7dea33bfffd26d1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d7dea33bfffd26d1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d7dea33bfffd26d1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d7dea33bfffd26d1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d7dea33bfffd26d1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d7dea33bfffd26d1)]
    fn rust_d7dea33bfffd26d1(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d7dea33bfffd26d1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d7dea33bfffd26d1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D7DEA33BFFFD26D1,
        GROUP_NAME,
        "count_rust_w_w_z_d7dea33bfffd26d1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d7dea33bfffd26d1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d7dea33bfffd26d1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d7dea33bfffd26d1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d7dea33bfffd26d1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d7dea33bfffd26d1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d7dea33bfffd26d1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d7dea33bfffd26d1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d7dea33bfffd26d1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d7dea33bfffd26d1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d7dea33bfffd26d1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d7dea33bfffd26d1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d7dea33bfffd26d1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d7dea33bfffd26d1)]
    fn reference_d7dea33bfffd26d1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d7dea33bfffd26d1"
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
                criterion::BenchmarkId::new(NATIVE_E8C388A4F13E1814.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e8c388a4f13e1814(regime);
                    bencher.iter(|| native_e8c388a4f13e1814(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E8C388A4F13E1814.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e8c388a4f13e1814(regime);
                    bencher.iter(|| rust_e8c388a4f13e1814(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E8C388A4F13E1814.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e8c388a4f13e1814(regime);
                    bencher.iter(|| reference_e8c388a4f13e1814(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C4F5C7C10EE79C8F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c4f5c7c10ee79c8f(regime);
                    bencher.iter(|| native_c4f5c7c10ee79c8f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C4F5C7C10EE79C8F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c4f5c7c10ee79c8f(regime);
                    bencher.iter(|| rust_c4f5c7c10ee79c8f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C4F5C7C10EE79C8F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c4f5c7c10ee79c8f(regime);
                    bencher.iter(|| reference_c4f5c7c10ee79c8f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CD016AF6707C539E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_cd016af6707c539e(regime);
                    bencher.iter(|| rust_cd016af6707c539e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CD016AF6707C539E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_cd016af6707c539e(regime);
                    bencher.iter(|| reference_cd016af6707c539e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_84B5DDD5C55B0C0F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_84b5ddd5c55b0c0f(regime);
                    bencher.iter(|| native_84b5ddd5c55b0c0f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_84B5DDD5C55B0C0F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_84b5ddd5c55b0c0f(regime);
                    bencher.iter(|| rust_84b5ddd5c55b0c0f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_84B5DDD5C55B0C0F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_84b5ddd5c55b0c0f(regime);
                    bencher.iter(|| reference_84b5ddd5c55b0c0f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B284083DD98E44DF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b284083dd98e44df(regime);
                    bencher.iter(|| rust_b284083dd98e44df(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B284083DD98E44DF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b284083dd98e44df(regime);
                    bencher.iter(|| reference_b284083dd98e44df(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_429ED8B83D71AB95.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_429ed8b83d71ab95(regime);
                    bencher.iter(|| native_429ed8b83d71ab95(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_429ED8B83D71AB95.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_429ed8b83d71ab95(regime);
                    bencher.iter(|| rust_429ed8b83d71ab95(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_429ED8B83D71AB95.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_429ed8b83d71ab95(regime);
                    bencher.iter(|| reference_429ed8b83d71ab95(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A229506802779AE1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a229506802779ae1(regime);
                    bencher.iter(|| native_a229506802779ae1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A229506802779AE1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a229506802779ae1(regime);
                    bencher.iter(|| rust_a229506802779ae1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A229506802779AE1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a229506802779ae1(regime);
                    bencher.iter(|| reference_a229506802779ae1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B8B7EE9398BC0178.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b8b7ee9398bc0178(regime);
                    bencher.iter(|| native_b8b7ee9398bc0178(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B8B7EE9398BC0178.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b8b7ee9398bc0178(regime);
                    bencher.iter(|| rust_b8b7ee9398bc0178(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B8B7EE9398BC0178.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b8b7ee9398bc0178(regime);
                    bencher.iter(|| reference_b8b7ee9398bc0178(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_70926C99B80E5E5B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_70926c99b80e5e5b(regime);
                    bencher.iter(|| native_70926c99b80e5e5b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_70926C99B80E5E5B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_70926c99b80e5e5b(regime);
                    bencher.iter(|| rust_70926c99b80e5e5b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_70926C99B80E5E5B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_70926c99b80e5e5b(regime);
                    bencher.iter(|| reference_70926c99b80e5e5b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D64BA4778D1FBFB6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d64ba4778d1fbfb6(regime);
                    bencher.iter(|| rust_d64ba4778d1fbfb6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D64BA4778D1FBFB6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d64ba4778d1fbfb6(regime);
                    bencher.iter(|| reference_d64ba4778d1fbfb6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D1A4C954B15B4EAC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d1a4c954b15b4eac(regime);
                    bencher.iter(|| native_d1a4c954b15b4eac(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D1A4C954B15B4EAC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d1a4c954b15b4eac(regime);
                    bencher.iter(|| rust_d1a4c954b15b4eac(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D1A4C954B15B4EAC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d1a4c954b15b4eac(regime);
                    bencher.iter(|| reference_d1a4c954b15b4eac(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_AF82663CB0910525.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_af82663cb0910525(regime);
                    bencher.iter(|| native_af82663cb0910525(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_AF82663CB0910525.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_af82663cb0910525(regime);
                    bencher.iter(|| rust_af82663cb0910525(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_AF82663CB0910525.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_af82663cb0910525(regime);
                    bencher.iter(|| reference_af82663cb0910525(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D7DEA33BFFFD26D1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d7dea33bfffd26d1(regime);
                    bencher.iter(|| rust_d7dea33bfffd26d1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D7DEA33BFFFD26D1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d7dea33bfffd26d1(regime);
                    bencher.iter(|| reference_d7dea33bfffd26d1(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_E8C388A4F13E1814 , RUST_E8C388A4F13E1814 , REFERENCE_E8C388A4F13E1814 , NATIVE_C4F5C7C10EE79C8F , RUST_C4F5C7C10EE79C8F , REFERENCE_C4F5C7C10EE79C8F , RUST_CD016AF6707C539E , REFERENCE_CD016AF6707C539E , NATIVE_84B5DDD5C55B0C0F , RUST_84B5DDD5C55B0C0F , REFERENCE_84B5DDD5C55B0C0F , RUST_B284083DD98E44DF , REFERENCE_B284083DD98E44DF , NATIVE_429ED8B83D71AB95 , RUST_429ED8B83D71AB95 , REFERENCE_429ED8B83D71AB95 , NATIVE_A229506802779AE1 , RUST_A229506802779AE1 , REFERENCE_A229506802779AE1 , NATIVE_B8B7EE9398BC0178 , RUST_B8B7EE9398BC0178 , REFERENCE_B8B7EE9398BC0178 , NATIVE_70926C99B80E5E5B , RUST_70926C99B80E5E5B , REFERENCE_70926C99B80E5E5B , RUST_D64BA4778D1FBFB6 , REFERENCE_D64BA4778D1FBFB6 , NATIVE_D1A4C954B15B4EAC , RUST_D1A4C954B15B4EAC , REFERENCE_D1A4C954B15B4EAC , NATIVE_AF82663CB0910525 , RUST_AF82663CB0910525 , REFERENCE_AF82663CB0910525 , RUST_D7DEA33BFFFD26D1 , REFERENCE_D7DEA33BFFFD26D1] , } , } ,);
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
