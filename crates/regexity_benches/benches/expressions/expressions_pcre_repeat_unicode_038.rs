//! Count workloads for related pcre expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_pcre_repeat_unicode_038";
regexity::regex!(Native0, "[\\x{00a0}\\x{200b}]+", dialect = Pcre);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "[\\x{00a0}\\x{200b}]+", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(Native1, "[^-\\._A-Za-z0-9]+", dialect = Pcre);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "[^-\\._A-Za-z0-9]+", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(Native2, "[^a-z0-9\\-_]+", dialect = Pcre);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, "[^a-z0-9\\-_]+", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(Native3, "[^a-z0-9\\+\\-]+", dialect = Pcre);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Rust3, "[^a-z0-9\\+\\-]+", dialect = Rust);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(Native4, "\\S{3}", dialect = Pcre);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Rust4, "\\S{3}", dialect = Rust);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(Native5, "[\\x0e-\\x19\\x80-\\xff]{5}", dialect = Pcre);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Rust5, "[\\x0e-\\x19\\x80-\\xff]{5}", dialect = Rust);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(Native6, "[\\x0e-\\x19\\x80-\\xff]{4}", dialect = Pcre);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Rust6, "[\\x0e-\\x19\\x80-\\xff]{4}", dialect = Rust);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(Native7, "[a-f\\d]{4,64}", dialect = Pcre);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Rust7, "[a-f\\d]{4,64}", dialect = Rust);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(Native8, "(?:\\x00\\x00\\xeb\\x02){10}", dialect = Pcre);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Rust8, "(?:\\x00\\x00\\xeb\\x02){10}", dialect = Rust);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
static ENTRIES: [support::Entry; 9usize] = [
    support::Entry {
        local: 0usize,
        index: 5845usize,
        id: "dd6ff1ee501fd42d",
        pattern: "[\\x{00a0}\\x{200b}]+",
        engine: "PHP PCRE2",
        url: "https://github.com/WordPress/wordpress-develop/blob/3f5fdc537810c3b11f8084f3d35398edad5f8f35/src/wp-includes/shortcodes.php",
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
        index: 5876usize,
        id: "ed059801bcd5098c",
        pattern: "[^-\\._A-Za-z0-9]+",
        engine: "Perl Regexp",
        url: "https://github.com/apache/spamassassin/blob/1b0e6cbed712745b9f564d71e0a2771e2d988a3b/masses/rule-qa/corpus-hourly",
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
        index: 6064usize,
        id: "ef7f2e800f6f3db2",
        pattern: "[^a-z0-9\\-_]+",
        engine: "Ruby Onigmo",
        url: "https://github.com/rails/rails/blob/e1f496d774049d0125b6128525d1bd3bff10e8f8/activesupport/lib/active_support/inflector/transliterate.rb",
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
        index: 6062usize,
        id: "f6af66a55cb73638",
        pattern: "[^a-z0-9\\+\\-]+",
        engine: "Ruby Onigmo",
        url: "https://github.com/discourse/discourse/blob/ed9f07d9f5cebcd9160c149cd179de98256e5dea/app/models/emoji.rb",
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
        index: 7303usize,
        id: "6178eb40661d91d9",
        pattern: "\\S{3}",
        engine: "Suricata PCRE",
        url: "https://github.com/ptresearch/AttackDetection/blob/c97fab325bba4baaf7a80d1c2e398ffe7161a163/scm_tools_rce/scm_tools_rce.rules",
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
        index: 5832usize,
        id: "9328a532fa4966e3",
        pattern: "[\\x0e-\\x19\\x80-\\xff]{5}",
        engine: "Suricata PCRE",
        url: "https://github.com/ptresearch/AttackDetection/blob/c97fab325bba4baaf7a80d1c2e398ffe7161a163/carbanak_pegasus/carbanak_pegasus.rules",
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
        index: 5831usize,
        id: "932ca932fa4d5686",
        pattern: "[\\x0e-\\x19\\x80-\\xff]{4}",
        engine: "Suricata PCRE",
        url: "https://github.com/ptresearch/AttackDetection/blob/c97fab325bba4baaf7a80d1c2e398ffe7161a163/carbanak_pegasus/carbanak_pegasus.rules",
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
        index: 6129usize,
        id: "9fe124a779598f6b",
        pattern: "[a-f\\d]{4,64}",
        engine: "Perl Regexp",
        url: "https://github.com/git/git/blob/f78ce2f7b6df702f93d40b85d6bda92a3f65da79/git-svn.perl",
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
        index: 1023usize,
        id: "401dd1c746bb8141",
        pattern: "(?:\\x00\\x00\\xeb\\x02){10}",
        engine: "Suricata PCRE",
        url: "https://github.com/ptresearch/AttackDetection/blob/c97fab325bba4baaf7a80d1c2e398ffe7161a163/CVE-2018-7445/cve-2018-7445.rules",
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
    fn setup_rust_dd6ff1ee501fd42d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_DD6FF1EE501FD42D,
        GROUP_NAME,
        "count_rust_x_00a0_x_200b_dd6ff1ee501fd42d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_dd6ff1ee501fd42d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_dd6ff1ee501fd42d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_dd6ff1ee501fd42d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_dd6ff1ee501fd42d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_dd6ff1ee501fd42d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_dd6ff1ee501fd42d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_dd6ff1ee501fd42d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_dd6ff1ee501fd42d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_dd6ff1ee501fd42d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_dd6ff1ee501fd42d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_dd6ff1ee501fd42d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_dd6ff1ee501fd42d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_dd6ff1ee501fd42d)]
    fn rust_dd6ff1ee501fd42d(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_dd6ff1ee501fd42d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_dd6ff1ee501fd42d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DD6FF1EE501FD42D,
        GROUP_NAME,
        "count_rust_x_00a0_x_200b_dd6ff1ee501fd42d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_dd6ff1ee501fd42d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_dd6ff1ee501fd42d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_dd6ff1ee501fd42d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_dd6ff1ee501fd42d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_dd6ff1ee501fd42d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_dd6ff1ee501fd42d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_dd6ff1ee501fd42d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_dd6ff1ee501fd42d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_dd6ff1ee501fd42d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_dd6ff1ee501fd42d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_dd6ff1ee501fd42d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_dd6ff1ee501fd42d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_dd6ff1ee501fd42d)]
    fn reference_dd6ff1ee501fd42d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_dd6ff1ee501fd42d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ed059801bcd5098c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_ED059801BCD5098C,
        GROUP_NAME,
        "count_rust_a_za_z0_9_ed059801bcd5098c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ed059801bcd5098c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ed059801bcd5098c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ed059801bcd5098c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ed059801bcd5098c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ed059801bcd5098c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ed059801bcd5098c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ed059801bcd5098c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ed059801bcd5098c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ed059801bcd5098c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ed059801bcd5098c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ed059801bcd5098c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ed059801bcd5098c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ed059801bcd5098c)]
    fn rust_ed059801bcd5098c(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ed059801bcd5098c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ed059801bcd5098c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_ED059801BCD5098C,
        GROUP_NAME,
        "count_rust_a_za_z0_9_ed059801bcd5098c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ed059801bcd5098c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ed059801bcd5098c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ed059801bcd5098c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ed059801bcd5098c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ed059801bcd5098c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ed059801bcd5098c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ed059801bcd5098c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ed059801bcd5098c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ed059801bcd5098c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ed059801bcd5098c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ed059801bcd5098c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ed059801bcd5098c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ed059801bcd5098c)]
    fn reference_ed059801bcd5098c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ed059801bcd5098c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ef7f2e800f6f3db2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_EF7F2E800F6F3DB2,
        GROUP_NAME,
        "count_rust_a_z0_9_ef7f2e800f6f3db2"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ef7f2e800f6f3db2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ef7f2e800f6f3db2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ef7f2e800f6f3db2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ef7f2e800f6f3db2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ef7f2e800f6f3db2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ef7f2e800f6f3db2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ef7f2e800f6f3db2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ef7f2e800f6f3db2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ef7f2e800f6f3db2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ef7f2e800f6f3db2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ef7f2e800f6f3db2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ef7f2e800f6f3db2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ef7f2e800f6f3db2)]
    fn rust_ef7f2e800f6f3db2(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ef7f2e800f6f3db2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ef7f2e800f6f3db2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_EF7F2E800F6F3DB2,
        GROUP_NAME,
        "count_rust_a_z0_9_ef7f2e800f6f3db2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ef7f2e800f6f3db2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ef7f2e800f6f3db2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ef7f2e800f6f3db2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ef7f2e800f6f3db2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ef7f2e800f6f3db2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ef7f2e800f6f3db2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ef7f2e800f6f3db2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ef7f2e800f6f3db2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ef7f2e800f6f3db2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ef7f2e800f6f3db2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ef7f2e800f6f3db2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ef7f2e800f6f3db2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ef7f2e800f6f3db2)]
    fn reference_ef7f2e800f6f3db2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ef7f2e800f6f3db2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f6af66a55cb73638(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F6AF66A55CB73638,
        GROUP_NAME,
        "count_rust_a_z0_9_f6af66a55cb73638"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f6af66a55cb73638)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f6af66a55cb73638)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f6af66a55cb73638)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f6af66a55cb73638)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f6af66a55cb73638)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f6af66a55cb73638)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f6af66a55cb73638)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f6af66a55cb73638)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f6af66a55cb73638)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f6af66a55cb73638)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f6af66a55cb73638)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f6af66a55cb73638)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f6af66a55cb73638)]
    fn rust_f6af66a55cb73638(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f6af66a55cb73638"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f6af66a55cb73638(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F6AF66A55CB73638,
        GROUP_NAME,
        "count_rust_a_z0_9_f6af66a55cb73638"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f6af66a55cb73638)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f6af66a55cb73638)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f6af66a55cb73638)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f6af66a55cb73638)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f6af66a55cb73638)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f6af66a55cb73638)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f6af66a55cb73638)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f6af66a55cb73638)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f6af66a55cb73638)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f6af66a55cb73638)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f6af66a55cb73638)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f6af66a55cb73638)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f6af66a55cb73638)]
    fn reference_f6af66a55cb73638(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f6af66a55cb73638"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6178eb40661d91d9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_6178EB40661D91D9, GROUP_NAME, "count_rust_s_3_6178eb40661d91d9")]
    #[bench::empty(args = (0usize), setup = setup_rust_6178eb40661d91d9)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6178eb40661d91d9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6178eb40661d91d9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6178eb40661d91d9)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6178eb40661d91d9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6178eb40661d91d9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6178eb40661d91d9)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6178eb40661d91d9)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6178eb40661d91d9)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6178eb40661d91d9)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6178eb40661d91d9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6178eb40661d91d9)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6178eb40661d91d9)]
    fn rust_6178eb40661d91d9(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6178eb40661d91d9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6178eb40661d91d9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6178EB40661D91D9,
        GROUP_NAME,
        "count_rust_s_3_6178eb40661d91d9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6178eb40661d91d9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6178eb40661d91d9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6178eb40661d91d9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6178eb40661d91d9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6178eb40661d91d9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6178eb40661d91d9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6178eb40661d91d9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6178eb40661d91d9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6178eb40661d91d9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6178eb40661d91d9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6178eb40661d91d9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6178eb40661d91d9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6178eb40661d91d9)]
    fn reference_6178eb40661d91d9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6178eb40661d91d9"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9328a532fa4966e3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9328A532FA4966E3,
        GROUP_NAME,
        "count_rust_x0e_x19_x80_xff_9328a532fa4966e3"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9328a532fa4966e3)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9328a532fa4966e3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9328a532fa4966e3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9328a532fa4966e3)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9328a532fa4966e3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9328a532fa4966e3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9328a532fa4966e3)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9328a532fa4966e3)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9328a532fa4966e3)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9328a532fa4966e3)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9328a532fa4966e3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9328a532fa4966e3)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9328a532fa4966e3)]
    fn rust_9328a532fa4966e3(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9328a532fa4966e3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9328a532fa4966e3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9328A532FA4966E3,
        GROUP_NAME,
        "count_rust_x0e_x19_x80_xff_9328a532fa4966e3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9328a532fa4966e3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9328a532fa4966e3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9328a532fa4966e3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9328a532fa4966e3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9328a532fa4966e3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9328a532fa4966e3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9328a532fa4966e3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9328a532fa4966e3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9328a532fa4966e3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9328a532fa4966e3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9328a532fa4966e3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9328a532fa4966e3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9328a532fa4966e3)]
    fn reference_9328a532fa4966e3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9328a532fa4966e3"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_932ca932fa4d5686(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_932CA932FA4D5686,
        GROUP_NAME,
        "count_rust_x0e_x19_x80_xff_932ca932fa4d5686"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_932ca932fa4d5686)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_932ca932fa4d5686)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_932ca932fa4d5686)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_932ca932fa4d5686)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_932ca932fa4d5686)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_932ca932fa4d5686)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_932ca932fa4d5686)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_932ca932fa4d5686)]
    #[bench::space_run(args = (8usize), setup = setup_rust_932ca932fa4d5686)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_932ca932fa4d5686)]
    #[bench::alternating(args = (10usize), setup = setup_rust_932ca932fa4d5686)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_932ca932fa4d5686)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_932ca932fa4d5686)]
    fn rust_932ca932fa4d5686(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_932ca932fa4d5686"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_932ca932fa4d5686(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_932CA932FA4D5686,
        GROUP_NAME,
        "count_rust_x0e_x19_x80_xff_932ca932fa4d5686"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_932ca932fa4d5686)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_932ca932fa4d5686)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_932ca932fa4d5686)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_932ca932fa4d5686)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_932ca932fa4d5686)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_932ca932fa4d5686)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_932ca932fa4d5686)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_932ca932fa4d5686)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_932ca932fa4d5686)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_932ca932fa4d5686)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_932ca932fa4d5686)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_932ca932fa4d5686)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_932ca932fa4d5686)]
    fn reference_932ca932fa4d5686(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_932ca932fa4d5686"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9fe124a779598f6b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9FE124A779598F6B,
        GROUP_NAME,
        "count_rust_a_f_d_4_9fe124a779598f6b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9fe124a779598f6b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9fe124a779598f6b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9fe124a779598f6b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9fe124a779598f6b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9fe124a779598f6b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9fe124a779598f6b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9fe124a779598f6b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9fe124a779598f6b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9fe124a779598f6b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9fe124a779598f6b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9fe124a779598f6b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9fe124a779598f6b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9fe124a779598f6b)]
    fn rust_9fe124a779598f6b(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9fe124a779598f6b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9fe124a779598f6b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9FE124A779598F6B,
        GROUP_NAME,
        "count_rust_a_f_d_4_9fe124a779598f6b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9fe124a779598f6b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9fe124a779598f6b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9fe124a779598f6b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9fe124a779598f6b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9fe124a779598f6b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9fe124a779598f6b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9fe124a779598f6b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9fe124a779598f6b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9fe124a779598f6b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9fe124a779598f6b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9fe124a779598f6b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9fe124a779598f6b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9fe124a779598f6b)]
    fn reference_9fe124a779598f6b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9fe124a779598f6b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_401dd1c746bb8141(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_401DD1C746BB8141,
        GROUP_NAME,
        "count_rust_x00_x00_xeb_x02_401dd1c746bb8141"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_401dd1c746bb8141)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_401dd1c746bb8141)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_401dd1c746bb8141)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_401dd1c746bb8141)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_401dd1c746bb8141)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_401dd1c746bb8141)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_401dd1c746bb8141)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_401dd1c746bb8141)]
    #[bench::space_run(args = (8usize), setup = setup_rust_401dd1c746bb8141)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_401dd1c746bb8141)]
    #[bench::alternating(args = (10usize), setup = setup_rust_401dd1c746bb8141)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_401dd1c746bb8141)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_401dd1c746bb8141)]
    fn rust_401dd1c746bb8141(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_401dd1c746bb8141"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_401dd1c746bb8141(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_401DD1C746BB8141,
        GROUP_NAME,
        "count_rust_x00_x00_xeb_x02_401dd1c746bb8141"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_401dd1c746bb8141)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_401dd1c746bb8141)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_401dd1c746bb8141)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_401dd1c746bb8141)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_401dd1c746bb8141)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_401dd1c746bb8141)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_401dd1c746bb8141)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_401dd1c746bb8141)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_401dd1c746bb8141)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_401dd1c746bb8141)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_401dd1c746bb8141)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_401dd1c746bb8141)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_401dd1c746bb8141)]
    fn reference_401dd1c746bb8141(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_401dd1c746bb8141"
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
                criterion::BenchmarkId::new(RUST_DD6FF1EE501FD42D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_dd6ff1ee501fd42d(regime);
                    bencher.iter(|| rust_dd6ff1ee501fd42d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DD6FF1EE501FD42D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_dd6ff1ee501fd42d(regime);
                    bencher.iter(|| reference_dd6ff1ee501fd42d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_ED059801BCD5098C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ed059801bcd5098c(regime);
                    bencher.iter(|| rust_ed059801bcd5098c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_ED059801BCD5098C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ed059801bcd5098c(regime);
                    bencher.iter(|| reference_ed059801bcd5098c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_EF7F2E800F6F3DB2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ef7f2e800f6f3db2(regime);
                    bencher.iter(|| rust_ef7f2e800f6f3db2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_EF7F2E800F6F3DB2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ef7f2e800f6f3db2(regime);
                    bencher.iter(|| reference_ef7f2e800f6f3db2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F6AF66A55CB73638.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f6af66a55cb73638(regime);
                    bencher.iter(|| rust_f6af66a55cb73638(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F6AF66A55CB73638.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f6af66a55cb73638(regime);
                    bencher.iter(|| reference_f6af66a55cb73638(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6178EB40661D91D9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6178eb40661d91d9(regime);
                    bencher.iter(|| rust_6178eb40661d91d9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6178EB40661D91D9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6178eb40661d91d9(regime);
                    bencher.iter(|| reference_6178eb40661d91d9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9328A532FA4966E3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9328a532fa4966e3(regime);
                    bencher.iter(|| rust_9328a532fa4966e3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9328A532FA4966E3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9328a532fa4966e3(regime);
                    bencher.iter(|| reference_9328a532fa4966e3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_932CA932FA4D5686.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_932ca932fa4d5686(regime);
                    bencher.iter(|| rust_932ca932fa4d5686(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_932CA932FA4D5686.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_932ca932fa4d5686(regime);
                    bencher.iter(|| reference_932ca932fa4d5686(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9FE124A779598F6B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9fe124a779598f6b(regime);
                    bencher.iter(|| rust_9fe124a779598f6b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9FE124A779598F6B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9fe124a779598f6b(regime);
                    bencher.iter(|| reference_9fe124a779598f6b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_401DD1C746BB8141.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_401dd1c746bb8141(regime);
                    bencher.iter(|| rust_401dd1c746bb8141(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_401DD1C746BB8141.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_401dd1c746bb8141(regime);
                    bencher.iter(|| reference_401dd1c746bb8141(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [RUST_DD6FF1EE501FD42D , REFERENCE_DD6FF1EE501FD42D , RUST_ED059801BCD5098C , REFERENCE_ED059801BCD5098C , RUST_EF7F2E800F6F3DB2 , REFERENCE_EF7F2E800F6F3DB2 , RUST_F6AF66A55CB73638 , REFERENCE_F6AF66A55CB73638 , RUST_6178EB40661D91D9 , REFERENCE_6178EB40661D91D9 , RUST_9328A532FA4966E3 , REFERENCE_9328A532FA4966E3 , RUST_932CA932FA4D5686 , REFERENCE_932CA932FA4D5686 , RUST_9FE124A779598F6B , REFERENCE_9FE124A779598F6B , RUST_401DD1C746BB8141 , REFERENCE_401DD1C746BB8141] , } , } ,);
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
