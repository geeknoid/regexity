//! Count workloads for related rust expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_rust_alternation_unicode_002";
regexity::regex!(Native0, "(?s)```[\\s\\S]*?```|`[^`\\n]+`", dialect = Rust);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(
    Native1,
    "\\x1b\\[[0-9;?]*[A-Za-z]|\\x1b\\].*?\\x07",
    dialect = Rust
);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(
    Native2,
    "\"id\"\\s*:\\s*\"(wrk_[^\"]+)\"|id\\s*:\\s*\"(wrk_[^\"]+)\"",
    dialect = Rust
);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(
    Native3,
    "'(?:[sdmt]|ll|ve|re)|\\s?\\p{L}+|\\s?\\p{N}+|\\s?[^\\s\\p{L}\\p{N}]+",
    dialect = Rust
);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(
    Native4,
    "(?i)(?:(?:⚠\u{fe0f}|❌|\\[ERROR\\]).*(?:BadRequestError|AuthenticationError|RateLimitError|HTTP \\d{3}|Non-retryable|API call failed)|API call failed after \\d+ retr(?:y|ies))",
    dialect = Rust
);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Native5, "\\w+|[^\\w\\s]+", dialect = Rust);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(
    Native6,
    "\\x{200b}|\\x{200c}|\\x{200d}|\\x{200e}|\\x{200f}|\\x{202a}|\\x{202b}|\\x{202c}0",
    dialect = Rust
);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
static ENTRIES: [support::Entry; 7usize] = [
    support::Entry {
        local: 0usize,
        index: 14572usize,
        id: "6c0abdbe562bd752",
        pattern: "(?s)```[\\s\\S]*?```|`[^`\\n]+`",
        engine: "Rust regex",
        url: "https://github.com/whatzhang/mdgo/blob/45e45543178ef442056d6297f7ec9b36e20c5b0b/tauri/src-tauri/src/core/document/html_clean.rs#L70",
        dialect: "rust",
        native: Some(native_count_0),
        rust: Some(native_count_0),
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
        index: 14648usize,
        id: "d9306e76772d5d4b",
        pattern: "\\x1b\\[[0-9;?]*[A-Za-z]|\\x1b\\].*?\\x07",
        engine: "Rust regex",
        url: "https://github.com/aftababu/SlashNotes_Collab_Project/blob/e6edc1e2c54eab679ba7bb5c4a8f0e9bf6e94965/src-tauri/src/lib.rs#L3243",
        dialect: "rust",
        native: Some(native_count_1),
        rust: Some(native_count_1),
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
        index: 14421usize,
        id: "777fb95d0c2c3c95",
        pattern: "\"id\"\\s*:\\s*\"(wrk_[^\"]+)\"|id\\s*:\\s*\"(wrk_[^\"]+)\"",
        engine: "Rust regex",
        url: "https://github.com/asma-a1v/CodexBar/blob/15e5d50c581d2224553ee74c095b2da03880f2ca/rust/src/providers/opencode/scraper.rs#L567",
        dialect: "rust",
        native: Some(native_count_2),
        rust: Some(native_count_2),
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
        index: 466usize,
        id: "15d48b0fa58de10e",
        pattern: "'(?:[sdmt]|ll|ve|re)|\\s?\\p{L}+|\\s?\\p{N}+|\\s?[^\\s\\p{L}\\p{N}]+",
        engine: "Rust regex",
        url: "https://github.com/Systemcluster/kitoken/blob/11b655924c8e2a5d51fa3dc6d374bf75d2eada29/src/convert/tiktoken.rs#L235",
        dialect: "rust",
        native: Some(native_count_3),
        rust: Some(native_count_3),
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
        index: 14872usize,
        id: "f0168166e5b6d5d1",
        pattern: "(?i)(?:(?:⚠\u{fe0f}|❌|\\[ERROR\\]).*(?:BadRequestError|AuthenticationError|RateLimitError|HTTP \\d{3}|Non-retryable|API call failed)|API call failed after \\d+ retr(?:y|ies))",
        engine: "Rust regex",
        url: "https://github.com/alexj11324/Cordy/blob/9759f6284d713a1e68b83e6f71571376a4b8cd93/server-rs/crates/patchbay-agent/src/qoder.rs#L148",
        dialect: "rust",
        native: Some(native_count_4),
        rust: Some(native_count_4),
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
        index: 8393usize,
        id: "bd7db5eb6e7b1eee",
        pattern: "\\w+|[^\\w\\s]+",
        engine: "Rust regex",
        url: "https://github.com/huggingface/tokenizers/blob/d5827816baedcbf1cb5b452dea8048150b6872df/tokenizers/src/pre_tokenizers/whitespace.rs#L22",
        dialect: "rust",
        native: Some(native_count_5),
        rust: Some(native_count_5),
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
        index: 8424usize,
        id: "67d25e18dc439eb1",
        pattern: "\\x{200b}|\\x{200c}|\\x{200d}|\\x{200e}|\\x{200f}|\\x{202a}|\\x{202b}|\\x{202c}0",
        engine: "Rust regex",
        url: "https://github.com/facebook/sapling/blob/ec5a6d75a0f6cccccdeeb78195281fcc4b532f93/eden/mononoke/features/hooks/src/implementations/no_insecure_filenames.rs#L44",
        dialect: "rust",
        native: Some(native_count_6),
        rust: Some(native_count_6),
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
    fn setup_native_6c0abdbe562bd752(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_6C0ABDBE562BD752,
        GROUP_NAME,
        "count_rust_s_s_s_n_6c0abdbe562bd752"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_6c0abdbe562bd752)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_6c0abdbe562bd752)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_6c0abdbe562bd752)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_6c0abdbe562bd752)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_6c0abdbe562bd752)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_6c0abdbe562bd752)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_6c0abdbe562bd752)]
    #[bench::zero_run(args = (7usize), setup = setup_native_6c0abdbe562bd752)]
    #[bench::space_run(args = (8usize), setup = setup_native_6c0abdbe562bd752)]
    #[bench::newline_run(args = (9usize), setup = setup_native_6c0abdbe562bd752)]
    #[bench::alternating(args = (10usize), setup = setup_native_6c0abdbe562bd752)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_6c0abdbe562bd752)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_6c0abdbe562bd752)]
    fn native_6c0abdbe562bd752(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_6c0abdbe562bd752"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6c0abdbe562bd752(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6C0ABDBE562BD752,
        GROUP_NAME,
        "count_rust_s_s_s_n_6c0abdbe562bd752"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6c0abdbe562bd752)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6c0abdbe562bd752)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6c0abdbe562bd752)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6c0abdbe562bd752)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6c0abdbe562bd752)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6c0abdbe562bd752)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6c0abdbe562bd752)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6c0abdbe562bd752)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6c0abdbe562bd752)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6c0abdbe562bd752)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6c0abdbe562bd752)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6c0abdbe562bd752)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6c0abdbe562bd752)]
    fn reference_6c0abdbe562bd752(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6c0abdbe562bd752"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d9306e76772d5d4b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D9306E76772D5D4B,
        GROUP_NAME,
        "count_rust_x1b_0_9_a_d9306e76772d5d4b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d9306e76772d5d4b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d9306e76772d5d4b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d9306e76772d5d4b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d9306e76772d5d4b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d9306e76772d5d4b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d9306e76772d5d4b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d9306e76772d5d4b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d9306e76772d5d4b)]
    #[bench::space_run(args = (8usize), setup = setup_native_d9306e76772d5d4b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d9306e76772d5d4b)]
    #[bench::alternating(args = (10usize), setup = setup_native_d9306e76772d5d4b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d9306e76772d5d4b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d9306e76772d5d4b)]
    fn native_d9306e76772d5d4b(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d9306e76772d5d4b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d9306e76772d5d4b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D9306E76772D5D4B,
        GROUP_NAME,
        "count_rust_x1b_0_9_a_d9306e76772d5d4b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d9306e76772d5d4b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d9306e76772d5d4b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d9306e76772d5d4b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d9306e76772d5d4b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d9306e76772d5d4b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d9306e76772d5d4b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d9306e76772d5d4b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d9306e76772d5d4b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d9306e76772d5d4b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d9306e76772d5d4b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d9306e76772d5d4b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d9306e76772d5d4b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d9306e76772d5d4b)]
    fn reference_d9306e76772d5d4b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d9306e76772d5d4b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_777fb95d0c2c3c95(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_777FB95D0C2C3C95,
        GROUP_NAME,
        "count_rust_id_s_s_wrk_777fb95d0c2c3c95"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_777fb95d0c2c3c95)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_777fb95d0c2c3c95)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_777fb95d0c2c3c95)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_777fb95d0c2c3c95)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_777fb95d0c2c3c95)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_777fb95d0c2c3c95)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_777fb95d0c2c3c95)]
    #[bench::zero_run(args = (7usize), setup = setup_native_777fb95d0c2c3c95)]
    #[bench::space_run(args = (8usize), setup = setup_native_777fb95d0c2c3c95)]
    #[bench::newline_run(args = (9usize), setup = setup_native_777fb95d0c2c3c95)]
    #[bench::alternating(args = (10usize), setup = setup_native_777fb95d0c2c3c95)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_777fb95d0c2c3c95)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_777fb95d0c2c3c95)]
    fn native_777fb95d0c2c3c95(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_777fb95d0c2c3c95"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_777fb95d0c2c3c95(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_777FB95D0C2C3C95,
        GROUP_NAME,
        "count_rust_id_s_s_wrk_777fb95d0c2c3c95"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_777fb95d0c2c3c95)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_777fb95d0c2c3c95)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_777fb95d0c2c3c95)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_777fb95d0c2c3c95)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_777fb95d0c2c3c95)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_777fb95d0c2c3c95)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_777fb95d0c2c3c95)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_777fb95d0c2c3c95)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_777fb95d0c2c3c95)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_777fb95d0c2c3c95)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_777fb95d0c2c3c95)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_777fb95d0c2c3c95)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_777fb95d0c2c3c95)]
    fn reference_777fb95d0c2c3c95(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_777fb95d0c2c3c95"
        );
        std::hint::black_box(result)
    }
    fn setup_native_15d48b0fa58de10e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_15D48B0FA58DE10E,
        GROUP_NAME,
        "count_rust_sdmt_ll_ve_re_15d48b0fa58de10e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_15d48b0fa58de10e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_15d48b0fa58de10e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_15d48b0fa58de10e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_15d48b0fa58de10e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_15d48b0fa58de10e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_15d48b0fa58de10e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_15d48b0fa58de10e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_15d48b0fa58de10e)]
    #[bench::space_run(args = (8usize), setup = setup_native_15d48b0fa58de10e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_15d48b0fa58de10e)]
    #[bench::alternating(args = (10usize), setup = setup_native_15d48b0fa58de10e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_15d48b0fa58de10e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_15d48b0fa58de10e)]
    fn native_15d48b0fa58de10e(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_15d48b0fa58de10e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_15d48b0fa58de10e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_15D48B0FA58DE10E,
        GROUP_NAME,
        "count_rust_sdmt_ll_ve_re_15d48b0fa58de10e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_15d48b0fa58de10e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_15d48b0fa58de10e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_15d48b0fa58de10e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_15d48b0fa58de10e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_15d48b0fa58de10e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_15d48b0fa58de10e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_15d48b0fa58de10e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_15d48b0fa58de10e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_15d48b0fa58de10e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_15d48b0fa58de10e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_15d48b0fa58de10e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_15d48b0fa58de10e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_15d48b0fa58de10e)]
    fn reference_15d48b0fa58de10e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_15d48b0fa58de10e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f0168166e5b6d5d1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F0168166E5B6D5D1,
        GROUP_NAME,
        "count_rust_i_error_badrequesterror_auth_f0168166e5b6d5d1"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f0168166e5b6d5d1)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f0168166e5b6d5d1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f0168166e5b6d5d1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f0168166e5b6d5d1)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f0168166e5b6d5d1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f0168166e5b6d5d1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f0168166e5b6d5d1)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f0168166e5b6d5d1)]
    #[bench::space_run(args = (8usize), setup = setup_native_f0168166e5b6d5d1)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f0168166e5b6d5d1)]
    #[bench::alternating(args = (10usize), setup = setup_native_f0168166e5b6d5d1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f0168166e5b6d5d1)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f0168166e5b6d5d1)]
    fn native_f0168166e5b6d5d1(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f0168166e5b6d5d1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f0168166e5b6d5d1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F0168166E5B6D5D1,
        GROUP_NAME,
        "count_rust_i_error_badrequesterror_auth_f0168166e5b6d5d1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f0168166e5b6d5d1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f0168166e5b6d5d1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f0168166e5b6d5d1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f0168166e5b6d5d1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f0168166e5b6d5d1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f0168166e5b6d5d1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f0168166e5b6d5d1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f0168166e5b6d5d1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f0168166e5b6d5d1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f0168166e5b6d5d1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f0168166e5b6d5d1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f0168166e5b6d5d1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f0168166e5b6d5d1)]
    fn reference_f0168166e5b6d5d1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f0168166e5b6d5d1"
        );
        std::hint::black_box(result)
    }
    fn setup_native_bd7db5eb6e7b1eee(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_BD7DB5EB6E7B1EEE,
        GROUP_NAME,
        "count_rust_w_w_s_bd7db5eb6e7b1eee"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_bd7db5eb6e7b1eee)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_bd7db5eb6e7b1eee)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_bd7db5eb6e7b1eee)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_bd7db5eb6e7b1eee)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_bd7db5eb6e7b1eee)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_bd7db5eb6e7b1eee)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_bd7db5eb6e7b1eee)]
    #[bench::zero_run(args = (7usize), setup = setup_native_bd7db5eb6e7b1eee)]
    #[bench::space_run(args = (8usize), setup = setup_native_bd7db5eb6e7b1eee)]
    #[bench::newline_run(args = (9usize), setup = setup_native_bd7db5eb6e7b1eee)]
    #[bench::alternating(args = (10usize), setup = setup_native_bd7db5eb6e7b1eee)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_bd7db5eb6e7b1eee)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_bd7db5eb6e7b1eee)]
    fn native_bd7db5eb6e7b1eee(input: support::Input) -> usize {
        let result = native_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_bd7db5eb6e7b1eee"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_bd7db5eb6e7b1eee(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BD7DB5EB6E7B1EEE,
        GROUP_NAME,
        "count_rust_w_w_s_bd7db5eb6e7b1eee"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_bd7db5eb6e7b1eee)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_bd7db5eb6e7b1eee)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_bd7db5eb6e7b1eee)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_bd7db5eb6e7b1eee)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_bd7db5eb6e7b1eee)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_bd7db5eb6e7b1eee)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_bd7db5eb6e7b1eee)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_bd7db5eb6e7b1eee)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_bd7db5eb6e7b1eee)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_bd7db5eb6e7b1eee)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_bd7db5eb6e7b1eee)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_bd7db5eb6e7b1eee)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_bd7db5eb6e7b1eee)]
    fn reference_bd7db5eb6e7b1eee(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_bd7db5eb6e7b1eee"
        );
        std::hint::black_box(result)
    }
    fn setup_native_67d25e18dc439eb1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_67D25E18DC439EB1,
        GROUP_NAME,
        "count_rust_x_200b_x_200c_67d25e18dc439eb1"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_67d25e18dc439eb1)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_67d25e18dc439eb1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_67d25e18dc439eb1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_67d25e18dc439eb1)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_67d25e18dc439eb1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_67d25e18dc439eb1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_67d25e18dc439eb1)]
    #[bench::zero_run(args = (7usize), setup = setup_native_67d25e18dc439eb1)]
    #[bench::space_run(args = (8usize), setup = setup_native_67d25e18dc439eb1)]
    #[bench::newline_run(args = (9usize), setup = setup_native_67d25e18dc439eb1)]
    #[bench::alternating(args = (10usize), setup = setup_native_67d25e18dc439eb1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_67d25e18dc439eb1)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_67d25e18dc439eb1)]
    fn native_67d25e18dc439eb1(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_67d25e18dc439eb1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_67d25e18dc439eb1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_67D25E18DC439EB1,
        GROUP_NAME,
        "count_rust_x_200b_x_200c_67d25e18dc439eb1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_67d25e18dc439eb1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_67d25e18dc439eb1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_67d25e18dc439eb1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_67d25e18dc439eb1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_67d25e18dc439eb1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_67d25e18dc439eb1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_67d25e18dc439eb1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_67d25e18dc439eb1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_67d25e18dc439eb1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_67d25e18dc439eb1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_67d25e18dc439eb1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_67d25e18dc439eb1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_67d25e18dc439eb1)]
    fn reference_67d25e18dc439eb1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_67d25e18dc439eb1"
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
                criterion::BenchmarkId::new(NATIVE_6C0ABDBE562BD752.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_6c0abdbe562bd752(regime);
                    bencher.iter(|| native_6c0abdbe562bd752(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6C0ABDBE562BD752.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6c0abdbe562bd752(regime);
                    bencher.iter(|| reference_6c0abdbe562bd752(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D9306E76772D5D4B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d9306e76772d5d4b(regime);
                    bencher.iter(|| native_d9306e76772d5d4b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D9306E76772D5D4B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d9306e76772d5d4b(regime);
                    bencher.iter(|| reference_d9306e76772d5d4b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_777FB95D0C2C3C95.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_777fb95d0c2c3c95(regime);
                    bencher.iter(|| native_777fb95d0c2c3c95(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_777FB95D0C2C3C95.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_777fb95d0c2c3c95(regime);
                    bencher.iter(|| reference_777fb95d0c2c3c95(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_15D48B0FA58DE10E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_15d48b0fa58de10e(regime);
                    bencher.iter(|| native_15d48b0fa58de10e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_15D48B0FA58DE10E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_15d48b0fa58de10e(regime);
                    bencher.iter(|| reference_15d48b0fa58de10e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F0168166E5B6D5D1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f0168166e5b6d5d1(regime);
                    bencher.iter(|| native_f0168166e5b6d5d1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F0168166E5B6D5D1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f0168166e5b6d5d1(regime);
                    bencher.iter(|| reference_f0168166e5b6d5d1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_BD7DB5EB6E7B1EEE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_bd7db5eb6e7b1eee(regime);
                    bencher.iter(|| native_bd7db5eb6e7b1eee(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BD7DB5EB6E7B1EEE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_bd7db5eb6e7b1eee(regime);
                    bencher.iter(|| reference_bd7db5eb6e7b1eee(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_67D25E18DC439EB1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_67d25e18dc439eb1(regime);
                    bencher.iter(|| native_67d25e18dc439eb1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_67D25E18DC439EB1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_67d25e18dc439eb1(regime);
                    bencher.iter(|| reference_67d25e18dc439eb1(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_6C0ABDBE562BD752 , REFERENCE_6C0ABDBE562BD752 , NATIVE_D9306E76772D5D4B , REFERENCE_D9306E76772D5D4B , NATIVE_777FB95D0C2C3C95 , REFERENCE_777FB95D0C2C3C95 , NATIVE_15D48B0FA58DE10E , REFERENCE_15D48B0FA58DE10E , NATIVE_F0168166E5B6D5D1 , REFERENCE_F0168166E5B6D5D1 , NATIVE_BD7DB5EB6E7B1EEE , REFERENCE_BD7DB5EB6E7B1EEE , NATIVE_67D25E18DC439EB1 , REFERENCE_67D25E18DC439EB1] , } , } ,);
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
