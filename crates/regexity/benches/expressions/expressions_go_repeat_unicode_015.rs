//! Count workloads for related go expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_go_repeat_unicode_015";
regexity::regex!(Native0, "[^\\w]+", dialect = Go);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "[^\\w]+", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(Native1, "[^a-zA-Z\\-_.:0-9@]+", dialect = Go);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "[^a-zA-Z\\-_.:0-9@]+", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(Native2, "[^-[:alnum:]_.]+", dialect = Go);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, "[^-[:alnum:]_.]+", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(Native3, "[^0-9A-Za-z.+-]+", dialect = Go);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Rust3, "[^0-9A-Za-z.+-]+", dialect = Rust);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(Native4, "[,，;；、\\r\\n]+", dialect = Go);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Rust4, "[,，;；、\\r\\n]+", dialect = Rust);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(Native5, "[^\\w._-]+", dialect = Go);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Rust5, "[^\\w._-]+", dialect = Rust);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(Native6, "[\\s]+", dialect = Go);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Rust6, "[\\s]+", dialect = Rust);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(Native7, "[^[:word:]-]+", dialect = Go);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Rust7, "[^[:word:]-]+", dialect = Rust);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
static ENTRIES: [support::Entry; 8usize] = [
    support::Entry {
        local: 0usize,
        index: 6027usize,
        id: "8d5843dc544f4499",
        pattern: "[^\\w]+",
        engine: "Go regexp (RE2)",
        url: "https://github.com/hashicorp/vault/blob/8bce1fbde9b512fecc259ea7ba5bcbcfd6097d40/sdk/framework/openapi.go",
        dialect: "go",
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
        index: 6105usize,
        id: "9a2e2147384443be",
        pattern: "[^a-zA-Z\\-_.:0-9@]+",
        engine: "Go regexp (RE2)",
        url: "https://github.com/kubernetes/kubernetes/blob/fbb9a10c7a0469a6f076873289e18bd680402c80/pkg/kubelet/kubelet_server_journal.go",
        dialect: "go",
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
        index: 5874usize,
        id: "bb6e462621262509",
        pattern: "[^-[:alnum:]_.]+",
        engine: "Go regexp (RE2)",
        url: "https://github.com/influxdata/telegraf/blob/669082efc21ea7f85d51412370ff64d7b41cc8d4/plugins/outputs/instrumental/instrumental.go",
        dialect: "go",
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
        index: 5905usize,
        id: "c69a3497b78b0918",
        pattern: "[^0-9A-Za-z.+-]+",
        engine: "Go regexp (RE2)",
        url: "https://github.com/rclone/rclone/blob/8869a848f2290681a44f681ce57e3754876a4a8f/backend/protondrive/protondrive.go",
        dialect: "go",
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
        index: 16583usize,
        id: "cbbad6f22f323096",
        pattern: "[,，;；、\\r\\n]+",
        engine: "Go regexp (RE2)",
        url: "https://github.com/qidaoyigeren/cs-interview-flow/blob/add8efc638f3a19a2bfbabec32f51c3449d9b622/internal/engine/infinity/chunk.go#L40",
        dialect: "go",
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
        index: 6018usize,
        id: "d3379298c7706e19",
        pattern: "[^\\w._-]+",
        engine: "Go regexp (RE2)",
        url: "https://github.com/cli/cli/blob/cc831722b71c3fc1603e6473bd1d9da27c0605e5/pkg/cmd/repo/shared/repo.go",
        dialect: "go",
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
        index: 5744usize,
        id: "fa97e90b5d46f9f3",
        pattern: "[\\s]+",
        engine: "Go regexp (RE2)",
        url: "https://github.com/go-gitea/gitea/blob/90c43e8e782e303aff163d35b3f54522292b8258/services/mailer/mail.go",
        dialect: "go",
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
        index: 16715usize,
        id: "fce1e6b6d89985bf",
        pattern: "[^[:word:]-]+",
        engine: "Go regexp (RE2)",
        url: "https://github.com/open-beagle/kubernetes/blob/04d3b7903a8dcb762c13a1d8a3396717df3f9522/test/e2e/upgrades/upgrade_suite.go#L65",
        dialect: "go",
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
];
mod measurements {
    use super::*;
    fn setup_rust_8d5843dc544f4499(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_8D5843DC544F4499, GROUP_NAME, "count_rust_w_8d5843dc544f4499")]
    #[bench::empty(args = (0usize), setup = setup_rust_8d5843dc544f4499)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8d5843dc544f4499)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8d5843dc544f4499)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8d5843dc544f4499)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8d5843dc544f4499)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8d5843dc544f4499)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8d5843dc544f4499)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8d5843dc544f4499)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8d5843dc544f4499)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8d5843dc544f4499)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8d5843dc544f4499)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8d5843dc544f4499)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8d5843dc544f4499)]
    fn rust_8d5843dc544f4499(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8d5843dc544f4499"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8d5843dc544f4499(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8D5843DC544F4499,
        GROUP_NAME,
        "count_rust_w_8d5843dc544f4499"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8d5843dc544f4499)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8d5843dc544f4499)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8d5843dc544f4499)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8d5843dc544f4499)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8d5843dc544f4499)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8d5843dc544f4499)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8d5843dc544f4499)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8d5843dc544f4499)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8d5843dc544f4499)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8d5843dc544f4499)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8d5843dc544f4499)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8d5843dc544f4499)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8d5843dc544f4499)]
    fn reference_8d5843dc544f4499(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8d5843dc544f4499"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9a2e2147384443be(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9A2E2147384443BE,
        GROUP_NAME,
        "count_rust_a_za_z_0_9a2e2147384443be"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9a2e2147384443be)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9a2e2147384443be)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9a2e2147384443be)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9a2e2147384443be)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9a2e2147384443be)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9a2e2147384443be)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9a2e2147384443be)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9a2e2147384443be)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9a2e2147384443be)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9a2e2147384443be)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9a2e2147384443be)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9a2e2147384443be)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9a2e2147384443be)]
    fn rust_9a2e2147384443be(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9a2e2147384443be"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9a2e2147384443be(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9A2E2147384443BE,
        GROUP_NAME,
        "count_rust_a_za_z_0_9a2e2147384443be"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9a2e2147384443be)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9a2e2147384443be)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9a2e2147384443be)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9a2e2147384443be)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9a2e2147384443be)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9a2e2147384443be)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9a2e2147384443be)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9a2e2147384443be)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9a2e2147384443be)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9a2e2147384443be)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9a2e2147384443be)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9a2e2147384443be)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9a2e2147384443be)]
    fn reference_9a2e2147384443be(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9a2e2147384443be"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_bb6e462621262509(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_BB6E462621262509, GROUP_NAME, "count_rust_alnum_bb6e462621262509")]
    #[bench::empty(args = (0usize), setup = setup_rust_bb6e462621262509)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_bb6e462621262509)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_bb6e462621262509)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_bb6e462621262509)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_bb6e462621262509)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_bb6e462621262509)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_bb6e462621262509)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_bb6e462621262509)]
    #[bench::space_run(args = (8usize), setup = setup_rust_bb6e462621262509)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_bb6e462621262509)]
    #[bench::alternating(args = (10usize), setup = setup_rust_bb6e462621262509)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_bb6e462621262509)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_bb6e462621262509)]
    fn rust_bb6e462621262509(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_bb6e462621262509"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_bb6e462621262509(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BB6E462621262509,
        GROUP_NAME,
        "count_rust_alnum_bb6e462621262509"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_bb6e462621262509)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_bb6e462621262509)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_bb6e462621262509)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_bb6e462621262509)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_bb6e462621262509)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_bb6e462621262509)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_bb6e462621262509)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_bb6e462621262509)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_bb6e462621262509)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_bb6e462621262509)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_bb6e462621262509)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_bb6e462621262509)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_bb6e462621262509)]
    fn reference_bb6e462621262509(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_bb6e462621262509"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c69a3497b78b0918(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C69A3497B78B0918,
        GROUP_NAME,
        "count_rust_0_9a_za_z_c69a3497b78b0918"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c69a3497b78b0918)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c69a3497b78b0918)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c69a3497b78b0918)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c69a3497b78b0918)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c69a3497b78b0918)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c69a3497b78b0918)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c69a3497b78b0918)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c69a3497b78b0918)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c69a3497b78b0918)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c69a3497b78b0918)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c69a3497b78b0918)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c69a3497b78b0918)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c69a3497b78b0918)]
    fn rust_c69a3497b78b0918(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c69a3497b78b0918"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c69a3497b78b0918(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C69A3497B78B0918,
        GROUP_NAME,
        "count_rust_0_9a_za_z_c69a3497b78b0918"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c69a3497b78b0918)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c69a3497b78b0918)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c69a3497b78b0918)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c69a3497b78b0918)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c69a3497b78b0918)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c69a3497b78b0918)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c69a3497b78b0918)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c69a3497b78b0918)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c69a3497b78b0918)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c69a3497b78b0918)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c69a3497b78b0918)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c69a3497b78b0918)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c69a3497b78b0918)]
    fn reference_c69a3497b78b0918(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c69a3497b78b0918"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_cbbad6f22f323096(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_CBBAD6F22F323096, GROUP_NAME, "count_rust_r_n_cbbad6f22f323096")]
    #[bench::empty(args = (0usize), setup = setup_rust_cbbad6f22f323096)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_cbbad6f22f323096)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_cbbad6f22f323096)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_cbbad6f22f323096)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_cbbad6f22f323096)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_cbbad6f22f323096)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_cbbad6f22f323096)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_cbbad6f22f323096)]
    #[bench::space_run(args = (8usize), setup = setup_rust_cbbad6f22f323096)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_cbbad6f22f323096)]
    #[bench::alternating(args = (10usize), setup = setup_rust_cbbad6f22f323096)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_cbbad6f22f323096)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_cbbad6f22f323096)]
    fn rust_cbbad6f22f323096(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_cbbad6f22f323096"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_cbbad6f22f323096(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CBBAD6F22F323096,
        GROUP_NAME,
        "count_rust_r_n_cbbad6f22f323096"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_cbbad6f22f323096)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_cbbad6f22f323096)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_cbbad6f22f323096)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_cbbad6f22f323096)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_cbbad6f22f323096)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_cbbad6f22f323096)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_cbbad6f22f323096)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_cbbad6f22f323096)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_cbbad6f22f323096)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_cbbad6f22f323096)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_cbbad6f22f323096)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_cbbad6f22f323096)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_cbbad6f22f323096)]
    fn reference_cbbad6f22f323096(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_cbbad6f22f323096"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d3379298c7706e19(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_D3379298C7706E19, GROUP_NAME, "count_rust_w_d3379298c7706e19")]
    #[bench::empty(args = (0usize), setup = setup_rust_d3379298c7706e19)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d3379298c7706e19)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d3379298c7706e19)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d3379298c7706e19)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d3379298c7706e19)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d3379298c7706e19)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d3379298c7706e19)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d3379298c7706e19)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d3379298c7706e19)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d3379298c7706e19)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d3379298c7706e19)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d3379298c7706e19)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d3379298c7706e19)]
    fn rust_d3379298c7706e19(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d3379298c7706e19"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d3379298c7706e19(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D3379298C7706E19,
        GROUP_NAME,
        "count_rust_w_d3379298c7706e19"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d3379298c7706e19)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d3379298c7706e19)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d3379298c7706e19)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d3379298c7706e19)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d3379298c7706e19)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d3379298c7706e19)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d3379298c7706e19)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d3379298c7706e19)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d3379298c7706e19)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d3379298c7706e19)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d3379298c7706e19)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d3379298c7706e19)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d3379298c7706e19)]
    fn reference_d3379298c7706e19(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d3379298c7706e19"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_fa97e90b5d46f9f3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_FA97E90B5D46F9F3, GROUP_NAME, "count_rust_s_fa97e90b5d46f9f3")]
    #[bench::empty(args = (0usize), setup = setup_rust_fa97e90b5d46f9f3)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_fa97e90b5d46f9f3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_fa97e90b5d46f9f3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_fa97e90b5d46f9f3)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_fa97e90b5d46f9f3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_fa97e90b5d46f9f3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_fa97e90b5d46f9f3)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_fa97e90b5d46f9f3)]
    #[bench::space_run(args = (8usize), setup = setup_rust_fa97e90b5d46f9f3)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_fa97e90b5d46f9f3)]
    #[bench::alternating(args = (10usize), setup = setup_rust_fa97e90b5d46f9f3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_fa97e90b5d46f9f3)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_fa97e90b5d46f9f3)]
    fn rust_fa97e90b5d46f9f3(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_fa97e90b5d46f9f3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_fa97e90b5d46f9f3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FA97E90B5D46F9F3,
        GROUP_NAME,
        "count_rust_s_fa97e90b5d46f9f3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_fa97e90b5d46f9f3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_fa97e90b5d46f9f3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_fa97e90b5d46f9f3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_fa97e90b5d46f9f3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_fa97e90b5d46f9f3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_fa97e90b5d46f9f3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_fa97e90b5d46f9f3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_fa97e90b5d46f9f3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_fa97e90b5d46f9f3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_fa97e90b5d46f9f3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_fa97e90b5d46f9f3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_fa97e90b5d46f9f3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_fa97e90b5d46f9f3)]
    fn reference_fa97e90b5d46f9f3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_fa97e90b5d46f9f3"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_fce1e6b6d89985bf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_FCE1E6B6D89985BF, GROUP_NAME, "count_rust_word_fce1e6b6d89985bf")]
    #[bench::empty(args = (0usize), setup = setup_rust_fce1e6b6d89985bf)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_fce1e6b6d89985bf)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_fce1e6b6d89985bf)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_fce1e6b6d89985bf)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_fce1e6b6d89985bf)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_fce1e6b6d89985bf)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_fce1e6b6d89985bf)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_fce1e6b6d89985bf)]
    #[bench::space_run(args = (8usize), setup = setup_rust_fce1e6b6d89985bf)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_fce1e6b6d89985bf)]
    #[bench::alternating(args = (10usize), setup = setup_rust_fce1e6b6d89985bf)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_fce1e6b6d89985bf)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_fce1e6b6d89985bf)]
    fn rust_fce1e6b6d89985bf(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_fce1e6b6d89985bf"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_fce1e6b6d89985bf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FCE1E6B6D89985BF,
        GROUP_NAME,
        "count_rust_word_fce1e6b6d89985bf"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_fce1e6b6d89985bf)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_fce1e6b6d89985bf)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_fce1e6b6d89985bf)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_fce1e6b6d89985bf)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_fce1e6b6d89985bf)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_fce1e6b6d89985bf)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_fce1e6b6d89985bf)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_fce1e6b6d89985bf)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_fce1e6b6d89985bf)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_fce1e6b6d89985bf)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_fce1e6b6d89985bf)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_fce1e6b6d89985bf)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_fce1e6b6d89985bf)]
    fn reference_fce1e6b6d89985bf(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_fce1e6b6d89985bf"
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
                criterion::BenchmarkId::new(RUST_8D5843DC544F4499.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8d5843dc544f4499(regime);
                    bencher.iter(|| rust_8d5843dc544f4499(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8D5843DC544F4499.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8d5843dc544f4499(regime);
                    bencher.iter(|| reference_8d5843dc544f4499(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9A2E2147384443BE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9a2e2147384443be(regime);
                    bencher.iter(|| rust_9a2e2147384443be(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9A2E2147384443BE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9a2e2147384443be(regime);
                    bencher.iter(|| reference_9a2e2147384443be(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BB6E462621262509.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_bb6e462621262509(regime);
                    bencher.iter(|| rust_bb6e462621262509(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BB6E462621262509.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_bb6e462621262509(regime);
                    bencher.iter(|| reference_bb6e462621262509(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C69A3497B78B0918.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c69a3497b78b0918(regime);
                    bencher.iter(|| rust_c69a3497b78b0918(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C69A3497B78B0918.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c69a3497b78b0918(regime);
                    bencher.iter(|| reference_c69a3497b78b0918(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CBBAD6F22F323096.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_cbbad6f22f323096(regime);
                    bencher.iter(|| rust_cbbad6f22f323096(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CBBAD6F22F323096.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_cbbad6f22f323096(regime);
                    bencher.iter(|| reference_cbbad6f22f323096(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D3379298C7706E19.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d3379298c7706e19(regime);
                    bencher.iter(|| rust_d3379298c7706e19(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D3379298C7706E19.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d3379298c7706e19(regime);
                    bencher.iter(|| reference_d3379298c7706e19(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FA97E90B5D46F9F3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_fa97e90b5d46f9f3(regime);
                    bencher.iter(|| rust_fa97e90b5d46f9f3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FA97E90B5D46F9F3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_fa97e90b5d46f9f3(regime);
                    bencher.iter(|| reference_fa97e90b5d46f9f3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FCE1E6B6D89985BF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_fce1e6b6d89985bf(regime);
                    bencher.iter(|| rust_fce1e6b6d89985bf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FCE1E6B6D89985BF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_fce1e6b6d89985bf(regime);
                    bencher.iter(|| reference_fce1e6b6d89985bf(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [RUST_8D5843DC544F4499 , REFERENCE_8D5843DC544F4499 , RUST_9A2E2147384443BE , REFERENCE_9A2E2147384443BE , RUST_BB6E462621262509 , REFERENCE_BB6E462621262509 , RUST_C69A3497B78B0918 , REFERENCE_C69A3497B78B0918 , RUST_CBBAD6F22F323096 , REFERENCE_CBBAD6F22F323096 , RUST_D3379298C7706E19 , REFERENCE_D3379298C7706E19 , RUST_FA97E90B5D46F9F3 , REFERENCE_FA97E90B5D46F9F3 , RUST_FCE1E6B6D89985BF , REFERENCE_FCE1E6B6D89985BF] , } , } ,);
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
