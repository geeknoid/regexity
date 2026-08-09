//! Count workloads for related pcre expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_pcre_alternation_unicode_023";
regexity::regex!(Native0, "(?:.{999,}|\\r)", dialect = Pcre);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "(?:.{999,}|\\r)", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(
    Native1,
    "\\d{1,2}|1\\d\\d|2(?:[0-4]\\d|5[0-5])",
    dialect = Pcre
);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(
    Rust1,
    "\\d{1,2}|1\\d\\d|2(?:[0-4]\\d|5[0-5])",
    dialect = Rust
);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(
    Native2,
    "[\\w\\s\\-,\"'!#%&<>=;:`~/]|\\\\[^AbBdDgGhHkpPRwWXsSzZ0-9]",
    dialect = Pcre
);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(
    Rust2,
    "[\\w\\s\\-,\"'!#%&<>=;:`~/]|\\\\[^AbBdDgGhHkpPRwWXsSzZ0-9]",
    dialect = Rust
);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(
    Native3,
    "PHP_METHOD\\(PHPStanTurbo_|reg::Class\\s+\\w+\\(\"PHPStanTurbo",
    dialect = Pcre
);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(
    Rust3,
    "PHP_METHOD\\(PHPStanTurbo_|reg::Class\\s+\\w+\\(\"PHPStanTurbo",
    dialect = Rust
);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(Native4, "#:|#\\[.+\\]|#\\|", dialect = Pcre);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Rust4, "#:|#\\[.+\\]|#\\|", dialect = Rust);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(
    Native5,
    "_timeout|srv_lock_timeout|group_replication_.*timeout",
    dialect = Pcre
);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(
    Rust5,
    "_timeout|srv_lock_timeout|group_replication_.*timeout",
    dialect = Rust
);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(
    Native6,
    "expression|behavior|javascript:|import[^a]",
    dialect = Pcre
);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(
    Rust6,
    "expression|behavior|javascript:|import[^a]",
    dialect = Rust
);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(Native7, "(?:\\\\\\.\\\\\\.\\\\\\.|…)", dialect = Pcre);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Rust7, "(?:\\\\\\.\\\\\\.\\\\\\.|…)", dialect = Rust);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(
    Native8,
    "✔|✘|\\[OK\\]|\\[!!?\\]|uses DEPRECATED|uses DISABLED|DEPRECATED auth",
    dialect = Pcre
);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(
    Rust8,
    "✔|✘|\\[OK\\]|\\[!!?\\]|uses DEPRECATED|uses DISABLED|DEPRECATED auth",
    dialect = Rust
);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
static ENTRIES: [support::Entry; 9usize] = [
    support::Entry {
        local: 0usize,
        index: 879usize,
        id: "b60e0623800c9d48",
        pattern: "(?:.{999,}|\\r)",
        engine: "Perl Regexp",
        url: "https://github.com/git/git/blob/f78ce2f7b6df702f93d40b85d6bda92a3f65da79/git-send-email.perl",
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
        index: 8047usize,
        id: "e7a40ff9dcc5c2a1",
        pattern: "\\d{1,2}|1\\d\\d|2(?:[0-4]\\d|5[0-5])",
        engine: "Ruby Onigmo",
        url: "https://github.com/gitlabhq/gitlabhq/blob/97b62765a0f7057825987fa10b274a48b677b047/lib/banzai/color_parser.rb",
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
        index: 5801usize,
        id: "40c0c0bf0493efb1",
        pattern: "[\\w\\s\\-,\"'!#%&<>=;:`~/]|\\\\[^AbBdDgGhHkpPRwWXsSzZ0-9]",
        engine: "Ruby Onigmo",
        url: "https://github.com/rubocop/rubocop/blob/503d95b7ae5b714a01c58e542194ec6f3be03213/lib/rubocop/cop/util.rb",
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
        index: 5053usize,
        id: "cd61f16438798d9a",
        pattern: "PHP_METHOD\\(PHPStanTurbo_|reg::Class\\s+\\w+\\(\"PHPStanTurbo",
        engine: "PHP PCRE2",
        url: "https://github.com/phpstan/phpstan-src/blob/65fd60974698cc523962a1100ae47c5152a8a20f/turbo-ext/bin/side-by-side.php",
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
        index: 323usize,
        id: "1995c667a9d9b67d",
        pattern: "#:|#\\[.+\\]|#\\|",
        engine: "Ruby Onigmo",
        url: "https://github.com/rubocop/rubocop/blob/503d95b7ae5b714a01c58e542194ec6f3be03213/lib/rubocop/cop/mixin/line_length_help.rb",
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
        index: 13027usize,
        id: "2c0b28d7018a6c78",
        pattern: "_timeout|srv_lock_timeout|group_replication_.*timeout",
        engine: "Perl Regexp",
        url: "https://github.com/major/MySQLTuner-perl/blob/7282fbaadda399e32dafda7e4f55e4b57d8596d8/build/analyze_mt_output.pl",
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
        index: 13262usize,
        id: "0429232de6084c8e",
        pattern: "expression|behavior|javascript:|import[^a]",
        engine: "PHP PCRE2",
        url: "https://github.com/roundcube/roundcubemail/blob/3283b0e9e86f38e73d8f3736857d48ab9c175867/program/actions/mail/index.php",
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
        index: 995usize,
        id: "963e6e71c555420b",
        pattern: "(?:\\\\\\.\\\\\\.\\\\\\.|…)",
        engine: "Ruby Onigmo",
        url: "https://github.com/discourse/discourse/blob/ed9f07d9f5cebcd9160c149cd179de98256e5dea/lib/i18n/backend/discourse_i18n.rb",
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
        index: 13994usize,
        id: "dd01fe54bebd48ae",
        pattern: "✔|✘|\\[OK\\]|\\[!!?\\]|uses DEPRECATED|uses DISABLED|DEPRECATED auth",
        engine: "Perl Regexp",
        url: "https://github.com/major/MySQLTuner-perl/blob/7282fbaadda399e32dafda7e4f55e4b57d8596d8/build/analyze_mt_output.pl",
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
    fn setup_rust_b60e0623800c9d48(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_B60E0623800C9D48, GROUP_NAME, "count_rust_999_r_b60e0623800c9d48")]
    #[bench::empty(args = (0usize), setup = setup_rust_b60e0623800c9d48)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b60e0623800c9d48)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b60e0623800c9d48)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b60e0623800c9d48)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b60e0623800c9d48)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b60e0623800c9d48)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b60e0623800c9d48)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b60e0623800c9d48)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b60e0623800c9d48)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b60e0623800c9d48)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b60e0623800c9d48)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b60e0623800c9d48)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b60e0623800c9d48)]
    fn rust_b60e0623800c9d48(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b60e0623800c9d48"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b60e0623800c9d48(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B60E0623800C9D48,
        GROUP_NAME,
        "count_rust_999_r_b60e0623800c9d48"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b60e0623800c9d48)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b60e0623800c9d48)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b60e0623800c9d48)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b60e0623800c9d48)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b60e0623800c9d48)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b60e0623800c9d48)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b60e0623800c9d48)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b60e0623800c9d48)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b60e0623800c9d48)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b60e0623800c9d48)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b60e0623800c9d48)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b60e0623800c9d48)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b60e0623800c9d48)]
    fn reference_b60e0623800c9d48(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b60e0623800c9d48"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e7a40ff9dcc5c2a1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E7A40FF9DCC5C2A1,
        GROUP_NAME,
        "count_rust_d_1_2_1_e7a40ff9dcc5c2a1"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e7a40ff9dcc5c2a1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e7a40ff9dcc5c2a1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e7a40ff9dcc5c2a1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e7a40ff9dcc5c2a1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e7a40ff9dcc5c2a1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e7a40ff9dcc5c2a1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e7a40ff9dcc5c2a1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e7a40ff9dcc5c2a1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e7a40ff9dcc5c2a1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e7a40ff9dcc5c2a1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e7a40ff9dcc5c2a1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e7a40ff9dcc5c2a1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e7a40ff9dcc5c2a1)]
    fn rust_e7a40ff9dcc5c2a1(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e7a40ff9dcc5c2a1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e7a40ff9dcc5c2a1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E7A40FF9DCC5C2A1,
        GROUP_NAME,
        "count_rust_d_1_2_1_e7a40ff9dcc5c2a1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e7a40ff9dcc5c2a1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e7a40ff9dcc5c2a1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e7a40ff9dcc5c2a1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e7a40ff9dcc5c2a1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e7a40ff9dcc5c2a1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e7a40ff9dcc5c2a1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e7a40ff9dcc5c2a1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e7a40ff9dcc5c2a1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e7a40ff9dcc5c2a1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e7a40ff9dcc5c2a1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e7a40ff9dcc5c2a1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e7a40ff9dcc5c2a1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e7a40ff9dcc5c2a1)]
    fn reference_e7a40ff9dcc5c2a1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e7a40ff9dcc5c2a1"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_40c0c0bf0493efb1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_40C0C0BF0493EFB1,
        GROUP_NAME,
        "count_rust_w_s_abbddgghhkpprwwxsszz0_9_40c0c0bf0493efb1"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_40c0c0bf0493efb1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_40c0c0bf0493efb1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_40c0c0bf0493efb1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_40c0c0bf0493efb1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_40c0c0bf0493efb1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_40c0c0bf0493efb1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_40c0c0bf0493efb1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_40c0c0bf0493efb1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_40c0c0bf0493efb1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_40c0c0bf0493efb1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_40c0c0bf0493efb1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_40c0c0bf0493efb1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_40c0c0bf0493efb1)]
    fn rust_40c0c0bf0493efb1(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_40c0c0bf0493efb1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_40c0c0bf0493efb1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_40C0C0BF0493EFB1,
        GROUP_NAME,
        "count_rust_w_s_abbddgghhkpprwwxsszz0_9_40c0c0bf0493efb1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_40c0c0bf0493efb1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_40c0c0bf0493efb1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_40c0c0bf0493efb1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_40c0c0bf0493efb1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_40c0c0bf0493efb1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_40c0c0bf0493efb1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_40c0c0bf0493efb1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_40c0c0bf0493efb1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_40c0c0bf0493efb1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_40c0c0bf0493efb1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_40c0c0bf0493efb1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_40c0c0bf0493efb1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_40c0c0bf0493efb1)]
    fn reference_40c0c0bf0493efb1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_40c0c0bf0493efb1"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_cd61f16438798d9a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_CD61F16438798D9A,
        GROUP_NAME,
        "count_rust_php_method_phpstanturbo_reg_cd61f16438798d9a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_cd61f16438798d9a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_cd61f16438798d9a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_cd61f16438798d9a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_cd61f16438798d9a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_cd61f16438798d9a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_cd61f16438798d9a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_cd61f16438798d9a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_cd61f16438798d9a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_cd61f16438798d9a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_cd61f16438798d9a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_cd61f16438798d9a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_cd61f16438798d9a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_cd61f16438798d9a)]
    fn rust_cd61f16438798d9a(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_cd61f16438798d9a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_cd61f16438798d9a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CD61F16438798D9A,
        GROUP_NAME,
        "count_rust_php_method_phpstanturbo_reg_cd61f16438798d9a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_cd61f16438798d9a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_cd61f16438798d9a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_cd61f16438798d9a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_cd61f16438798d9a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_cd61f16438798d9a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_cd61f16438798d9a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_cd61f16438798d9a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_cd61f16438798d9a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_cd61f16438798d9a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_cd61f16438798d9a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_cd61f16438798d9a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_cd61f16438798d9a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_cd61f16438798d9a)]
    fn reference_cd61f16438798d9a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_cd61f16438798d9a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1995c667a9d9b67d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1995C667A9D9B67D,
        GROUP_NAME,
        "count_rust_pattern_1995c667a9d9b67d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1995c667a9d9b67d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1995c667a9d9b67d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1995c667a9d9b67d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1995c667a9d9b67d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1995c667a9d9b67d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1995c667a9d9b67d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1995c667a9d9b67d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1995c667a9d9b67d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1995c667a9d9b67d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1995c667a9d9b67d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1995c667a9d9b67d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1995c667a9d9b67d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1995c667a9d9b67d)]
    fn rust_1995c667a9d9b67d(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1995c667a9d9b67d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1995c667a9d9b67d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1995C667A9D9B67D,
        GROUP_NAME,
        "count_rust_pattern_1995c667a9d9b67d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1995c667a9d9b67d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1995c667a9d9b67d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1995c667a9d9b67d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1995c667a9d9b67d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1995c667a9d9b67d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1995c667a9d9b67d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1995c667a9d9b67d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1995c667a9d9b67d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1995c667a9d9b67d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1995c667a9d9b67d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1995c667a9d9b67d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1995c667a9d9b67d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1995c667a9d9b67d)]
    fn reference_1995c667a9d9b67d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1995c667a9d9b67d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2c0b28d7018a6c78(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2C0B28D7018A6C78,
        GROUP_NAME,
        "count_rust_timeout_srv_lock_timeout_2c0b28d7018a6c78"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2c0b28d7018a6c78)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2c0b28d7018a6c78)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2c0b28d7018a6c78)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2c0b28d7018a6c78)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2c0b28d7018a6c78)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2c0b28d7018a6c78)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2c0b28d7018a6c78)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2c0b28d7018a6c78)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2c0b28d7018a6c78)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2c0b28d7018a6c78)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2c0b28d7018a6c78)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2c0b28d7018a6c78)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2c0b28d7018a6c78)]
    fn rust_2c0b28d7018a6c78(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2c0b28d7018a6c78"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2c0b28d7018a6c78(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2C0B28D7018A6C78,
        GROUP_NAME,
        "count_rust_timeout_srv_lock_timeout_2c0b28d7018a6c78"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2c0b28d7018a6c78)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2c0b28d7018a6c78)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2c0b28d7018a6c78)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2c0b28d7018a6c78)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2c0b28d7018a6c78)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2c0b28d7018a6c78)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2c0b28d7018a6c78)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2c0b28d7018a6c78)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2c0b28d7018a6c78)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2c0b28d7018a6c78)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2c0b28d7018a6c78)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2c0b28d7018a6c78)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2c0b28d7018a6c78)]
    fn reference_2c0b28d7018a6c78(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2c0b28d7018a6c78"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0429232de6084c8e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0429232DE6084C8E,
        GROUP_NAME,
        "count_rust_expression_behavior_javascri_0429232de6084c8e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0429232de6084c8e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0429232de6084c8e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0429232de6084c8e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0429232de6084c8e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0429232de6084c8e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0429232de6084c8e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0429232de6084c8e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0429232de6084c8e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0429232de6084c8e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0429232de6084c8e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0429232de6084c8e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0429232de6084c8e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0429232de6084c8e)]
    fn rust_0429232de6084c8e(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0429232de6084c8e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0429232de6084c8e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0429232DE6084C8E,
        GROUP_NAME,
        "count_rust_expression_behavior_javascri_0429232de6084c8e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0429232de6084c8e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0429232de6084c8e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0429232de6084c8e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0429232de6084c8e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0429232de6084c8e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0429232de6084c8e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0429232de6084c8e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0429232de6084c8e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0429232de6084c8e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0429232de6084c8e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0429232de6084c8e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0429232de6084c8e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0429232de6084c8e)]
    fn reference_0429232de6084c8e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0429232de6084c8e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_963e6e71c555420b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_963E6E71C555420B,
        GROUP_NAME,
        "count_rust_pattern_963e6e71c555420b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_963e6e71c555420b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_963e6e71c555420b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_963e6e71c555420b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_963e6e71c555420b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_963e6e71c555420b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_963e6e71c555420b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_963e6e71c555420b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_963e6e71c555420b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_963e6e71c555420b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_963e6e71c555420b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_963e6e71c555420b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_963e6e71c555420b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_963e6e71c555420b)]
    fn rust_963e6e71c555420b(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_963e6e71c555420b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_963e6e71c555420b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_963E6E71C555420B,
        GROUP_NAME,
        "count_rust_pattern_963e6e71c555420b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_963e6e71c555420b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_963e6e71c555420b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_963e6e71c555420b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_963e6e71c555420b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_963e6e71c555420b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_963e6e71c555420b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_963e6e71c555420b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_963e6e71c555420b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_963e6e71c555420b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_963e6e71c555420b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_963e6e71c555420b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_963e6e71c555420b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_963e6e71c555420b)]
    fn reference_963e6e71c555420b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_963e6e71c555420b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_dd01fe54bebd48ae(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_DD01FE54BEBD48AE,
        GROUP_NAME,
        "count_rust_ok_uses_deprecated_uses_dd01fe54bebd48ae"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_dd01fe54bebd48ae)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_dd01fe54bebd48ae)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_dd01fe54bebd48ae)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_dd01fe54bebd48ae)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_dd01fe54bebd48ae)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_dd01fe54bebd48ae)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_dd01fe54bebd48ae)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_dd01fe54bebd48ae)]
    #[bench::space_run(args = (8usize), setup = setup_rust_dd01fe54bebd48ae)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_dd01fe54bebd48ae)]
    #[bench::alternating(args = (10usize), setup = setup_rust_dd01fe54bebd48ae)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_dd01fe54bebd48ae)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_dd01fe54bebd48ae)]
    fn rust_dd01fe54bebd48ae(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_dd01fe54bebd48ae"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_dd01fe54bebd48ae(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DD01FE54BEBD48AE,
        GROUP_NAME,
        "count_rust_ok_uses_deprecated_uses_dd01fe54bebd48ae"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_dd01fe54bebd48ae)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_dd01fe54bebd48ae)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_dd01fe54bebd48ae)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_dd01fe54bebd48ae)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_dd01fe54bebd48ae)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_dd01fe54bebd48ae)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_dd01fe54bebd48ae)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_dd01fe54bebd48ae)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_dd01fe54bebd48ae)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_dd01fe54bebd48ae)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_dd01fe54bebd48ae)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_dd01fe54bebd48ae)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_dd01fe54bebd48ae)]
    fn reference_dd01fe54bebd48ae(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_dd01fe54bebd48ae"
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
                criterion::BenchmarkId::new(RUST_B60E0623800C9D48.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b60e0623800c9d48(regime);
                    bencher.iter(|| rust_b60e0623800c9d48(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B60E0623800C9D48.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b60e0623800c9d48(regime);
                    bencher.iter(|| reference_b60e0623800c9d48(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E7A40FF9DCC5C2A1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e7a40ff9dcc5c2a1(regime);
                    bencher.iter(|| rust_e7a40ff9dcc5c2a1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E7A40FF9DCC5C2A1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e7a40ff9dcc5c2a1(regime);
                    bencher.iter(|| reference_e7a40ff9dcc5c2a1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_40C0C0BF0493EFB1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_40c0c0bf0493efb1(regime);
                    bencher.iter(|| rust_40c0c0bf0493efb1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_40C0C0BF0493EFB1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_40c0c0bf0493efb1(regime);
                    bencher.iter(|| reference_40c0c0bf0493efb1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CD61F16438798D9A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_cd61f16438798d9a(regime);
                    bencher.iter(|| rust_cd61f16438798d9a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CD61F16438798D9A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_cd61f16438798d9a(regime);
                    bencher.iter(|| reference_cd61f16438798d9a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1995C667A9D9B67D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1995c667a9d9b67d(regime);
                    bencher.iter(|| rust_1995c667a9d9b67d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1995C667A9D9B67D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1995c667a9d9b67d(regime);
                    bencher.iter(|| reference_1995c667a9d9b67d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2C0B28D7018A6C78.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2c0b28d7018a6c78(regime);
                    bencher.iter(|| rust_2c0b28d7018a6c78(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2C0B28D7018A6C78.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2c0b28d7018a6c78(regime);
                    bencher.iter(|| reference_2c0b28d7018a6c78(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0429232DE6084C8E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0429232de6084c8e(regime);
                    bencher.iter(|| rust_0429232de6084c8e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0429232DE6084C8E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0429232de6084c8e(regime);
                    bencher.iter(|| reference_0429232de6084c8e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_963E6E71C555420B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_963e6e71c555420b(regime);
                    bencher.iter(|| rust_963e6e71c555420b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_963E6E71C555420B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_963e6e71c555420b(regime);
                    bencher.iter(|| reference_963e6e71c555420b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DD01FE54BEBD48AE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_dd01fe54bebd48ae(regime);
                    bencher.iter(|| rust_dd01fe54bebd48ae(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DD01FE54BEBD48AE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_dd01fe54bebd48ae(regime);
                    bencher.iter(|| reference_dd01fe54bebd48ae(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [RUST_B60E0623800C9D48 , REFERENCE_B60E0623800C9D48 , RUST_E7A40FF9DCC5C2A1 , REFERENCE_E7A40FF9DCC5C2A1 , RUST_40C0C0BF0493EFB1 , REFERENCE_40C0C0BF0493EFB1 , RUST_CD61F16438798D9A , REFERENCE_CD61F16438798D9A , RUST_1995C667A9D9B67D , REFERENCE_1995C667A9D9B67D , RUST_2C0B28D7018A6C78 , REFERENCE_2C0B28D7018A6C78 , RUST_0429232DE6084C8E , REFERENCE_0429232DE6084C8E , RUST_963E6E71C555420B , REFERENCE_963E6E71C555420B , RUST_DD01FE54BEBD48AE , REFERENCE_DD01FE54BEBD48AE] , } , } ,);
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
