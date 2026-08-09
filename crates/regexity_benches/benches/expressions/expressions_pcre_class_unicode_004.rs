//! Count workloads for related pcre expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_pcre_class_unicode_004";
regexity::regex!(Native0, "[^%a-z0-9 _-]", dialect = Pcre);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "[^%a-z0-9 _-]", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(Native1, "[^a-z0-9\\.\\-_]", dialect = Pcre);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "[^a-z0-9\\.\\-_]", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(Native2, "[^a-z0-9/=+-]", dialect = Pcre);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, "[^a-z0-9/=+-]", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(Native3, "[^-+*.a-zA-Z0-9\\/]", dialect = Pcre);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Rust3, "[^-+*.a-zA-Z0-9\\/]", dialect = Rust);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(Native4, "[^[:alnum:]_.-]", dialect = Pcre);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Rust4, "[^[:alnum:]_.-]", dialect = Rust);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(Native5, "[^a-z0-9_\\-]", dialect = Pcre);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Rust5, "[^a-z0-9_\\-]", dialect = Rust);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(Native6, "[^[:alnum:]]", dialect = Pcre);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Rust6, "[^[:alnum:]]", dialect = Rust);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(
    Native7,
    "[\\x00-\\x20\\x22\\x25\\x28-\\x2A\\x5B-\\x5D\\x7B\\x7D\\x80-\\xFF]",
    dialect = Pcre
);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(
    Rust7,
    "[\\x00-\\x20\\x22\\x25\\x28-\\x2A\\x5B-\\x5D\\x7B\\x7D\\x80-\\xFF]",
    dialect = Rust
);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(
    Native8,
    "[\\x00-\\x09\\x0b-\\x0d\\x0e-\\x1f\\x7f-\\x9f\\'\\n]",
    dialect = Pcre
);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(
    Rust8,
    "[\\x00-\\x09\\x0b-\\x0d\\x0e-\\x1f\\x7f-\\x9f\\'\\n]",
    dialect = Rust
);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(Native9, "[^-_=0-9a-z]", dialect = Pcre);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Rust9, "[^-_=0-9a-z]", dialect = Rust);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(Native10, "[^0-9a-z\\s/+=]", dialect = Pcre);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Rust10, "[^0-9a-z\\s/+=]", dialect = Rust);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
static ENTRIES: [support::Entry; 11usize] = [
    support::Entry {
        local: 0usize,
        index: 5859usize,
        id: "e3a24c458a8e26c2",
        pattern: "[^%a-z0-9 _-]",
        engine: "PHP PCRE2",
        url: "https://github.com/WordPress/wordpress-develop/blob/3f5fdc537810c3b11f8084f3d35398edad5f8f35/src/wp-includes/formatting.php",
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
        index: 6065usize,
        id: "e5703c8d3109a6d3",
        pattern: "[^a-z0-9\\.\\-_]",
        engine: "PHP PCRE2",
        url: "https://github.com/roundcube/roundcubemail/blob/3283b0e9e86f38e73d8f3736857d48ab9c175867/program/lib/Roundcube/rcube_config.php",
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
        index: 6059usize,
        id: "e6555ee4a5063b4d",
        pattern: "[^a-z0-9/=+-]",
        engine: "PHP PCRE2",
        url: "https://github.com/roundcube/roundcubemail/blob/3283b0e9e86f38e73d8f3736857d48ab9c175867/program/lib/Roundcube/rcube_vcard.php",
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
        index: 5870usize,
        id: "e7a70868c2228b76",
        pattern: "[^-+*.a-zA-Z0-9\\/]",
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
        index: 5960usize,
        id: "e9d883f4bfeb039a",
        pattern: "[^[:alnum:]_.-]",
        engine: "Perl Regexp",
        url: "https://github.com/git/git/blob/f78ce2f7b6df702f93d40b85d6bda92a3f65da79/gitweb/gitweb.perl",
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
        index: 6072usize,
        id: "f2e2cd0bd848a32f",
        pattern: "[^a-z0-9_\\-]",
        engine: "PHP PCRE2",
        url: "https://github.com/WordPress/wordpress-develop/blob/3f5fdc537810c3b11f8084f3d35398edad5f8f35/src/wp-includes/formatting.php",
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
        index: 5958usize,
        id: "f2f58643c6ddff54",
        pattern: "[^[:alnum:]]",
        engine: "Ruby Onigmo",
        url: "https://github.com/forem/forem/blob/e42bbe20603b18de948f38532650e7a11694af92/app/services/feeds/assemble_article_markdown.rb",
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
        index: 5814usize,
        id: "f41bc77f4784825d",
        pattern: "[\\x00-\\x20\\x22\\x25\\x28-\\x2A\\x5B-\\x5D\\x7B\\x7D\\x80-\\xFF]",
        engine: "PHP PCRE2",
        url: "https://github.com/roundcube/roundcubemail/blob/3283b0e9e86f38e73d8f3736857d48ab9c175867/program/lib/Roundcube/rcube_imap_generic.php",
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
        index: 5807usize,
        id: "f8c0a6d1b27ac1f3",
        pattern: "[\\x00-\\x09\\x0b-\\x0d\\x0e-\\x1f\\x7f-\\x9f\\'\\n]",
        engine: "Perl Regexp",
        url: "https://github.com/miyagawa/cpanminus/blob/c146b5b5f3426f9c957db929e39703ec5e1ec9a9/App-cpanminus/fatlib/CPAN/Meta/YAML.pm",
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
        index: 5880usize,
        id: "f9390016f5a5e028",
        pattern: "[^-_=0-9a-z]",
        engine: "Perl Regexp",
        url: "https://github.com/oetiker/SmokePing/blob/54e23d2e48841e1579853dd45d0ed934965ef80a/lib/Smokeping.pm",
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
        index: 5919usize,
        id: "fbba527600e70b33",
        pattern: "[^0-9a-z\\s/+=]",
        engine: "PHP PCRE2",
        url: "https://github.com/roundcube/roundcubemail/blob/3283b0e9e86f38e73d8f3736857d48ab9c175867/program/lib/Roundcube/rcube_washtml.php",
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
];
mod measurements {
    use super::*;
    fn setup_rust_e3a24c458a8e26c2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E3A24C458A8E26C2,
        GROUP_NAME,
        "count_rust_a_z0_9_e3a24c458a8e26c2"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e3a24c458a8e26c2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e3a24c458a8e26c2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e3a24c458a8e26c2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e3a24c458a8e26c2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e3a24c458a8e26c2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e3a24c458a8e26c2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e3a24c458a8e26c2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e3a24c458a8e26c2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e3a24c458a8e26c2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e3a24c458a8e26c2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e3a24c458a8e26c2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e3a24c458a8e26c2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e3a24c458a8e26c2)]
    fn rust_e3a24c458a8e26c2(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e3a24c458a8e26c2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e3a24c458a8e26c2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E3A24C458A8E26C2,
        GROUP_NAME,
        "count_rust_a_z0_9_e3a24c458a8e26c2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e3a24c458a8e26c2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e3a24c458a8e26c2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e3a24c458a8e26c2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e3a24c458a8e26c2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e3a24c458a8e26c2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e3a24c458a8e26c2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e3a24c458a8e26c2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e3a24c458a8e26c2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e3a24c458a8e26c2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e3a24c458a8e26c2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e3a24c458a8e26c2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e3a24c458a8e26c2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e3a24c458a8e26c2)]
    fn reference_e3a24c458a8e26c2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e3a24c458a8e26c2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e5703c8d3109a6d3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E5703C8D3109A6D3,
        GROUP_NAME,
        "count_rust_a_z0_9_e5703c8d3109a6d3"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e5703c8d3109a6d3)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e5703c8d3109a6d3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e5703c8d3109a6d3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e5703c8d3109a6d3)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e5703c8d3109a6d3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e5703c8d3109a6d3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e5703c8d3109a6d3)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e5703c8d3109a6d3)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e5703c8d3109a6d3)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e5703c8d3109a6d3)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e5703c8d3109a6d3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e5703c8d3109a6d3)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e5703c8d3109a6d3)]
    fn rust_e5703c8d3109a6d3(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e5703c8d3109a6d3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e5703c8d3109a6d3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E5703C8D3109A6D3,
        GROUP_NAME,
        "count_rust_a_z0_9_e5703c8d3109a6d3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e5703c8d3109a6d3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e5703c8d3109a6d3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e5703c8d3109a6d3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e5703c8d3109a6d3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e5703c8d3109a6d3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e5703c8d3109a6d3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e5703c8d3109a6d3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e5703c8d3109a6d3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e5703c8d3109a6d3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e5703c8d3109a6d3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e5703c8d3109a6d3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e5703c8d3109a6d3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e5703c8d3109a6d3)]
    fn reference_e5703c8d3109a6d3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e5703c8d3109a6d3"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e6555ee4a5063b4d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E6555EE4A5063B4D,
        GROUP_NAME,
        "count_rust_a_z0_9_e6555ee4a5063b4d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e6555ee4a5063b4d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e6555ee4a5063b4d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e6555ee4a5063b4d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e6555ee4a5063b4d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e6555ee4a5063b4d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e6555ee4a5063b4d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e6555ee4a5063b4d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e6555ee4a5063b4d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e6555ee4a5063b4d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e6555ee4a5063b4d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e6555ee4a5063b4d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e6555ee4a5063b4d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e6555ee4a5063b4d)]
    fn rust_e6555ee4a5063b4d(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e6555ee4a5063b4d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e6555ee4a5063b4d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E6555EE4A5063B4D,
        GROUP_NAME,
        "count_rust_a_z0_9_e6555ee4a5063b4d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e6555ee4a5063b4d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e6555ee4a5063b4d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e6555ee4a5063b4d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e6555ee4a5063b4d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e6555ee4a5063b4d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e6555ee4a5063b4d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e6555ee4a5063b4d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e6555ee4a5063b4d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e6555ee4a5063b4d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e6555ee4a5063b4d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e6555ee4a5063b4d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e6555ee4a5063b4d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e6555ee4a5063b4d)]
    fn reference_e6555ee4a5063b4d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e6555ee4a5063b4d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e7a70868c2228b76(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E7A70868C2228B76,
        GROUP_NAME,
        "count_rust_a_za_z0_9_e7a70868c2228b76"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e7a70868c2228b76)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e7a70868c2228b76)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e7a70868c2228b76)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e7a70868c2228b76)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e7a70868c2228b76)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e7a70868c2228b76)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e7a70868c2228b76)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e7a70868c2228b76)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e7a70868c2228b76)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e7a70868c2228b76)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e7a70868c2228b76)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e7a70868c2228b76)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e7a70868c2228b76)]
    fn rust_e7a70868c2228b76(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e7a70868c2228b76"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e7a70868c2228b76(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E7A70868C2228B76,
        GROUP_NAME,
        "count_rust_a_za_z0_9_e7a70868c2228b76"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e7a70868c2228b76)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e7a70868c2228b76)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e7a70868c2228b76)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e7a70868c2228b76)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e7a70868c2228b76)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e7a70868c2228b76)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e7a70868c2228b76)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e7a70868c2228b76)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e7a70868c2228b76)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e7a70868c2228b76)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e7a70868c2228b76)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e7a70868c2228b76)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e7a70868c2228b76)]
    fn reference_e7a70868c2228b76(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e7a70868c2228b76"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e9d883f4bfeb039a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_E9D883F4BFEB039A, GROUP_NAME, "count_rust_alnum_e9d883f4bfeb039a")]
    #[bench::empty(args = (0usize), setup = setup_rust_e9d883f4bfeb039a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e9d883f4bfeb039a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e9d883f4bfeb039a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e9d883f4bfeb039a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e9d883f4bfeb039a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e9d883f4bfeb039a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e9d883f4bfeb039a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e9d883f4bfeb039a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e9d883f4bfeb039a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e9d883f4bfeb039a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e9d883f4bfeb039a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e9d883f4bfeb039a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e9d883f4bfeb039a)]
    fn rust_e9d883f4bfeb039a(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e9d883f4bfeb039a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e9d883f4bfeb039a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E9D883F4BFEB039A,
        GROUP_NAME,
        "count_rust_alnum_e9d883f4bfeb039a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e9d883f4bfeb039a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e9d883f4bfeb039a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e9d883f4bfeb039a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e9d883f4bfeb039a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e9d883f4bfeb039a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e9d883f4bfeb039a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e9d883f4bfeb039a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e9d883f4bfeb039a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e9d883f4bfeb039a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e9d883f4bfeb039a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e9d883f4bfeb039a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e9d883f4bfeb039a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e9d883f4bfeb039a)]
    fn reference_e9d883f4bfeb039a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e9d883f4bfeb039a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f2e2cd0bd848a32f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F2E2CD0BD848A32F,
        GROUP_NAME,
        "count_rust_a_z0_9_f2e2cd0bd848a32f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f2e2cd0bd848a32f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f2e2cd0bd848a32f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f2e2cd0bd848a32f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f2e2cd0bd848a32f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f2e2cd0bd848a32f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f2e2cd0bd848a32f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f2e2cd0bd848a32f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f2e2cd0bd848a32f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f2e2cd0bd848a32f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f2e2cd0bd848a32f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f2e2cd0bd848a32f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f2e2cd0bd848a32f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f2e2cd0bd848a32f)]
    fn rust_f2e2cd0bd848a32f(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f2e2cd0bd848a32f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f2e2cd0bd848a32f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F2E2CD0BD848A32F,
        GROUP_NAME,
        "count_rust_a_z0_9_f2e2cd0bd848a32f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f2e2cd0bd848a32f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f2e2cd0bd848a32f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f2e2cd0bd848a32f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f2e2cd0bd848a32f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f2e2cd0bd848a32f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f2e2cd0bd848a32f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f2e2cd0bd848a32f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f2e2cd0bd848a32f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f2e2cd0bd848a32f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f2e2cd0bd848a32f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f2e2cd0bd848a32f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f2e2cd0bd848a32f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f2e2cd0bd848a32f)]
    fn reference_f2e2cd0bd848a32f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f2e2cd0bd848a32f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f2f58643c6ddff54(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_F2F58643C6DDFF54, GROUP_NAME, "count_rust_alnum_f2f58643c6ddff54")]
    #[bench::empty(args = (0usize), setup = setup_rust_f2f58643c6ddff54)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f2f58643c6ddff54)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f2f58643c6ddff54)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f2f58643c6ddff54)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f2f58643c6ddff54)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f2f58643c6ddff54)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f2f58643c6ddff54)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f2f58643c6ddff54)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f2f58643c6ddff54)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f2f58643c6ddff54)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f2f58643c6ddff54)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f2f58643c6ddff54)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f2f58643c6ddff54)]
    fn rust_f2f58643c6ddff54(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f2f58643c6ddff54"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f2f58643c6ddff54(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F2F58643C6DDFF54,
        GROUP_NAME,
        "count_rust_alnum_f2f58643c6ddff54"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f2f58643c6ddff54)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f2f58643c6ddff54)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f2f58643c6ddff54)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f2f58643c6ddff54)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f2f58643c6ddff54)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f2f58643c6ddff54)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f2f58643c6ddff54)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f2f58643c6ddff54)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f2f58643c6ddff54)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f2f58643c6ddff54)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f2f58643c6ddff54)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f2f58643c6ddff54)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f2f58643c6ddff54)]
    fn reference_f2f58643c6ddff54(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f2f58643c6ddff54"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f41bc77f4784825d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F41BC77F4784825D,
        GROUP_NAME,
        "count_rust_x00_x20_x22_x25_f41bc77f4784825d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f41bc77f4784825d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f41bc77f4784825d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f41bc77f4784825d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f41bc77f4784825d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f41bc77f4784825d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f41bc77f4784825d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f41bc77f4784825d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f41bc77f4784825d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f41bc77f4784825d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f41bc77f4784825d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f41bc77f4784825d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f41bc77f4784825d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f41bc77f4784825d)]
    fn rust_f41bc77f4784825d(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f41bc77f4784825d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f41bc77f4784825d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F41BC77F4784825D,
        GROUP_NAME,
        "count_rust_x00_x20_x22_x25_f41bc77f4784825d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f41bc77f4784825d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f41bc77f4784825d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f41bc77f4784825d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f41bc77f4784825d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f41bc77f4784825d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f41bc77f4784825d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f41bc77f4784825d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f41bc77f4784825d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f41bc77f4784825d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f41bc77f4784825d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f41bc77f4784825d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f41bc77f4784825d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f41bc77f4784825d)]
    fn reference_f41bc77f4784825d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f41bc77f4784825d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f8c0a6d1b27ac1f3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F8C0A6D1B27AC1F3,
        GROUP_NAME,
        "count_rust_x00_x09_x0b_x0d_f8c0a6d1b27ac1f3"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f8c0a6d1b27ac1f3)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f8c0a6d1b27ac1f3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f8c0a6d1b27ac1f3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f8c0a6d1b27ac1f3)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f8c0a6d1b27ac1f3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f8c0a6d1b27ac1f3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f8c0a6d1b27ac1f3)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f8c0a6d1b27ac1f3)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f8c0a6d1b27ac1f3)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f8c0a6d1b27ac1f3)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f8c0a6d1b27ac1f3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f8c0a6d1b27ac1f3)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f8c0a6d1b27ac1f3)]
    fn rust_f8c0a6d1b27ac1f3(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f8c0a6d1b27ac1f3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f8c0a6d1b27ac1f3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F8C0A6D1B27AC1F3,
        GROUP_NAME,
        "count_rust_x00_x09_x0b_x0d_f8c0a6d1b27ac1f3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f8c0a6d1b27ac1f3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f8c0a6d1b27ac1f3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f8c0a6d1b27ac1f3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f8c0a6d1b27ac1f3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f8c0a6d1b27ac1f3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f8c0a6d1b27ac1f3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f8c0a6d1b27ac1f3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f8c0a6d1b27ac1f3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f8c0a6d1b27ac1f3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f8c0a6d1b27ac1f3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f8c0a6d1b27ac1f3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f8c0a6d1b27ac1f3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f8c0a6d1b27ac1f3)]
    fn reference_f8c0a6d1b27ac1f3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f8c0a6d1b27ac1f3"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f9390016f5a5e028(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F9390016F5A5E028,
        GROUP_NAME,
        "count_rust_0_9a_z_f9390016f5a5e028"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f9390016f5a5e028)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f9390016f5a5e028)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f9390016f5a5e028)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f9390016f5a5e028)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f9390016f5a5e028)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f9390016f5a5e028)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f9390016f5a5e028)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f9390016f5a5e028)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f9390016f5a5e028)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f9390016f5a5e028)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f9390016f5a5e028)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f9390016f5a5e028)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f9390016f5a5e028)]
    fn rust_f9390016f5a5e028(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f9390016f5a5e028"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f9390016f5a5e028(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F9390016F5A5E028,
        GROUP_NAME,
        "count_rust_0_9a_z_f9390016f5a5e028"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f9390016f5a5e028)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f9390016f5a5e028)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f9390016f5a5e028)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f9390016f5a5e028)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f9390016f5a5e028)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f9390016f5a5e028)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f9390016f5a5e028)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f9390016f5a5e028)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f9390016f5a5e028)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f9390016f5a5e028)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f9390016f5a5e028)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f9390016f5a5e028)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f9390016f5a5e028)]
    fn reference_f9390016f5a5e028(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f9390016f5a5e028"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_fbba527600e70b33(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_FBBA527600E70B33,
        GROUP_NAME,
        "count_rust_0_9a_z_s_fbba527600e70b33"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_fbba527600e70b33)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_fbba527600e70b33)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_fbba527600e70b33)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_fbba527600e70b33)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_fbba527600e70b33)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_fbba527600e70b33)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_fbba527600e70b33)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_fbba527600e70b33)]
    #[bench::space_run(args = (8usize), setup = setup_rust_fbba527600e70b33)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_fbba527600e70b33)]
    #[bench::alternating(args = (10usize), setup = setup_rust_fbba527600e70b33)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_fbba527600e70b33)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_fbba527600e70b33)]
    fn rust_fbba527600e70b33(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_fbba527600e70b33"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_fbba527600e70b33(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FBBA527600E70B33,
        GROUP_NAME,
        "count_rust_0_9a_z_s_fbba527600e70b33"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_fbba527600e70b33)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_fbba527600e70b33)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_fbba527600e70b33)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_fbba527600e70b33)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_fbba527600e70b33)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_fbba527600e70b33)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_fbba527600e70b33)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_fbba527600e70b33)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_fbba527600e70b33)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_fbba527600e70b33)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_fbba527600e70b33)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_fbba527600e70b33)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_fbba527600e70b33)]
    fn reference_fbba527600e70b33(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_fbba527600e70b33"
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
                criterion::BenchmarkId::new(RUST_E3A24C458A8E26C2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e3a24c458a8e26c2(regime);
                    bencher.iter(|| rust_e3a24c458a8e26c2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E3A24C458A8E26C2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e3a24c458a8e26c2(regime);
                    bencher.iter(|| reference_e3a24c458a8e26c2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E5703C8D3109A6D3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e5703c8d3109a6d3(regime);
                    bencher.iter(|| rust_e5703c8d3109a6d3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E5703C8D3109A6D3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e5703c8d3109a6d3(regime);
                    bencher.iter(|| reference_e5703c8d3109a6d3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E6555EE4A5063B4D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e6555ee4a5063b4d(regime);
                    bencher.iter(|| rust_e6555ee4a5063b4d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E6555EE4A5063B4D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e6555ee4a5063b4d(regime);
                    bencher.iter(|| reference_e6555ee4a5063b4d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E7A70868C2228B76.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e7a70868c2228b76(regime);
                    bencher.iter(|| rust_e7a70868c2228b76(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E7A70868C2228B76.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e7a70868c2228b76(regime);
                    bencher.iter(|| reference_e7a70868c2228b76(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E9D883F4BFEB039A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e9d883f4bfeb039a(regime);
                    bencher.iter(|| rust_e9d883f4bfeb039a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E9D883F4BFEB039A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e9d883f4bfeb039a(regime);
                    bencher.iter(|| reference_e9d883f4bfeb039a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F2E2CD0BD848A32F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f2e2cd0bd848a32f(regime);
                    bencher.iter(|| rust_f2e2cd0bd848a32f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F2E2CD0BD848A32F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f2e2cd0bd848a32f(regime);
                    bencher.iter(|| reference_f2e2cd0bd848a32f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F2F58643C6DDFF54.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f2f58643c6ddff54(regime);
                    bencher.iter(|| rust_f2f58643c6ddff54(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F2F58643C6DDFF54.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f2f58643c6ddff54(regime);
                    bencher.iter(|| reference_f2f58643c6ddff54(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F41BC77F4784825D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f41bc77f4784825d(regime);
                    bencher.iter(|| rust_f41bc77f4784825d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F41BC77F4784825D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f41bc77f4784825d(regime);
                    bencher.iter(|| reference_f41bc77f4784825d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F8C0A6D1B27AC1F3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f8c0a6d1b27ac1f3(regime);
                    bencher.iter(|| rust_f8c0a6d1b27ac1f3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F8C0A6D1B27AC1F3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f8c0a6d1b27ac1f3(regime);
                    bencher.iter(|| reference_f8c0a6d1b27ac1f3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F9390016F5A5E028.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f9390016f5a5e028(regime);
                    bencher.iter(|| rust_f9390016f5a5e028(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F9390016F5A5E028.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f9390016f5a5e028(regime);
                    bencher.iter(|| reference_f9390016f5a5e028(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FBBA527600E70B33.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_fbba527600e70b33(regime);
                    bencher.iter(|| rust_fbba527600e70b33(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FBBA527600E70B33.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_fbba527600e70b33(regime);
                    bencher.iter(|| reference_fbba527600e70b33(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [RUST_E3A24C458A8E26C2 , REFERENCE_E3A24C458A8E26C2 , RUST_E5703C8D3109A6D3 , REFERENCE_E5703C8D3109A6D3 , RUST_E6555EE4A5063B4D , REFERENCE_E6555EE4A5063B4D , RUST_E7A70868C2228B76 , REFERENCE_E7A70868C2228B76 , RUST_E9D883F4BFEB039A , REFERENCE_E9D883F4BFEB039A , RUST_F2E2CD0BD848A32F , REFERENCE_F2E2CD0BD848A32F , RUST_F2F58643C6DDFF54 , REFERENCE_F2F58643C6DDFF54 , RUST_F41BC77F4784825D , REFERENCE_F41BC77F4784825D , RUST_F8C0A6D1B27AC1F3 , REFERENCE_F8C0A6D1B27AC1F3 , RUST_F9390016F5A5E028 , REFERENCE_F9390016F5A5E028 , RUST_FBBA527600E70B33 , REFERENCE_FBBA527600E70B33] , } , } ,);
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
