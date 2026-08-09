//! Count workloads for related go expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_go_class_unicode_anchored_000";
regexity::regex!(Native0, "^(?i)use ", dialect = Go);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "^(?i)use ", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(Native1, "^[^a-zA-Z_]", dialect = Go);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "^[^a-zA-Z_]", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(Native2, "(?i)^<svg", dialect = Go);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, "(?i)^<svg", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(Native3, "^/favicon.ico", dialect = Go);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Rust3, "^/favicon.ico", dialect = Rust);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(Native4, "^/robots.txt$", dialect = Go);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Rust4, "^/robots.txt$", dialect = Rust);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(Native5, "(?i)\\b((REPACK))\\b", dialect = Go);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Rust5, "(?i)\\b((REPACK))\\b", dialect = Rust);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(Native6, "(?i)\\b((WS))\\b", dialect = Go);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Rust6, "(?i)\\b((WS))\\b", dialect = Rust);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(Native7, "(?i)\\bapproaching rate limits\\b", dialect = Go);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Rust7, "(?i)\\bapproaching rate limits\\b", dialect = Rust);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
static ENTRIES: [support::Entry; 8usize] = [
    support::Entry {
        local: 0usize,
        index: 16569usize,
        id: "887cc30aa13681ff",
        pattern: "^(?i)use ",
        engine: "Go regexp (RE2)",
        url: "https://github.com/TencentBlueKing/blueking-dbm/blob/7d0aa32bbc1512879f81e6166edcfcf540495fb7/dbm-services/common/db-event-consumer/pkg/model/mysql_slow_log_extractor.go#L41",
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
        index: 11403usize,
        id: "6f28eaee8ee46aa0",
        pattern: "^[^a-zA-Z_]",
        engine: "Go regexp (RE2)",
        url: "https://github.com/influxdata/telegraf/blob/669082efc21ea7f85d51412370ff64d7b41cc8d4/plugins/outputs/loki/loki.go",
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
        index: 15700usize,
        id: "338c10f2ab4093ca",
        pattern: "(?i)^<svg",
        engine: "Go regexp (RE2)",
        url: "https://github.com/harness/harness/blob/d37bf50c458f12d72d9167024962761052190698/app/api/handler/repo/raw.go#L95",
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
        index: 15639usize,
        id: "46a1a2572c614c11",
        pattern: "^/favicon.ico",
        engine: "Go regexp (RE2)",
        url: "https://github.com/grafana/grafana/blob/5e3a02f81d2aadf4bf24fe49ed97d872556f5bf9/pkg/middleware/request_tracing.go#L51",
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
        index: 15644usize,
        id: "1e6f19734558a4af",
        pattern: "^/robots.txt$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/grafana/grafana/blob/5e3a02f81d2aadf4bf24fe49ed97d872556f5bf9/pkg/middleware/request_tracing.go#L56",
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
        index: 15918usize,
        id: "a37aa53a97b8562c",
        pattern: "(?i)\\b((REPACK))\\b",
        engine: "Go regexp (RE2)",
        url: "https://github.com/Xe/x/blob/f93457850bd91d7c0a47d061363242c82f014758/web/parsetorrentname/patterns.go#L41",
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
        index: 15919usize,
        id: "463513a047c69836",
        pattern: "(?i)\\b((WS))\\b",
        engine: "Go regexp (RE2)",
        url: "https://github.com/Xe/x/blob/f93457850bd91d7c0a47d061363242c82f014758/web/parsetorrentname/patterns.go#L42",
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
        index: 16653usize,
        id: "ed71d5bd0774f980",
        pattern: "(?i)\\bapproaching rate limits\\b",
        engine: "Go regexp (RE2)",
        url: "https://github.com/jim80net/flotilla/blob/0c7c0ae7cbff9ea0cc77092fa28f8356f2269b84/internal/surface/codex.go#L204",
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
    fn setup_rust_887cc30aa13681ff(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_887CC30AA13681FF, GROUP_NAME, "count_rust_i_use_887cc30aa13681ff")]
    #[bench::empty(args = (0usize), setup = setup_rust_887cc30aa13681ff)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_887cc30aa13681ff)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_887cc30aa13681ff)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_887cc30aa13681ff)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_887cc30aa13681ff)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_887cc30aa13681ff)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_887cc30aa13681ff)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_887cc30aa13681ff)]
    #[bench::space_run(args = (8usize), setup = setup_rust_887cc30aa13681ff)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_887cc30aa13681ff)]
    #[bench::alternating(args = (10usize), setup = setup_rust_887cc30aa13681ff)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_887cc30aa13681ff)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_887cc30aa13681ff)]
    fn rust_887cc30aa13681ff(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_887cc30aa13681ff"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_887cc30aa13681ff(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_887CC30AA13681FF,
        GROUP_NAME,
        "count_rust_i_use_887cc30aa13681ff"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_887cc30aa13681ff)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_887cc30aa13681ff)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_887cc30aa13681ff)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_887cc30aa13681ff)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_887cc30aa13681ff)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_887cc30aa13681ff)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_887cc30aa13681ff)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_887cc30aa13681ff)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_887cc30aa13681ff)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_887cc30aa13681ff)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_887cc30aa13681ff)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_887cc30aa13681ff)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_887cc30aa13681ff)]
    fn reference_887cc30aa13681ff(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_887cc30aa13681ff"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6f28eaee8ee46aa0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6F28EAEE8EE46AA0,
        GROUP_NAME,
        "count_rust_a_za_z_6f28eaee8ee46aa0"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6f28eaee8ee46aa0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6f28eaee8ee46aa0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6f28eaee8ee46aa0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6f28eaee8ee46aa0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6f28eaee8ee46aa0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6f28eaee8ee46aa0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6f28eaee8ee46aa0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6f28eaee8ee46aa0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6f28eaee8ee46aa0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6f28eaee8ee46aa0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6f28eaee8ee46aa0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6f28eaee8ee46aa0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6f28eaee8ee46aa0)]
    fn rust_6f28eaee8ee46aa0(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6f28eaee8ee46aa0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6f28eaee8ee46aa0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6F28EAEE8EE46AA0,
        GROUP_NAME,
        "count_rust_a_za_z_6f28eaee8ee46aa0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6f28eaee8ee46aa0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6f28eaee8ee46aa0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6f28eaee8ee46aa0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6f28eaee8ee46aa0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6f28eaee8ee46aa0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6f28eaee8ee46aa0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6f28eaee8ee46aa0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6f28eaee8ee46aa0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6f28eaee8ee46aa0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6f28eaee8ee46aa0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6f28eaee8ee46aa0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6f28eaee8ee46aa0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6f28eaee8ee46aa0)]
    fn reference_6f28eaee8ee46aa0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6f28eaee8ee46aa0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_338c10f2ab4093ca(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_338C10F2AB4093CA, GROUP_NAME, "count_rust_i_svg_338c10f2ab4093ca")]
    #[bench::empty(args = (0usize), setup = setup_rust_338c10f2ab4093ca)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_338c10f2ab4093ca)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_338c10f2ab4093ca)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_338c10f2ab4093ca)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_338c10f2ab4093ca)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_338c10f2ab4093ca)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_338c10f2ab4093ca)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_338c10f2ab4093ca)]
    #[bench::space_run(args = (8usize), setup = setup_rust_338c10f2ab4093ca)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_338c10f2ab4093ca)]
    #[bench::alternating(args = (10usize), setup = setup_rust_338c10f2ab4093ca)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_338c10f2ab4093ca)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_338c10f2ab4093ca)]
    fn rust_338c10f2ab4093ca(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_338c10f2ab4093ca"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_338c10f2ab4093ca(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_338C10F2AB4093CA,
        GROUP_NAME,
        "count_rust_i_svg_338c10f2ab4093ca"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_338c10f2ab4093ca)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_338c10f2ab4093ca)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_338c10f2ab4093ca)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_338c10f2ab4093ca)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_338c10f2ab4093ca)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_338c10f2ab4093ca)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_338c10f2ab4093ca)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_338c10f2ab4093ca)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_338c10f2ab4093ca)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_338c10f2ab4093ca)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_338c10f2ab4093ca)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_338c10f2ab4093ca)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_338c10f2ab4093ca)]
    fn reference_338c10f2ab4093ca(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_338c10f2ab4093ca"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_46a1a2572c614c11(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_46A1A2572C614C11,
        GROUP_NAME,
        "count_rust_favicon_ico_46a1a2572c614c11"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_46a1a2572c614c11)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_46a1a2572c614c11)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_46a1a2572c614c11)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_46a1a2572c614c11)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_46a1a2572c614c11)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_46a1a2572c614c11)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_46a1a2572c614c11)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_46a1a2572c614c11)]
    #[bench::space_run(args = (8usize), setup = setup_rust_46a1a2572c614c11)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_46a1a2572c614c11)]
    #[bench::alternating(args = (10usize), setup = setup_rust_46a1a2572c614c11)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_46a1a2572c614c11)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_46a1a2572c614c11)]
    fn rust_46a1a2572c614c11(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_46a1a2572c614c11"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_46a1a2572c614c11(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_46A1A2572C614C11,
        GROUP_NAME,
        "count_rust_favicon_ico_46a1a2572c614c11"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_46a1a2572c614c11)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_46a1a2572c614c11)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_46a1a2572c614c11)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_46a1a2572c614c11)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_46a1a2572c614c11)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_46a1a2572c614c11)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_46a1a2572c614c11)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_46a1a2572c614c11)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_46a1a2572c614c11)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_46a1a2572c614c11)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_46a1a2572c614c11)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_46a1a2572c614c11)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_46a1a2572c614c11)]
    fn reference_46a1a2572c614c11(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_46a1a2572c614c11"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1e6f19734558a4af(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1E6F19734558A4AF,
        GROUP_NAME,
        "count_rust_robots_txt_1e6f19734558a4af"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1e6f19734558a4af)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1e6f19734558a4af)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1e6f19734558a4af)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1e6f19734558a4af)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1e6f19734558a4af)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1e6f19734558a4af)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1e6f19734558a4af)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1e6f19734558a4af)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1e6f19734558a4af)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1e6f19734558a4af)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1e6f19734558a4af)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1e6f19734558a4af)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1e6f19734558a4af)]
    fn rust_1e6f19734558a4af(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1e6f19734558a4af"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1e6f19734558a4af(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1E6F19734558A4AF,
        GROUP_NAME,
        "count_rust_robots_txt_1e6f19734558a4af"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1e6f19734558a4af)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1e6f19734558a4af)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1e6f19734558a4af)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1e6f19734558a4af)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1e6f19734558a4af)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1e6f19734558a4af)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1e6f19734558a4af)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1e6f19734558a4af)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1e6f19734558a4af)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1e6f19734558a4af)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1e6f19734558a4af)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1e6f19734558a4af)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1e6f19734558a4af)]
    fn reference_1e6f19734558a4af(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1e6f19734558a4af"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a37aa53a97b8562c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A37AA53A97B8562C,
        GROUP_NAME,
        "count_rust_i_b_repack_b_a37aa53a97b8562c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a37aa53a97b8562c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a37aa53a97b8562c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a37aa53a97b8562c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a37aa53a97b8562c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a37aa53a97b8562c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a37aa53a97b8562c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a37aa53a97b8562c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a37aa53a97b8562c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a37aa53a97b8562c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a37aa53a97b8562c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a37aa53a97b8562c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a37aa53a97b8562c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a37aa53a97b8562c)]
    fn rust_a37aa53a97b8562c(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a37aa53a97b8562c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a37aa53a97b8562c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A37AA53A97B8562C,
        GROUP_NAME,
        "count_rust_i_b_repack_b_a37aa53a97b8562c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a37aa53a97b8562c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a37aa53a97b8562c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a37aa53a97b8562c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a37aa53a97b8562c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a37aa53a97b8562c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a37aa53a97b8562c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a37aa53a97b8562c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a37aa53a97b8562c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a37aa53a97b8562c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a37aa53a97b8562c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a37aa53a97b8562c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a37aa53a97b8562c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a37aa53a97b8562c)]
    fn reference_a37aa53a97b8562c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a37aa53a97b8562c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_463513a047c69836(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_463513A047C69836,
        GROUP_NAME,
        "count_rust_i_b_ws_b_463513a047c69836"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_463513a047c69836)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_463513a047c69836)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_463513a047c69836)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_463513a047c69836)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_463513a047c69836)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_463513a047c69836)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_463513a047c69836)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_463513a047c69836)]
    #[bench::space_run(args = (8usize), setup = setup_rust_463513a047c69836)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_463513a047c69836)]
    #[bench::alternating(args = (10usize), setup = setup_rust_463513a047c69836)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_463513a047c69836)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_463513a047c69836)]
    fn rust_463513a047c69836(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_463513a047c69836"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_463513a047c69836(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_463513A047C69836,
        GROUP_NAME,
        "count_rust_i_b_ws_b_463513a047c69836"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_463513a047c69836)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_463513a047c69836)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_463513a047c69836)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_463513a047c69836)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_463513a047c69836)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_463513a047c69836)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_463513a047c69836)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_463513a047c69836)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_463513a047c69836)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_463513a047c69836)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_463513a047c69836)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_463513a047c69836)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_463513a047c69836)]
    fn reference_463513a047c69836(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_463513a047c69836"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ed71d5bd0774f980(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_ED71D5BD0774F980,
        GROUP_NAME,
        "count_rust_i_bapproaching_rate_limits_ed71d5bd0774f980"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ed71d5bd0774f980)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ed71d5bd0774f980)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ed71d5bd0774f980)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ed71d5bd0774f980)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ed71d5bd0774f980)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ed71d5bd0774f980)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ed71d5bd0774f980)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ed71d5bd0774f980)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ed71d5bd0774f980)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ed71d5bd0774f980)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ed71d5bd0774f980)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ed71d5bd0774f980)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ed71d5bd0774f980)]
    fn rust_ed71d5bd0774f980(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ed71d5bd0774f980"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ed71d5bd0774f980(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_ED71D5BD0774F980,
        GROUP_NAME,
        "count_rust_i_bapproaching_rate_limits_ed71d5bd0774f980"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ed71d5bd0774f980)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ed71d5bd0774f980)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ed71d5bd0774f980)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ed71d5bd0774f980)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ed71d5bd0774f980)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ed71d5bd0774f980)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ed71d5bd0774f980)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ed71d5bd0774f980)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ed71d5bd0774f980)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ed71d5bd0774f980)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ed71d5bd0774f980)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ed71d5bd0774f980)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ed71d5bd0774f980)]
    fn reference_ed71d5bd0774f980(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ed71d5bd0774f980"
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
                criterion::BenchmarkId::new(RUST_887CC30AA13681FF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_887cc30aa13681ff(regime);
                    bencher.iter(|| rust_887cc30aa13681ff(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_887CC30AA13681FF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_887cc30aa13681ff(regime);
                    bencher.iter(|| reference_887cc30aa13681ff(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6F28EAEE8EE46AA0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6f28eaee8ee46aa0(regime);
                    bencher.iter(|| rust_6f28eaee8ee46aa0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6F28EAEE8EE46AA0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6f28eaee8ee46aa0(regime);
                    bencher.iter(|| reference_6f28eaee8ee46aa0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_338C10F2AB4093CA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_338c10f2ab4093ca(regime);
                    bencher.iter(|| rust_338c10f2ab4093ca(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_338C10F2AB4093CA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_338c10f2ab4093ca(regime);
                    bencher.iter(|| reference_338c10f2ab4093ca(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_46A1A2572C614C11.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_46a1a2572c614c11(regime);
                    bencher.iter(|| rust_46a1a2572c614c11(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_46A1A2572C614C11.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_46a1a2572c614c11(regime);
                    bencher.iter(|| reference_46a1a2572c614c11(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1E6F19734558A4AF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1e6f19734558a4af(regime);
                    bencher.iter(|| rust_1e6f19734558a4af(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1E6F19734558A4AF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1e6f19734558a4af(regime);
                    bencher.iter(|| reference_1e6f19734558a4af(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A37AA53A97B8562C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a37aa53a97b8562c(regime);
                    bencher.iter(|| rust_a37aa53a97b8562c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A37AA53A97B8562C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a37aa53a97b8562c(regime);
                    bencher.iter(|| reference_a37aa53a97b8562c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_463513A047C69836.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_463513a047c69836(regime);
                    bencher.iter(|| rust_463513a047c69836(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_463513A047C69836.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_463513a047c69836(regime);
                    bencher.iter(|| reference_463513a047c69836(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_ED71D5BD0774F980.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ed71d5bd0774f980(regime);
                    bencher.iter(|| rust_ed71d5bd0774f980(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_ED71D5BD0774F980.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ed71d5bd0774f980(regime);
                    bencher.iter(|| reference_ed71d5bd0774f980(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [RUST_887CC30AA13681FF , REFERENCE_887CC30AA13681FF , RUST_6F28EAEE8EE46AA0 , REFERENCE_6F28EAEE8EE46AA0 , RUST_338C10F2AB4093CA , REFERENCE_338C10F2AB4093CA , RUST_46A1A2572C614C11 , REFERENCE_46A1A2572C614C11 , RUST_1E6F19734558A4AF , REFERENCE_1E6F19734558A4AF , RUST_A37AA53A97B8562C , REFERENCE_A37AA53A97B8562C , RUST_463513A047C69836 , REFERENCE_463513A047C69836 , RUST_ED71D5BD0774F980 , REFERENCE_ED71D5BD0774F980] , } , } ,);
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
