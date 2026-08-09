//! Count workloads for related pcre expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_pcre_class_ascii_002";
regexity::regex!(Native0, "[\\x09-\\x0e]", dialect = Pcre);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "[\\x09-\\x0e]", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(Native1, "[()<>@{}\"'\\\\]", dialect = Pcre);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "[()<>@{}\"'\\\\]", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(
    Native2,
    "[\\x00-\\x20\\x22\\x28-\\x29\\x2c\\x2f\\x3a-\\x40\\x5c\\x7b\\x7d\\x7f]",
    dialect = Pcre
);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(
    Rust2,
    "[\\x00-\\x20\\x22\\x28-\\x29\\x2c\\x2f\\x3a-\\x40\\x5c\\x7b\\x7d\\x7f]",
    dialect = Rust
);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(Native3, "(?x)\\+|-|\\*|/|%", dialect = Pcre);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Rust3, "(?x)\\+|-|\\*|/|%", dialect = Rust);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(Native4, "[\\\\\\{\\}\\[\\]\\*\\?]", dialect = Pcre);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Rust4, "[\\\\\\{\\}\\[\\]\\*\\?]", dialect = Rust);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(
    Native5,
    "[\\x21\\x23-\\x27\\x2A\\x2B\\x2D\\x2E\\x30-\\x39\\x41-\\x5A\\x5E-\\x7A\\x7C\\x7E]",
    dialect = Pcre
);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(
    Rust5,
    "[\\x21\\x23-\\x27\\x2A\\x2B\\x2D\\x2E\\x30-\\x39\\x41-\\x5A\\x5E-\\x7A\\x7C\\x7E]",
    dialect = Rust
);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(Native6, "[ ()<>@,;:\"\\/\\[\\]?=]", dialect = Pcre);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Rust6, "[ ()<>@,;:\"\\/\\[\\]?=]", dialect = Rust);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(Native7, "[;\"=${}|&~!\\[()^\\]]", dialect = Pcre);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Rust7, "[;\"=${}|&~!\\[()^\\]]", dialect = Rust);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(Native8, "[\\\\#\\$()*+.?\\@\\[\\]^{|}]", dialect = Pcre);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Rust8, "[\\\\#\\$()*+.?\\@\\[\\]^{|}]", dialect = Rust);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
static ENTRIES: [support::Entry; 9usize] = [
    support::Entry {
        local: 0usize,
        index: 5821usize,
        id: "8d347aa16d9132ee",
        pattern: "[\\x09-\\x0e]",
        engine: "Suricata PCRE",
        url: "https://github.com/ptresearch/AttackDetection/blob/c97fab325bba4baaf7a80d1c2e398ffe7161a163/Telegram/telegram.rules",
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
        index: 5390usize,
        id: "967df5ae03050231",
        pattern: "[()<>@{}\"'\\\\]",
        engine: "PHP PCRE2",
        url: "https://github.com/getgrav/grav/blob/893845561609a74f92cc08a2dd6ed458bcf3734c/system/src/Grav/Common/Media/Traits/MediaObjectTrait.php",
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
        index: 5815usize,
        id: "9d475bdc64e95135",
        pattern: "[\\x00-\\x20\\x22\\x28-\\x29\\x2c\\x2f\\x3a-\\x40\\x5c\\x7b\\x7d\\x7f]",
        engine: "PHP PCRE2",
        url: "https://github.com/guzzle/guzzle/blob/7b7b04a0f5a548bfe9ced4b56f5661deee229ac3/src/Cookie/SetCookie.php",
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
        index: 1772usize,
        id: "b49173ef974451bf",
        pattern: "(?x)\\+|-|\\*|/|%",
        engine: "Oniguruma (TextMate grammar)",
        url: "https://github.com/github/vscode-codeql/blob/f50e5f2756331d89a6b89e53dd28dbb3c903c4cc/syntaxes/ql.tmLanguage.json",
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
        index: 5669usize,
        id: "b7f89fb611df6304",
        pattern: "[\\\\\\{\\}\\[\\]\\*\\?]",
        engine: "Ruby Onigmo",
        url: "https://github.com/chef/chef/blob/7660208e142a6c48eaee90b27a19e4f88624bee0/chef-config/lib/chef-config/path_helper.rb",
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
        index: 5835usize,
        id: "d838fa32b76dc97a",
        pattern: "[\\x21\\x23-\\x27\\x2A\\x2B\\x2D\\x2E\\x30-\\x39\\x41-\\x5A\\x5E-\\x7A\\x7C\\x7E]",
        engine: "Perl Regexp",
        url: "https://github.com/miyagawa/cpanminus/blob/c146b5b5f3426f9c957db929e39703ec5e1ec9a9/App-cpanminus/fatlib/HTTP/Tiny.pm",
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
        index: 5288usize,
        id: "ecc22f2d43c58df6",
        pattern: "[ ()<>@,;:\"\\/\\[\\]?=]",
        engine: "PHP PCRE2",
        url: "https://github.com/PHPMailer/PHPMailer/blob/0dd0d099067f1ff8e0a3649cc989ca3f1975da64/src/PHPMailer.php",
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
        index: 5535usize,
        id: "f68f23ab1b28c93b",
        pattern: "[;\"=${}|&~!\\[()^\\]]",
        engine: "PHP PCRE2",
        url: "https://github.com/sebastianbergmann/phpunit/blob/20921d932420dd756331a2cae657b7b528933c4d/src/Util/PHP/JobRunner.php",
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
        index: 5648usize,
        id: "ff8558c347f30d8d",
        pattern: "[\\\\#\\$()*+.?\\@\\[\\]^{|}]",
        engine: "Perl Regexp",
        url: "https://github.com/Perl-Critic/Perl-Critic/blob/368a20326ab47ec7c4b800a2c943feea87cd183e/lib/Perl/Critic/Policy/RegularExpressions/ProhibitFixedStringMatches.pm",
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
];
mod measurements {
    use super::*;
    fn setup_rust_8d347aa16d9132ee(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8D347AA16D9132EE,
        GROUP_NAME,
        "count_rust_x09_x0e_8d347aa16d9132ee"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8d347aa16d9132ee)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8d347aa16d9132ee)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8d347aa16d9132ee)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8d347aa16d9132ee)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8d347aa16d9132ee)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8d347aa16d9132ee)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8d347aa16d9132ee)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8d347aa16d9132ee)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8d347aa16d9132ee)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8d347aa16d9132ee)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8d347aa16d9132ee)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8d347aa16d9132ee)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8d347aa16d9132ee)]
    fn rust_8d347aa16d9132ee(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8d347aa16d9132ee"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8d347aa16d9132ee(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8D347AA16D9132EE,
        GROUP_NAME,
        "count_rust_x09_x0e_8d347aa16d9132ee"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8d347aa16d9132ee)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8d347aa16d9132ee)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8d347aa16d9132ee)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8d347aa16d9132ee)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8d347aa16d9132ee)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8d347aa16d9132ee)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8d347aa16d9132ee)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8d347aa16d9132ee)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8d347aa16d9132ee)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8d347aa16d9132ee)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8d347aa16d9132ee)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8d347aa16d9132ee)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8d347aa16d9132ee)]
    fn reference_8d347aa16d9132ee(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8d347aa16d9132ee"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_967df5ae03050231(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_967DF5AE03050231,
        GROUP_NAME,
        "count_rust_pattern_967df5ae03050231"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_967df5ae03050231)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_967df5ae03050231)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_967df5ae03050231)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_967df5ae03050231)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_967df5ae03050231)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_967df5ae03050231)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_967df5ae03050231)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_967df5ae03050231)]
    #[bench::space_run(args = (8usize), setup = setup_rust_967df5ae03050231)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_967df5ae03050231)]
    #[bench::alternating(args = (10usize), setup = setup_rust_967df5ae03050231)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_967df5ae03050231)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_967df5ae03050231)]
    fn rust_967df5ae03050231(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_967df5ae03050231"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_967df5ae03050231(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_967DF5AE03050231,
        GROUP_NAME,
        "count_rust_pattern_967df5ae03050231"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_967df5ae03050231)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_967df5ae03050231)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_967df5ae03050231)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_967df5ae03050231)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_967df5ae03050231)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_967df5ae03050231)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_967df5ae03050231)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_967df5ae03050231)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_967df5ae03050231)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_967df5ae03050231)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_967df5ae03050231)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_967df5ae03050231)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_967df5ae03050231)]
    fn reference_967df5ae03050231(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_967df5ae03050231"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9d475bdc64e95135(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9D475BDC64E95135,
        GROUP_NAME,
        "count_rust_x00_x20_x22_x28_9d475bdc64e95135"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9d475bdc64e95135)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9d475bdc64e95135)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9d475bdc64e95135)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9d475bdc64e95135)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9d475bdc64e95135)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9d475bdc64e95135)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9d475bdc64e95135)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9d475bdc64e95135)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9d475bdc64e95135)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9d475bdc64e95135)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9d475bdc64e95135)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9d475bdc64e95135)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9d475bdc64e95135)]
    fn rust_9d475bdc64e95135(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9d475bdc64e95135"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9d475bdc64e95135(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9D475BDC64E95135,
        GROUP_NAME,
        "count_rust_x00_x20_x22_x28_9d475bdc64e95135"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9d475bdc64e95135)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9d475bdc64e95135)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9d475bdc64e95135)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9d475bdc64e95135)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9d475bdc64e95135)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9d475bdc64e95135)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9d475bdc64e95135)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9d475bdc64e95135)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9d475bdc64e95135)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9d475bdc64e95135)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9d475bdc64e95135)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9d475bdc64e95135)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9d475bdc64e95135)]
    fn reference_9d475bdc64e95135(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9d475bdc64e95135"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b49173ef974451bf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_B49173EF974451BF, GROUP_NAME, "count_rust_x_b49173ef974451bf")]
    #[bench::empty(args = (0usize), setup = setup_rust_b49173ef974451bf)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b49173ef974451bf)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b49173ef974451bf)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b49173ef974451bf)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b49173ef974451bf)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b49173ef974451bf)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b49173ef974451bf)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b49173ef974451bf)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b49173ef974451bf)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b49173ef974451bf)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b49173ef974451bf)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b49173ef974451bf)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b49173ef974451bf)]
    fn rust_b49173ef974451bf(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b49173ef974451bf"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b49173ef974451bf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B49173EF974451BF,
        GROUP_NAME,
        "count_rust_x_b49173ef974451bf"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b49173ef974451bf)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b49173ef974451bf)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b49173ef974451bf)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b49173ef974451bf)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b49173ef974451bf)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b49173ef974451bf)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b49173ef974451bf)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b49173ef974451bf)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b49173ef974451bf)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b49173ef974451bf)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b49173ef974451bf)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b49173ef974451bf)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b49173ef974451bf)]
    fn reference_b49173ef974451bf(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b49173ef974451bf"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b7f89fb611df6304(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B7F89FB611DF6304,
        GROUP_NAME,
        "count_rust_pattern_b7f89fb611df6304"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b7f89fb611df6304)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b7f89fb611df6304)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b7f89fb611df6304)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b7f89fb611df6304)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b7f89fb611df6304)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b7f89fb611df6304)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b7f89fb611df6304)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b7f89fb611df6304)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b7f89fb611df6304)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b7f89fb611df6304)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b7f89fb611df6304)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b7f89fb611df6304)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b7f89fb611df6304)]
    fn rust_b7f89fb611df6304(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b7f89fb611df6304"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b7f89fb611df6304(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B7F89FB611DF6304,
        GROUP_NAME,
        "count_rust_pattern_b7f89fb611df6304"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b7f89fb611df6304)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b7f89fb611df6304)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b7f89fb611df6304)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b7f89fb611df6304)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b7f89fb611df6304)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b7f89fb611df6304)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b7f89fb611df6304)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b7f89fb611df6304)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b7f89fb611df6304)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b7f89fb611df6304)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b7f89fb611df6304)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b7f89fb611df6304)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b7f89fb611df6304)]
    fn reference_b7f89fb611df6304(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b7f89fb611df6304"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d838fa32b76dc97a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D838FA32B76DC97A,
        GROUP_NAME,
        "count_rust_x21_x23_x27_x2a_d838fa32b76dc97a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d838fa32b76dc97a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d838fa32b76dc97a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d838fa32b76dc97a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d838fa32b76dc97a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d838fa32b76dc97a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d838fa32b76dc97a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d838fa32b76dc97a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d838fa32b76dc97a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d838fa32b76dc97a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d838fa32b76dc97a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d838fa32b76dc97a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d838fa32b76dc97a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d838fa32b76dc97a)]
    fn rust_d838fa32b76dc97a(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d838fa32b76dc97a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d838fa32b76dc97a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D838FA32B76DC97A,
        GROUP_NAME,
        "count_rust_x21_x23_x27_x2a_d838fa32b76dc97a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d838fa32b76dc97a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d838fa32b76dc97a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d838fa32b76dc97a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d838fa32b76dc97a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d838fa32b76dc97a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d838fa32b76dc97a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d838fa32b76dc97a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d838fa32b76dc97a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d838fa32b76dc97a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d838fa32b76dc97a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d838fa32b76dc97a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d838fa32b76dc97a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d838fa32b76dc97a)]
    fn reference_d838fa32b76dc97a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d838fa32b76dc97a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ecc22f2d43c58df6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_ECC22F2D43C58DF6,
        GROUP_NAME,
        "count_rust_pattern_ecc22f2d43c58df6"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ecc22f2d43c58df6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ecc22f2d43c58df6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ecc22f2d43c58df6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ecc22f2d43c58df6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ecc22f2d43c58df6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ecc22f2d43c58df6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ecc22f2d43c58df6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ecc22f2d43c58df6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ecc22f2d43c58df6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ecc22f2d43c58df6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ecc22f2d43c58df6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ecc22f2d43c58df6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ecc22f2d43c58df6)]
    fn rust_ecc22f2d43c58df6(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ecc22f2d43c58df6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ecc22f2d43c58df6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_ECC22F2D43C58DF6,
        GROUP_NAME,
        "count_rust_pattern_ecc22f2d43c58df6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ecc22f2d43c58df6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ecc22f2d43c58df6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ecc22f2d43c58df6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ecc22f2d43c58df6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ecc22f2d43c58df6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ecc22f2d43c58df6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ecc22f2d43c58df6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ecc22f2d43c58df6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ecc22f2d43c58df6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ecc22f2d43c58df6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ecc22f2d43c58df6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ecc22f2d43c58df6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ecc22f2d43c58df6)]
    fn reference_ecc22f2d43c58df6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ecc22f2d43c58df6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f68f23ab1b28c93b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F68F23AB1B28C93B,
        GROUP_NAME,
        "count_rust_pattern_f68f23ab1b28c93b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f68f23ab1b28c93b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f68f23ab1b28c93b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f68f23ab1b28c93b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f68f23ab1b28c93b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f68f23ab1b28c93b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f68f23ab1b28c93b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f68f23ab1b28c93b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f68f23ab1b28c93b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f68f23ab1b28c93b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f68f23ab1b28c93b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f68f23ab1b28c93b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f68f23ab1b28c93b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f68f23ab1b28c93b)]
    fn rust_f68f23ab1b28c93b(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f68f23ab1b28c93b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f68f23ab1b28c93b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F68F23AB1B28C93B,
        GROUP_NAME,
        "count_rust_pattern_f68f23ab1b28c93b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f68f23ab1b28c93b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f68f23ab1b28c93b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f68f23ab1b28c93b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f68f23ab1b28c93b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f68f23ab1b28c93b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f68f23ab1b28c93b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f68f23ab1b28c93b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f68f23ab1b28c93b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f68f23ab1b28c93b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f68f23ab1b28c93b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f68f23ab1b28c93b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f68f23ab1b28c93b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f68f23ab1b28c93b)]
    fn reference_f68f23ab1b28c93b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f68f23ab1b28c93b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ff8558c347f30d8d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_FF8558C347F30D8D,
        GROUP_NAME,
        "count_rust_pattern_ff8558c347f30d8d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ff8558c347f30d8d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ff8558c347f30d8d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ff8558c347f30d8d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ff8558c347f30d8d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ff8558c347f30d8d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ff8558c347f30d8d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ff8558c347f30d8d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ff8558c347f30d8d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ff8558c347f30d8d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ff8558c347f30d8d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ff8558c347f30d8d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ff8558c347f30d8d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ff8558c347f30d8d)]
    fn rust_ff8558c347f30d8d(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ff8558c347f30d8d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ff8558c347f30d8d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FF8558C347F30D8D,
        GROUP_NAME,
        "count_rust_pattern_ff8558c347f30d8d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ff8558c347f30d8d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ff8558c347f30d8d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ff8558c347f30d8d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ff8558c347f30d8d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ff8558c347f30d8d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ff8558c347f30d8d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ff8558c347f30d8d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ff8558c347f30d8d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ff8558c347f30d8d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ff8558c347f30d8d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ff8558c347f30d8d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ff8558c347f30d8d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ff8558c347f30d8d)]
    fn reference_ff8558c347f30d8d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ff8558c347f30d8d"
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
                criterion::BenchmarkId::new(RUST_8D347AA16D9132EE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8d347aa16d9132ee(regime);
                    bencher.iter(|| rust_8d347aa16d9132ee(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8D347AA16D9132EE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8d347aa16d9132ee(regime);
                    bencher.iter(|| reference_8d347aa16d9132ee(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_967DF5AE03050231.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_967df5ae03050231(regime);
                    bencher.iter(|| rust_967df5ae03050231(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_967DF5AE03050231.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_967df5ae03050231(regime);
                    bencher.iter(|| reference_967df5ae03050231(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9D475BDC64E95135.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9d475bdc64e95135(regime);
                    bencher.iter(|| rust_9d475bdc64e95135(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9D475BDC64E95135.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9d475bdc64e95135(regime);
                    bencher.iter(|| reference_9d475bdc64e95135(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B49173EF974451BF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b49173ef974451bf(regime);
                    bencher.iter(|| rust_b49173ef974451bf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B49173EF974451BF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b49173ef974451bf(regime);
                    bencher.iter(|| reference_b49173ef974451bf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B7F89FB611DF6304.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b7f89fb611df6304(regime);
                    bencher.iter(|| rust_b7f89fb611df6304(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B7F89FB611DF6304.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b7f89fb611df6304(regime);
                    bencher.iter(|| reference_b7f89fb611df6304(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D838FA32B76DC97A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d838fa32b76dc97a(regime);
                    bencher.iter(|| rust_d838fa32b76dc97a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D838FA32B76DC97A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d838fa32b76dc97a(regime);
                    bencher.iter(|| reference_d838fa32b76dc97a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_ECC22F2D43C58DF6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ecc22f2d43c58df6(regime);
                    bencher.iter(|| rust_ecc22f2d43c58df6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_ECC22F2D43C58DF6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ecc22f2d43c58df6(regime);
                    bencher.iter(|| reference_ecc22f2d43c58df6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F68F23AB1B28C93B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f68f23ab1b28c93b(regime);
                    bencher.iter(|| rust_f68f23ab1b28c93b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F68F23AB1B28C93B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f68f23ab1b28c93b(regime);
                    bencher.iter(|| reference_f68f23ab1b28c93b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FF8558C347F30D8D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ff8558c347f30d8d(regime);
                    bencher.iter(|| rust_ff8558c347f30d8d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FF8558C347F30D8D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ff8558c347f30d8d(regime);
                    bencher.iter(|| reference_ff8558c347f30d8d(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [RUST_8D347AA16D9132EE , REFERENCE_8D347AA16D9132EE , RUST_967DF5AE03050231 , REFERENCE_967DF5AE03050231 , RUST_9D475BDC64E95135 , REFERENCE_9D475BDC64E95135 , RUST_B49173EF974451BF , REFERENCE_B49173EF974451BF , RUST_B7F89FB611DF6304 , REFERENCE_B7F89FB611DF6304 , RUST_D838FA32B76DC97A , REFERENCE_D838FA32B76DC97A , RUST_ECC22F2D43C58DF6 , REFERENCE_ECC22F2D43C58DF6 , RUST_F68F23AB1B28C93B , REFERENCE_F68F23AB1B28C93B , RUST_FF8558C347F30D8D , REFERENCE_FF8558C347F30D8D] , } , } ,);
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
