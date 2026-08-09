//! Count workloads for related go expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_go_repeat_ascii_003";
regexity::regex!(Native0, "[A-Za-z0-9+/=_-]{32,}", dialect = Go);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "[A-Za-z0-9+/=_-]{32,}", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(Native1, "[-_.]+", dialect = Go);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "[-_.]+", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(Native2, "[A-Za-z0-9_]{3,}", dialect = Go);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, "[A-Za-z0-9_]{3,}", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(Native3, "\\.{2,}", dialect = Go);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Rust3, "\\.{2,}", dialect = Rust);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(Native4, "/{2,}", dialect = Go);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Rust4, "/{2,}", dialect = Rust);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(Native5, "[.]{2,}", dialect = Go);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Rust5, "[.]{2,}", dialect = Rust);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(Native6, "[\\n]+", dialect = Go);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Rust6, "[\\n]+", dialect = Rust);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(Native7, "[#]+", dialect = Go);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Rust7, "[#]+", dialect = Rust);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(Native8, "[0-9a-zA-Z]{16}", dialect = Go);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Rust8, "[0-9a-zA-Z]{16}", dialect = Rust);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
static ENTRIES: [support::Entry; 9usize] = [
    support::Entry {
        local: 0usize,
        index: 16111usize,
        id: "b0665c45a5dadc0b",
        pattern: "[A-Za-z0-9+/=_-]{32,}",
        engine: "Go regexp (RE2)",
        url: "https://github.com/kdlbs/kandev/blob/4d8763e4de852701f22345c7ac115ffdfac30664/apps/backend/internal/agent/runtime/routingerr/sanitize.go#L35",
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
        index: 5442usize,
        id: "b494410e2a7adcf4",
        pattern: "[-_.]+",
        engine: "Go regexp (RE2)",
        url: "https://github.com/aquasecurity/trivy/blob/dc3c56eed58ab21c7e08d26757c517bc946a86c5/pkg/dependency/parser/python/python.go",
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
        index: 16170usize,
        id: "bc220a35c7378949",
        pattern: "[A-Za-z0-9_]{3,}",
        engine: "Go regexp (RE2)",
        url: "https://github.com/hgmGoLib/hgmLibre2/blob/908be159c37a416ae7cf27ff0b7a4bd6e4241bbd/batch_match_test.go#L62",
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
        index: 6796usize,
        id: "3c573a4b521ed6bd",
        pattern: "\\.{2,}",
        engine: "Go regexp (RE2)",
        url: "https://github.com/cli/cli/blob/cc831722b71c3fc1603e6473bd1d9da27c0605e5/pkg/cmd/release/upload/upload.go",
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
        index: 3678usize,
        id: "402fd76c397e95b4",
        pattern: "/{2,}",
        engine: "Go regexp (RE2)",
        url: "https://github.com/rclone/rclone/blob/8869a848f2290681a44f681ce57e3754876a4a8f/fs/filter/glob.go",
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
        index: 5461usize,
        id: "b211c9ec337072b1",
        pattern: "[.]{2,}",
        engine: "Go regexp (RE2)",
        url: "https://github.com/go-gitea/gitea/blob/90c43e8e782e303aff163d35b3f54522292b8258/models/repo/repo.go",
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
        index: 5690usize,
        id: "e463bc0be1adec60",
        pattern: "[\\n]+",
        engine: "Go regexp (RE2)",
        url: "https://github.com/kubernetes/kubernetes/blob/fbb9a10c7a0469a6f076873289e18bd680402c80/staging/src/k8s.io/apiextensions-apiserver/pkg/apiserver/schema/cel/validation.go",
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
        index: 5346usize,
        id: "f6b033662d9ee1fb",
        pattern: "[#]+",
        engine: "Go regexp (RE2)",
        url: "https://github.com/rclone/rclone/blob/8869a848f2290681a44f681ce57e3754876a4a8f/backend/chunker/chunker.go",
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
    support::Entry {
        local: 8usize,
        index: 5517usize,
        id: "5b9566a1f85871f2",
        pattern: "[0-9a-zA-Z]{16}",
        engine: "Go regexp (RE2)",
        url: "https://github.com/argoproj/argo-cd/blob/1214aeda6bb23a02bf91427c587112899f3a73ea/util/git/client.go",
        dialect: "go",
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
    fn setup_rust_b0665c45a5dadc0b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B0665C45A5DADC0B,
        GROUP_NAME,
        "count_rust_a_za_z0_9_b0665c45a5dadc0b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b0665c45a5dadc0b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b0665c45a5dadc0b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b0665c45a5dadc0b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b0665c45a5dadc0b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b0665c45a5dadc0b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b0665c45a5dadc0b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b0665c45a5dadc0b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b0665c45a5dadc0b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b0665c45a5dadc0b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b0665c45a5dadc0b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b0665c45a5dadc0b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b0665c45a5dadc0b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b0665c45a5dadc0b)]
    fn rust_b0665c45a5dadc0b(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b0665c45a5dadc0b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b0665c45a5dadc0b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B0665C45A5DADC0B,
        GROUP_NAME,
        "count_rust_a_za_z0_9_b0665c45a5dadc0b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b0665c45a5dadc0b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b0665c45a5dadc0b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b0665c45a5dadc0b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b0665c45a5dadc0b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b0665c45a5dadc0b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b0665c45a5dadc0b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b0665c45a5dadc0b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b0665c45a5dadc0b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b0665c45a5dadc0b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b0665c45a5dadc0b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b0665c45a5dadc0b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b0665c45a5dadc0b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b0665c45a5dadc0b)]
    fn reference_b0665c45a5dadc0b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b0665c45a5dadc0b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b494410e2a7adcf4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B494410E2A7ADCF4,
        GROUP_NAME,
        "count_rust_pattern_b494410e2a7adcf4"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b494410e2a7adcf4)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b494410e2a7adcf4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b494410e2a7adcf4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b494410e2a7adcf4)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b494410e2a7adcf4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b494410e2a7adcf4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b494410e2a7adcf4)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b494410e2a7adcf4)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b494410e2a7adcf4)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b494410e2a7adcf4)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b494410e2a7adcf4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b494410e2a7adcf4)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b494410e2a7adcf4)]
    fn rust_b494410e2a7adcf4(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b494410e2a7adcf4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b494410e2a7adcf4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B494410E2A7ADCF4,
        GROUP_NAME,
        "count_rust_pattern_b494410e2a7adcf4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b494410e2a7adcf4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b494410e2a7adcf4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b494410e2a7adcf4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b494410e2a7adcf4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b494410e2a7adcf4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b494410e2a7adcf4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b494410e2a7adcf4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b494410e2a7adcf4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b494410e2a7adcf4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b494410e2a7adcf4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b494410e2a7adcf4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b494410e2a7adcf4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b494410e2a7adcf4)]
    fn reference_b494410e2a7adcf4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b494410e2a7adcf4"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_bc220a35c7378949(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_BC220A35C7378949,
        GROUP_NAME,
        "count_rust_a_za_z0_9_bc220a35c7378949"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_bc220a35c7378949)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_bc220a35c7378949)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_bc220a35c7378949)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_bc220a35c7378949)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_bc220a35c7378949)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_bc220a35c7378949)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_bc220a35c7378949)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_bc220a35c7378949)]
    #[bench::space_run(args = (8usize), setup = setup_rust_bc220a35c7378949)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_bc220a35c7378949)]
    #[bench::alternating(args = (10usize), setup = setup_rust_bc220a35c7378949)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_bc220a35c7378949)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_bc220a35c7378949)]
    fn rust_bc220a35c7378949(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_bc220a35c7378949"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_bc220a35c7378949(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BC220A35C7378949,
        GROUP_NAME,
        "count_rust_a_za_z0_9_bc220a35c7378949"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_bc220a35c7378949)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_bc220a35c7378949)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_bc220a35c7378949)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_bc220a35c7378949)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_bc220a35c7378949)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_bc220a35c7378949)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_bc220a35c7378949)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_bc220a35c7378949)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_bc220a35c7378949)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_bc220a35c7378949)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_bc220a35c7378949)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_bc220a35c7378949)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_bc220a35c7378949)]
    fn reference_bc220a35c7378949(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_bc220a35c7378949"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3c573a4b521ed6bd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_3C573A4B521ED6BD, GROUP_NAME, "count_rust_2_3c573a4b521ed6bd")]
    #[bench::empty(args = (0usize), setup = setup_rust_3c573a4b521ed6bd)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3c573a4b521ed6bd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3c573a4b521ed6bd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3c573a4b521ed6bd)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3c573a4b521ed6bd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3c573a4b521ed6bd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3c573a4b521ed6bd)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3c573a4b521ed6bd)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3c573a4b521ed6bd)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3c573a4b521ed6bd)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3c573a4b521ed6bd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3c573a4b521ed6bd)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3c573a4b521ed6bd)]
    fn rust_3c573a4b521ed6bd(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3c573a4b521ed6bd"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3c573a4b521ed6bd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3C573A4B521ED6BD,
        GROUP_NAME,
        "count_rust_2_3c573a4b521ed6bd"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3c573a4b521ed6bd)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3c573a4b521ed6bd)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3c573a4b521ed6bd)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3c573a4b521ed6bd)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3c573a4b521ed6bd)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3c573a4b521ed6bd)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3c573a4b521ed6bd)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3c573a4b521ed6bd)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3c573a4b521ed6bd)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3c573a4b521ed6bd)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3c573a4b521ed6bd)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3c573a4b521ed6bd)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3c573a4b521ed6bd)]
    fn reference_3c573a4b521ed6bd(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3c573a4b521ed6bd"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_402fd76c397e95b4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_402FD76C397E95B4, GROUP_NAME, "count_rust_2_402fd76c397e95b4")]
    #[bench::empty(args = (0usize), setup = setup_rust_402fd76c397e95b4)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_402fd76c397e95b4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_402fd76c397e95b4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_402fd76c397e95b4)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_402fd76c397e95b4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_402fd76c397e95b4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_402fd76c397e95b4)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_402fd76c397e95b4)]
    #[bench::space_run(args = (8usize), setup = setup_rust_402fd76c397e95b4)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_402fd76c397e95b4)]
    #[bench::alternating(args = (10usize), setup = setup_rust_402fd76c397e95b4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_402fd76c397e95b4)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_402fd76c397e95b4)]
    fn rust_402fd76c397e95b4(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_402fd76c397e95b4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_402fd76c397e95b4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_402FD76C397E95B4,
        GROUP_NAME,
        "count_rust_2_402fd76c397e95b4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_402fd76c397e95b4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_402fd76c397e95b4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_402fd76c397e95b4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_402fd76c397e95b4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_402fd76c397e95b4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_402fd76c397e95b4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_402fd76c397e95b4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_402fd76c397e95b4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_402fd76c397e95b4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_402fd76c397e95b4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_402fd76c397e95b4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_402fd76c397e95b4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_402fd76c397e95b4)]
    fn reference_402fd76c397e95b4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_402fd76c397e95b4"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b211c9ec337072b1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_B211C9EC337072B1, GROUP_NAME, "count_rust_2_b211c9ec337072b1")]
    #[bench::empty(args = (0usize), setup = setup_rust_b211c9ec337072b1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b211c9ec337072b1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b211c9ec337072b1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b211c9ec337072b1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b211c9ec337072b1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b211c9ec337072b1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b211c9ec337072b1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b211c9ec337072b1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b211c9ec337072b1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b211c9ec337072b1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b211c9ec337072b1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b211c9ec337072b1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b211c9ec337072b1)]
    fn rust_b211c9ec337072b1(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b211c9ec337072b1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b211c9ec337072b1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B211C9EC337072B1,
        GROUP_NAME,
        "count_rust_2_b211c9ec337072b1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b211c9ec337072b1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b211c9ec337072b1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b211c9ec337072b1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b211c9ec337072b1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b211c9ec337072b1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b211c9ec337072b1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b211c9ec337072b1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b211c9ec337072b1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b211c9ec337072b1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b211c9ec337072b1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b211c9ec337072b1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b211c9ec337072b1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b211c9ec337072b1)]
    fn reference_b211c9ec337072b1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b211c9ec337072b1"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e463bc0be1adec60(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_E463BC0BE1ADEC60, GROUP_NAME, "count_rust_n_e463bc0be1adec60")]
    #[bench::empty(args = (0usize), setup = setup_rust_e463bc0be1adec60)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e463bc0be1adec60)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e463bc0be1adec60)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e463bc0be1adec60)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e463bc0be1adec60)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e463bc0be1adec60)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e463bc0be1adec60)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e463bc0be1adec60)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e463bc0be1adec60)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e463bc0be1adec60)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e463bc0be1adec60)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e463bc0be1adec60)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e463bc0be1adec60)]
    fn rust_e463bc0be1adec60(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e463bc0be1adec60"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e463bc0be1adec60(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E463BC0BE1ADEC60,
        GROUP_NAME,
        "count_rust_n_e463bc0be1adec60"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e463bc0be1adec60)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e463bc0be1adec60)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e463bc0be1adec60)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e463bc0be1adec60)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e463bc0be1adec60)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e463bc0be1adec60)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e463bc0be1adec60)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e463bc0be1adec60)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e463bc0be1adec60)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e463bc0be1adec60)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e463bc0be1adec60)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e463bc0be1adec60)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e463bc0be1adec60)]
    fn reference_e463bc0be1adec60(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e463bc0be1adec60"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f6b033662d9ee1fb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F6B033662D9EE1FB,
        GROUP_NAME,
        "count_rust_pattern_f6b033662d9ee1fb"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f6b033662d9ee1fb)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f6b033662d9ee1fb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f6b033662d9ee1fb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f6b033662d9ee1fb)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f6b033662d9ee1fb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f6b033662d9ee1fb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f6b033662d9ee1fb)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f6b033662d9ee1fb)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f6b033662d9ee1fb)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f6b033662d9ee1fb)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f6b033662d9ee1fb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f6b033662d9ee1fb)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f6b033662d9ee1fb)]
    fn rust_f6b033662d9ee1fb(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f6b033662d9ee1fb"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f6b033662d9ee1fb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F6B033662D9EE1FB,
        GROUP_NAME,
        "count_rust_pattern_f6b033662d9ee1fb"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f6b033662d9ee1fb)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f6b033662d9ee1fb)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f6b033662d9ee1fb)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f6b033662d9ee1fb)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f6b033662d9ee1fb)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f6b033662d9ee1fb)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f6b033662d9ee1fb)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f6b033662d9ee1fb)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f6b033662d9ee1fb)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f6b033662d9ee1fb)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f6b033662d9ee1fb)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f6b033662d9ee1fb)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f6b033662d9ee1fb)]
    fn reference_f6b033662d9ee1fb(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f6b033662d9ee1fb"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5b9566a1f85871f2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5B9566A1F85871F2,
        GROUP_NAME,
        "count_rust_0_9a_za_z_5b9566a1f85871f2"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5b9566a1f85871f2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5b9566a1f85871f2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5b9566a1f85871f2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5b9566a1f85871f2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5b9566a1f85871f2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5b9566a1f85871f2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5b9566a1f85871f2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5b9566a1f85871f2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5b9566a1f85871f2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5b9566a1f85871f2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5b9566a1f85871f2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5b9566a1f85871f2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5b9566a1f85871f2)]
    fn rust_5b9566a1f85871f2(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5b9566a1f85871f2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5b9566a1f85871f2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5B9566A1F85871F2,
        GROUP_NAME,
        "count_rust_0_9a_za_z_5b9566a1f85871f2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5b9566a1f85871f2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5b9566a1f85871f2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5b9566a1f85871f2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5b9566a1f85871f2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5b9566a1f85871f2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5b9566a1f85871f2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5b9566a1f85871f2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5b9566a1f85871f2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5b9566a1f85871f2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5b9566a1f85871f2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5b9566a1f85871f2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5b9566a1f85871f2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5b9566a1f85871f2)]
    fn reference_5b9566a1f85871f2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5b9566a1f85871f2"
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
                criterion::BenchmarkId::new(RUST_B0665C45A5DADC0B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b0665c45a5dadc0b(regime);
                    bencher.iter(|| rust_b0665c45a5dadc0b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B0665C45A5DADC0B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b0665c45a5dadc0b(regime);
                    bencher.iter(|| reference_b0665c45a5dadc0b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B494410E2A7ADCF4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b494410e2a7adcf4(regime);
                    bencher.iter(|| rust_b494410e2a7adcf4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B494410E2A7ADCF4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b494410e2a7adcf4(regime);
                    bencher.iter(|| reference_b494410e2a7adcf4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BC220A35C7378949.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_bc220a35c7378949(regime);
                    bencher.iter(|| rust_bc220a35c7378949(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BC220A35C7378949.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_bc220a35c7378949(regime);
                    bencher.iter(|| reference_bc220a35c7378949(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3C573A4B521ED6BD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3c573a4b521ed6bd(regime);
                    bencher.iter(|| rust_3c573a4b521ed6bd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3C573A4B521ED6BD.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3c573a4b521ed6bd(regime);
                    bencher.iter(|| reference_3c573a4b521ed6bd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_402FD76C397E95B4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_402fd76c397e95b4(regime);
                    bencher.iter(|| rust_402fd76c397e95b4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_402FD76C397E95B4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_402fd76c397e95b4(regime);
                    bencher.iter(|| reference_402fd76c397e95b4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B211C9EC337072B1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b211c9ec337072b1(regime);
                    bencher.iter(|| rust_b211c9ec337072b1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B211C9EC337072B1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b211c9ec337072b1(regime);
                    bencher.iter(|| reference_b211c9ec337072b1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E463BC0BE1ADEC60.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e463bc0be1adec60(regime);
                    bencher.iter(|| rust_e463bc0be1adec60(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E463BC0BE1ADEC60.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e463bc0be1adec60(regime);
                    bencher.iter(|| reference_e463bc0be1adec60(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F6B033662D9EE1FB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f6b033662d9ee1fb(regime);
                    bencher.iter(|| rust_f6b033662d9ee1fb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F6B033662D9EE1FB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f6b033662d9ee1fb(regime);
                    bencher.iter(|| reference_f6b033662d9ee1fb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5B9566A1F85871F2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5b9566a1f85871f2(regime);
                    bencher.iter(|| rust_5b9566a1f85871f2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5B9566A1F85871F2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5b9566a1f85871f2(regime);
                    bencher.iter(|| reference_5b9566a1f85871f2(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [RUST_B0665C45A5DADC0B , REFERENCE_B0665C45A5DADC0B , RUST_B494410E2A7ADCF4 , REFERENCE_B494410E2A7ADCF4 , RUST_BC220A35C7378949 , REFERENCE_BC220A35C7378949 , RUST_3C573A4B521ED6BD , REFERENCE_3C573A4B521ED6BD , RUST_402FD76C397E95B4 , REFERENCE_402FD76C397E95B4 , RUST_B211C9EC337072B1 , REFERENCE_B211C9EC337072B1 , RUST_E463BC0BE1ADEC60 , REFERENCE_E463BC0BE1ADEC60 , RUST_F6B033662D9EE1FB , REFERENCE_F6B033662D9EE1FB , RUST_5B9566A1F85871F2 , REFERENCE_5B9566A1F85871F2] , } , } ,);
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
