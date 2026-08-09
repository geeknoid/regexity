//! Count workloads for related go expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_go_repeat_unicode_anchored_015";
regexity::regex!(Native0, "(?m)--.*$", dialect = Go);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "(?m)--.*$", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(Native1, "(?i)<\\s*a\\b[^>]*>.*?</\\s*a\\s*>", dialect = Go);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "(?i)<\\s*a\\b[^>]*>.*?</\\s*a\\s*>", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(
    Native2,
    "(?m)//# sourceMappingURL=data:application/json[^,]*,([A-Za-z0-9+/=]+)\\s*$",
    dialect = Go
);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(
    Rust2,
    "(?m)//# sourceMappingURL=data:application/json[^,]*,([A-Za-z0-9+/=]+)\\s*$",
    dialect = Rust
);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(Native3, "\\([^()]*\\)$", dialect = Go);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Rust3, "\\([^()]*\\)$", dialect = Rust);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(Native4, "\\|\\s*truncate\\b", dialect = Go);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Rust4, "\\|\\s*truncate\\b", dialect = Rust);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(Native5, "// *@([a-z]*) *(.*)$", dialect = Go);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Rust5, "// *@([a-z]*) *(.*)$", dialect = Rust);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(
    Native6,
    "/apis/datasource.grafana.app/v0alpha1(.*$)",
    dialect = Go
);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(
    Rust6,
    "/apis/datasource.grafana.app/v0alpha1(.*$)",
    dialect = Rust
);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
static ENTRIES: [support::Entry; 7usize] = [
    support::Entry {
        local: 0usize,
        index: 15842usize,
        id: "fd924eca9c296aac",
        pattern: "(?m)--.*$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/mstgnz/sqlmapper/blob/2ceecd5ad35b65bd02eb96b29e4524e112ad18a2/postgres/postgres.go#L86",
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
        index: 1477usize,
        id: "fcf76df2c77b5785",
        pattern: "(?i)<\\s*a\\b[^>]*>.*?</\\s*a\\s*>",
        engine: "Go regexp (RE2)",
        url: "https://github.com/traefik/traefik/blob/f2d0794417e4d06343e6e7c4722143f5b34bee45/internal/anchors.go",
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
        index: 1650usize,
        id: "7aa9ced788f32427",
        pattern: "(?m)//# sourceMappingURL=data:application/json[^,]*,([A-Za-z0-9+/=]+)\\s*$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/gohugoio/hugo/blob/a25af7facfc9de3f17bcd82a9268ded595f0adb4/resources/resource_transformers/babel/babel.go",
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
        index: 15769usize,
        id: "a085a60133d87791",
        pattern: "\\([^()]*\\)$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/onyx-dot-app/onyx/blob/3f11d9ef3492f8beb3d8ae9895e8980f6c589712/cli/internal/deploy/install/status.go#L449",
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
        index: 8556usize,
        id: "15317833811866d6",
        pattern: "\\|\\s*truncate\\b",
        engine: "Go regexp (RE2)",
        url: "https://github.com/hashicorp/vault/blob/8bce1fbde9b512fecc259ea7ba5bcbcfd6097d40/builtin/logical/database/path_config_connection.go",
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
        index: 15993usize,
        id: "b9ef9fcf80b95b0f",
        pattern: "// *@([a-z]*) *(.*)$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/Mgobeaalcoba/golang_programming/blob/bcb713f1b29b558ca5386b13e3351e16ed0ce6d6/pkg/mod/golang.org/x/tools@v0.6.0/go/pointer/pointer_test.go#L271",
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
        index: 15748usize,
        id: "39567f6335f6840d",
        pattern: "/apis/datasource.grafana.app/v0alpha1(.*$)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/grafana/grafana/blob/5e3a02f81d2aadf4bf24fe49ed97d872556f5bf9/pkg/services/apiserver/builder/helper.go#L55",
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
];
mod measurements {
    use super::*;
    fn setup_rust_fd924eca9c296aac(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_FD924ECA9C296AAC, GROUP_NAME, "count_rust_m_fd924eca9c296aac")]
    #[bench::empty(args = (0usize), setup = setup_rust_fd924eca9c296aac)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_fd924eca9c296aac)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_fd924eca9c296aac)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_fd924eca9c296aac)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_fd924eca9c296aac)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_fd924eca9c296aac)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_fd924eca9c296aac)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_fd924eca9c296aac)]
    #[bench::space_run(args = (8usize), setup = setup_rust_fd924eca9c296aac)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_fd924eca9c296aac)]
    #[bench::alternating(args = (10usize), setup = setup_rust_fd924eca9c296aac)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_fd924eca9c296aac)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_fd924eca9c296aac)]
    fn rust_fd924eca9c296aac(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_fd924eca9c296aac"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_fd924eca9c296aac(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FD924ECA9C296AAC,
        GROUP_NAME,
        "count_rust_m_fd924eca9c296aac"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_fd924eca9c296aac)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_fd924eca9c296aac)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_fd924eca9c296aac)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_fd924eca9c296aac)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_fd924eca9c296aac)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_fd924eca9c296aac)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_fd924eca9c296aac)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_fd924eca9c296aac)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_fd924eca9c296aac)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_fd924eca9c296aac)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_fd924eca9c296aac)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_fd924eca9c296aac)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_fd924eca9c296aac)]
    fn reference_fd924eca9c296aac(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_fd924eca9c296aac"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_fcf76df2c77b5785(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_FCF76DF2C77B5785,
        GROUP_NAME,
        "count_rust_i_s_a_b_fcf76df2c77b5785"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_fcf76df2c77b5785)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_fcf76df2c77b5785)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_fcf76df2c77b5785)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_fcf76df2c77b5785)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_fcf76df2c77b5785)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_fcf76df2c77b5785)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_fcf76df2c77b5785)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_fcf76df2c77b5785)]
    #[bench::space_run(args = (8usize), setup = setup_rust_fcf76df2c77b5785)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_fcf76df2c77b5785)]
    #[bench::alternating(args = (10usize), setup = setup_rust_fcf76df2c77b5785)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_fcf76df2c77b5785)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_fcf76df2c77b5785)]
    fn rust_fcf76df2c77b5785(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_fcf76df2c77b5785"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_fcf76df2c77b5785(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FCF76DF2C77B5785,
        GROUP_NAME,
        "count_rust_i_s_a_b_fcf76df2c77b5785"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_fcf76df2c77b5785)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_fcf76df2c77b5785)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_fcf76df2c77b5785)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_fcf76df2c77b5785)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_fcf76df2c77b5785)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_fcf76df2c77b5785)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_fcf76df2c77b5785)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_fcf76df2c77b5785)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_fcf76df2c77b5785)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_fcf76df2c77b5785)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_fcf76df2c77b5785)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_fcf76df2c77b5785)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_fcf76df2c77b5785)]
    fn reference_fcf76df2c77b5785(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_fcf76df2c77b5785"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7aa9ced788f32427(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7AA9CED788F32427,
        GROUP_NAME,
        "count_rust_m_sourcemappingurl_data_appl_7aa9ced788f32427"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7aa9ced788f32427)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7aa9ced788f32427)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7aa9ced788f32427)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7aa9ced788f32427)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7aa9ced788f32427)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7aa9ced788f32427)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7aa9ced788f32427)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7aa9ced788f32427)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7aa9ced788f32427)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7aa9ced788f32427)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7aa9ced788f32427)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7aa9ced788f32427)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7aa9ced788f32427)]
    fn rust_7aa9ced788f32427(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7aa9ced788f32427"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7aa9ced788f32427(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7AA9CED788F32427,
        GROUP_NAME,
        "count_rust_m_sourcemappingurl_data_appl_7aa9ced788f32427"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7aa9ced788f32427)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7aa9ced788f32427)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7aa9ced788f32427)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7aa9ced788f32427)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7aa9ced788f32427)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7aa9ced788f32427)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7aa9ced788f32427)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7aa9ced788f32427)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7aa9ced788f32427)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7aa9ced788f32427)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7aa9ced788f32427)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7aa9ced788f32427)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7aa9ced788f32427)]
    fn reference_7aa9ced788f32427(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7aa9ced788f32427"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a085a60133d87791(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A085A60133D87791,
        GROUP_NAME,
        "count_rust_pattern_a085a60133d87791"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a085a60133d87791)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a085a60133d87791)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a085a60133d87791)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a085a60133d87791)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a085a60133d87791)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a085a60133d87791)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a085a60133d87791)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a085a60133d87791)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a085a60133d87791)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a085a60133d87791)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a085a60133d87791)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a085a60133d87791)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a085a60133d87791)]
    fn rust_a085a60133d87791(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a085a60133d87791"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a085a60133d87791(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A085A60133D87791,
        GROUP_NAME,
        "count_rust_pattern_a085a60133d87791"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a085a60133d87791)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a085a60133d87791)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a085a60133d87791)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a085a60133d87791)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a085a60133d87791)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a085a60133d87791)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a085a60133d87791)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a085a60133d87791)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a085a60133d87791)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a085a60133d87791)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a085a60133d87791)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a085a60133d87791)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a085a60133d87791)]
    fn reference_a085a60133d87791(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a085a60133d87791"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_15317833811866d6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_15317833811866D6,
        GROUP_NAME,
        "count_rust_s_truncate_b_15317833811866d6"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_15317833811866d6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_15317833811866d6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_15317833811866d6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_15317833811866d6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_15317833811866d6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_15317833811866d6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_15317833811866d6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_15317833811866d6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_15317833811866d6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_15317833811866d6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_15317833811866d6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_15317833811866d6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_15317833811866d6)]
    fn rust_15317833811866d6(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_15317833811866d6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_15317833811866d6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_15317833811866D6,
        GROUP_NAME,
        "count_rust_s_truncate_b_15317833811866d6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_15317833811866d6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_15317833811866d6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_15317833811866d6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_15317833811866d6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_15317833811866d6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_15317833811866d6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_15317833811866d6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_15317833811866d6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_15317833811866d6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_15317833811866d6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_15317833811866d6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_15317833811866d6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_15317833811866d6)]
    fn reference_15317833811866d6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_15317833811866d6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b9ef9fcf80b95b0f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_B9EF9FCF80B95B0F, GROUP_NAME, "count_rust_a_z_b9ef9fcf80b95b0f")]
    #[bench::empty(args = (0usize), setup = setup_rust_b9ef9fcf80b95b0f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b9ef9fcf80b95b0f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b9ef9fcf80b95b0f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b9ef9fcf80b95b0f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b9ef9fcf80b95b0f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b9ef9fcf80b95b0f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b9ef9fcf80b95b0f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b9ef9fcf80b95b0f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b9ef9fcf80b95b0f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b9ef9fcf80b95b0f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b9ef9fcf80b95b0f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b9ef9fcf80b95b0f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b9ef9fcf80b95b0f)]
    fn rust_b9ef9fcf80b95b0f(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b9ef9fcf80b95b0f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b9ef9fcf80b95b0f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B9EF9FCF80B95B0F,
        GROUP_NAME,
        "count_rust_a_z_b9ef9fcf80b95b0f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b9ef9fcf80b95b0f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b9ef9fcf80b95b0f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b9ef9fcf80b95b0f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b9ef9fcf80b95b0f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b9ef9fcf80b95b0f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b9ef9fcf80b95b0f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b9ef9fcf80b95b0f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b9ef9fcf80b95b0f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b9ef9fcf80b95b0f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b9ef9fcf80b95b0f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b9ef9fcf80b95b0f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b9ef9fcf80b95b0f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b9ef9fcf80b95b0f)]
    fn reference_b9ef9fcf80b95b0f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b9ef9fcf80b95b0f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_39567f6335f6840d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_39567F6335F6840D,
        GROUP_NAME,
        "count_rust_apis_datasource_grafana_app_39567f6335f6840d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_39567f6335f6840d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_39567f6335f6840d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_39567f6335f6840d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_39567f6335f6840d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_39567f6335f6840d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_39567f6335f6840d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_39567f6335f6840d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_39567f6335f6840d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_39567f6335f6840d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_39567f6335f6840d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_39567f6335f6840d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_39567f6335f6840d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_39567f6335f6840d)]
    fn rust_39567f6335f6840d(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_39567f6335f6840d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_39567f6335f6840d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_39567F6335F6840D,
        GROUP_NAME,
        "count_rust_apis_datasource_grafana_app_39567f6335f6840d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_39567f6335f6840d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_39567f6335f6840d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_39567f6335f6840d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_39567f6335f6840d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_39567f6335f6840d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_39567f6335f6840d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_39567f6335f6840d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_39567f6335f6840d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_39567f6335f6840d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_39567f6335f6840d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_39567f6335f6840d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_39567f6335f6840d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_39567f6335f6840d)]
    fn reference_39567f6335f6840d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_39567f6335f6840d"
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
                criterion::BenchmarkId::new(RUST_FD924ECA9C296AAC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_fd924eca9c296aac(regime);
                    bencher.iter(|| rust_fd924eca9c296aac(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FD924ECA9C296AAC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_fd924eca9c296aac(regime);
                    bencher.iter(|| reference_fd924eca9c296aac(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FCF76DF2C77B5785.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_fcf76df2c77b5785(regime);
                    bencher.iter(|| rust_fcf76df2c77b5785(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FCF76DF2C77B5785.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_fcf76df2c77b5785(regime);
                    bencher.iter(|| reference_fcf76df2c77b5785(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7AA9CED788F32427.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7aa9ced788f32427(regime);
                    bencher.iter(|| rust_7aa9ced788f32427(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7AA9CED788F32427.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7aa9ced788f32427(regime);
                    bencher.iter(|| reference_7aa9ced788f32427(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A085A60133D87791.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a085a60133d87791(regime);
                    bencher.iter(|| rust_a085a60133d87791(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A085A60133D87791.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a085a60133d87791(regime);
                    bencher.iter(|| reference_a085a60133d87791(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_15317833811866D6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_15317833811866d6(regime);
                    bencher.iter(|| rust_15317833811866d6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_15317833811866D6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_15317833811866d6(regime);
                    bencher.iter(|| reference_15317833811866d6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B9EF9FCF80B95B0F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b9ef9fcf80b95b0f(regime);
                    bencher.iter(|| rust_b9ef9fcf80b95b0f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B9EF9FCF80B95B0F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b9ef9fcf80b95b0f(regime);
                    bencher.iter(|| reference_b9ef9fcf80b95b0f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_39567F6335F6840D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_39567f6335f6840d(regime);
                    bencher.iter(|| rust_39567f6335f6840d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_39567F6335F6840D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_39567f6335f6840d(regime);
                    bencher.iter(|| reference_39567f6335f6840d(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [RUST_FD924ECA9C296AAC , REFERENCE_FD924ECA9C296AAC , RUST_FCF76DF2C77B5785 , REFERENCE_FCF76DF2C77B5785 , RUST_7AA9CED788F32427 , REFERENCE_7AA9CED788F32427 , RUST_A085A60133D87791 , REFERENCE_A085A60133D87791 , RUST_15317833811866D6 , REFERENCE_15317833811866D6 , RUST_B9EF9FCF80B95B0F , REFERENCE_B9EF9FCF80B95B0F , RUST_39567F6335F6840D , REFERENCE_39567F6335F6840D] , } , } ,);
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
