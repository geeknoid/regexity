//! Count workloads for related java expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_java_class_ascii_anchored_000";
regexity::regex!(Native0, "^[vV]", dialect = Java);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "^[vV]", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(Native1, "\\A[A-Z]:", dialect = Java);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "\\A[A-Z]:", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(Native2, "^<![A-Z]", dialect = Java);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, "^<![A-Z]", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(Native3, "^\\{[0-9]", dialect = Java);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Rust3, "^\\{[0-9]", dialect = Rust);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(Native4, "[0-9]}$", dialect = Java);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Rust4, "[0-9]}$", dialect = Rust);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
static ENTRIES: [support::Entry; 5usize] = [
    support::Entry {
        local: 0usize,
        index: 11683usize,
        id: "dc240e03901ed5c5",
        pattern: "^[vV]",
        engine: "Java Pattern",
        url: "https://github.com/apache/cassandra/blob/d02415d0bd9fc520fa1ec17e1c07a6c18f8e1938/src/java/org/apache/cassandra/config/GuardrailsOptions.java",
        dialect: "java",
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
        index: 7107usize,
        id: "3b0c4d42c7ddab1e",
        pattern: "\\A[A-Z]:",
        engine: "Java Pattern",
        url: "https://github.com/checkstyle/checkstyle/blob/d749cdc9b1f79c044b70a5f2d27d36fe5f4e27fd/src/main/java/com/puppycrawl/tools/checkstyle/SarifLogger.java",
        dialect: "java",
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
        index: 10557usize,
        id: "b115dd19c4cf721c",
        pattern: "^<![A-Z]",
        engine: "Java Pattern",
        url: "https://github.com/openjdk/jdk/blob/f40a2c3625484087cfdb41d34b360414ccf0ebd0/src/jdk.internal.md/share/classes/jdk/internal/org/commonmark/internal/HtmlBlockParser.java",
        dialect: "java",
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
        index: 12323usize,
        id: "bbdebb87b23b0898",
        pattern: "^\\{[0-9]",
        engine: "Java Pattern",
        url: "https://github.com/keycloak/keycloak/blob/7ae0b919b7e59311eecea5be68d3f8d18a68e251/misc/theme-verifier/src/main/java/org/keycloak/themeverifier/VerifyMessageProperties.java",
        dialect: "java",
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
        index: 5498usize,
        id: "ffae63049a99cfee",
        pattern: "[0-9]}$",
        engine: "Java Pattern",
        url: "https://github.com/keycloak/keycloak/blob/7ae0b919b7e59311eecea5be68d3f8d18a68e251/misc/theme-verifier/src/main/java/org/keycloak/themeverifier/VerifyMessageProperties.java",
        dialect: "java",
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
];
mod measurements {
    use super::*;
    fn setup_rust_dc240e03901ed5c5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_DC240E03901ED5C5, GROUP_NAME, "count_rust_vv_dc240e03901ed5c5")]
    #[bench::empty(args = (0usize), setup = setup_rust_dc240e03901ed5c5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_dc240e03901ed5c5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_dc240e03901ed5c5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_dc240e03901ed5c5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_dc240e03901ed5c5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_dc240e03901ed5c5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_dc240e03901ed5c5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_dc240e03901ed5c5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_dc240e03901ed5c5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_dc240e03901ed5c5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_dc240e03901ed5c5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_dc240e03901ed5c5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_dc240e03901ed5c5)]
    fn rust_dc240e03901ed5c5(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_dc240e03901ed5c5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_dc240e03901ed5c5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DC240E03901ED5C5,
        GROUP_NAME,
        "count_rust_vv_dc240e03901ed5c5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_dc240e03901ed5c5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_dc240e03901ed5c5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_dc240e03901ed5c5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_dc240e03901ed5c5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_dc240e03901ed5c5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_dc240e03901ed5c5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_dc240e03901ed5c5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_dc240e03901ed5c5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_dc240e03901ed5c5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_dc240e03901ed5c5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_dc240e03901ed5c5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_dc240e03901ed5c5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_dc240e03901ed5c5)]
    fn reference_dc240e03901ed5c5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_dc240e03901ed5c5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3b0c4d42c7ddab1e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_3B0C4D42C7DDAB1E, GROUP_NAME, "count_rust_a_a_z_3b0c4d42c7ddab1e")]
    #[bench::empty(args = (0usize), setup = setup_rust_3b0c4d42c7ddab1e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3b0c4d42c7ddab1e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3b0c4d42c7ddab1e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3b0c4d42c7ddab1e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3b0c4d42c7ddab1e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3b0c4d42c7ddab1e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3b0c4d42c7ddab1e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3b0c4d42c7ddab1e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3b0c4d42c7ddab1e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3b0c4d42c7ddab1e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3b0c4d42c7ddab1e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3b0c4d42c7ddab1e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3b0c4d42c7ddab1e)]
    fn rust_3b0c4d42c7ddab1e(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3b0c4d42c7ddab1e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3b0c4d42c7ddab1e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3B0C4D42C7DDAB1E,
        GROUP_NAME,
        "count_rust_a_a_z_3b0c4d42c7ddab1e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3b0c4d42c7ddab1e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3b0c4d42c7ddab1e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3b0c4d42c7ddab1e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3b0c4d42c7ddab1e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3b0c4d42c7ddab1e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3b0c4d42c7ddab1e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3b0c4d42c7ddab1e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3b0c4d42c7ddab1e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3b0c4d42c7ddab1e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3b0c4d42c7ddab1e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3b0c4d42c7ddab1e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3b0c4d42c7ddab1e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3b0c4d42c7ddab1e)]
    fn reference_3b0c4d42c7ddab1e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3b0c4d42c7ddab1e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b115dd19c4cf721c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_B115DD19C4CF721C, GROUP_NAME, "count_rust_a_z_b115dd19c4cf721c")]
    #[bench::empty(args = (0usize), setup = setup_rust_b115dd19c4cf721c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b115dd19c4cf721c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b115dd19c4cf721c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b115dd19c4cf721c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b115dd19c4cf721c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b115dd19c4cf721c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b115dd19c4cf721c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b115dd19c4cf721c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b115dd19c4cf721c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b115dd19c4cf721c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b115dd19c4cf721c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b115dd19c4cf721c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b115dd19c4cf721c)]
    fn rust_b115dd19c4cf721c(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b115dd19c4cf721c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b115dd19c4cf721c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B115DD19C4CF721C,
        GROUP_NAME,
        "count_rust_a_z_b115dd19c4cf721c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b115dd19c4cf721c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b115dd19c4cf721c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b115dd19c4cf721c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b115dd19c4cf721c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b115dd19c4cf721c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b115dd19c4cf721c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b115dd19c4cf721c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b115dd19c4cf721c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b115dd19c4cf721c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b115dd19c4cf721c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b115dd19c4cf721c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b115dd19c4cf721c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b115dd19c4cf721c)]
    fn reference_b115dd19c4cf721c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b115dd19c4cf721c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_bbdebb87b23b0898(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_BBDEBB87B23B0898, GROUP_NAME, "count_rust_0_9_bbdebb87b23b0898")]
    #[bench::empty(args = (0usize), setup = setup_rust_bbdebb87b23b0898)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_bbdebb87b23b0898)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_bbdebb87b23b0898)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_bbdebb87b23b0898)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_bbdebb87b23b0898)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_bbdebb87b23b0898)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_bbdebb87b23b0898)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_bbdebb87b23b0898)]
    #[bench::space_run(args = (8usize), setup = setup_rust_bbdebb87b23b0898)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_bbdebb87b23b0898)]
    #[bench::alternating(args = (10usize), setup = setup_rust_bbdebb87b23b0898)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_bbdebb87b23b0898)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_bbdebb87b23b0898)]
    fn rust_bbdebb87b23b0898(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_bbdebb87b23b0898"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_bbdebb87b23b0898(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BBDEBB87B23B0898,
        GROUP_NAME,
        "count_rust_0_9_bbdebb87b23b0898"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_bbdebb87b23b0898)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_bbdebb87b23b0898)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_bbdebb87b23b0898)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_bbdebb87b23b0898)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_bbdebb87b23b0898)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_bbdebb87b23b0898)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_bbdebb87b23b0898)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_bbdebb87b23b0898)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_bbdebb87b23b0898)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_bbdebb87b23b0898)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_bbdebb87b23b0898)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_bbdebb87b23b0898)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_bbdebb87b23b0898)]
    fn reference_bbdebb87b23b0898(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_bbdebb87b23b0898"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ffae63049a99cfee(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_FFAE63049A99CFEE, GROUP_NAME, "count_java_0_9_ffae63049a99cfee")]
    #[bench::empty(args = (0usize), setup = setup_native_ffae63049a99cfee)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ffae63049a99cfee)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ffae63049a99cfee)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ffae63049a99cfee)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ffae63049a99cfee)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ffae63049a99cfee)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ffae63049a99cfee)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ffae63049a99cfee)]
    #[bench::space_run(args = (8usize), setup = setup_native_ffae63049a99cfee)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ffae63049a99cfee)]
    #[bench::alternating(args = (10usize), setup = setup_native_ffae63049a99cfee)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ffae63049a99cfee)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ffae63049a99cfee)]
    fn native_ffae63049a99cfee(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ffae63049a99cfee"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ffae63049a99cfee(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_FFAE63049A99CFEE, GROUP_NAME, "count_rust_0_9_ffae63049a99cfee")]
    #[bench::empty(args = (0usize), setup = setup_rust_ffae63049a99cfee)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ffae63049a99cfee)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ffae63049a99cfee)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ffae63049a99cfee)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ffae63049a99cfee)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ffae63049a99cfee)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ffae63049a99cfee)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ffae63049a99cfee)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ffae63049a99cfee)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ffae63049a99cfee)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ffae63049a99cfee)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ffae63049a99cfee)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ffae63049a99cfee)]
    fn rust_ffae63049a99cfee(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ffae63049a99cfee"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ffae63049a99cfee(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FFAE63049A99CFEE,
        GROUP_NAME,
        "count_rust_0_9_ffae63049a99cfee"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ffae63049a99cfee)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ffae63049a99cfee)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ffae63049a99cfee)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ffae63049a99cfee)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ffae63049a99cfee)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ffae63049a99cfee)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ffae63049a99cfee)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ffae63049a99cfee)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ffae63049a99cfee)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ffae63049a99cfee)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ffae63049a99cfee)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ffae63049a99cfee)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ffae63049a99cfee)]
    fn reference_ffae63049a99cfee(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ffae63049a99cfee"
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
                criterion::BenchmarkId::new(RUST_DC240E03901ED5C5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_dc240e03901ed5c5(regime);
                    bencher.iter(|| rust_dc240e03901ed5c5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DC240E03901ED5C5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_dc240e03901ed5c5(regime);
                    bencher.iter(|| reference_dc240e03901ed5c5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3B0C4D42C7DDAB1E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3b0c4d42c7ddab1e(regime);
                    bencher.iter(|| rust_3b0c4d42c7ddab1e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3B0C4D42C7DDAB1E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3b0c4d42c7ddab1e(regime);
                    bencher.iter(|| reference_3b0c4d42c7ddab1e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B115DD19C4CF721C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b115dd19c4cf721c(regime);
                    bencher.iter(|| rust_b115dd19c4cf721c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B115DD19C4CF721C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b115dd19c4cf721c(regime);
                    bencher.iter(|| reference_b115dd19c4cf721c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BBDEBB87B23B0898.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_bbdebb87b23b0898(regime);
                    bencher.iter(|| rust_bbdebb87b23b0898(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BBDEBB87B23B0898.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_bbdebb87b23b0898(regime);
                    bencher.iter(|| reference_bbdebb87b23b0898(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_FFAE63049A99CFEE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ffae63049a99cfee(regime);
                    bencher.iter(|| native_ffae63049a99cfee(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FFAE63049A99CFEE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ffae63049a99cfee(regime);
                    bencher.iter(|| rust_ffae63049a99cfee(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FFAE63049A99CFEE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ffae63049a99cfee(regime);
                    bencher.iter(|| reference_ffae63049a99cfee(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [RUST_DC240E03901ED5C5 , REFERENCE_DC240E03901ED5C5 , RUST_3B0C4D42C7DDAB1E , REFERENCE_3B0C4D42C7DDAB1E , RUST_B115DD19C4CF721C , REFERENCE_B115DD19C4CF721C , RUST_BBDEBB87B23B0898 , REFERENCE_BBDEBB87B23B0898 , NATIVE_FFAE63049A99CFEE , RUST_FFAE63049A99CFEE , REFERENCE_FFAE63049A99CFEE] , } , } ,);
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
