//! Count workloads for related python expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_python_assertion_ascii_anchored_000";
regexity::regex!(
    Native0,
    "^Error processing oracle price update for market INJ-USDT",
    dialect = Python
);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(
    Rust0,
    "^Error processing oracle price update for market INJ-USDT",
    dialect = Rust
);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(Native1, "^Device Type:", dialect = Python);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "^Device Type:", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(Native2, "^Url", dialect = Python);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, "^Url", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(Native3, "^helloworld$", dialect = Python);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Rust3, "^helloworld$", dialect = Rust);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(Native4, "^vm\\.tiktok\\.com$", dialect = Python);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Rust4, "^vm\\.tiktok\\.com$", dialect = Rust);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(Native5, "^m\\.tiktok\\.com$", dialect = Python);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Rust5, "^m\\.tiktok\\.com$", dialect = Rust);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(Native6, "^hello$", dialect = Python);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Rust6, "^hello$", dialect = Rust);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(Native7, "^vt\\.tiktok\\.com$", dialect = Python);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Rust7, "^vt\\.tiktok\\.com$", dialect = Rust);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(Native8, "\\btrigexpand", dialect = Python);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Rust8, "\\btrigexpand", dialect = Rust);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(Native9, "\\bHORIZONTALLINE\\b", dialect = Python);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Rust9, "\\bHORIZONTALLINE\\b", dialect = Rust);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(Native10, "\\bused to be\\b", dialect = Python);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Rust10, "\\bused to be\\b", dialect = Rust);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(Native11, "\\boffline_training\\b", dialect = Python);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Rust11, "\\boffline_training\\b", dialect = Rust);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(Native12, "\\bfloat\\b", dialect = Python);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Rust12, "\\bfloat\\b", dialect = Rust);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(Native13, "\\bminus\\b", dialect = Python);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(Rust13, "\\bminus\\b", dialect = Rust);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(Native14, "\\bproduct\\b", dialect = Python);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(Rust14, "\\bproduct\\b", dialect = Rust);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(Native15, "\\bminf\\b", dialect = Python);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Rust15, "\\bminf\\b", dialect = Rust);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(Native16, "\\bexpand\\b", dialect = Python);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(Rust16, "\\bexpand\\b", dialect = Rust);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(Native17, "\\bratsimp\\b", dialect = Python);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(Rust17, "\\bratsimp\\b", dialect = Rust);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(Native18, "strict-aliasing$", dialect = Python);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(Rust18, "strict-aliasing$", dialect = Rust);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(Native19, "no-strict-aliasing$", dialect = Python);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(Rust19, "no-strict-aliasing$", dialect = Rust);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
static ENTRIES: [support::Entry; 20usize] = [
    support::Entry {
        local: 0usize,
        index: 15400usize,
        id: "5540552eba630375",
        pattern: "^Error processing oracle price update for market INJ-USDT",
        engine: "Python re",
        url: "https://github.com/skywalker0803r/hummingbot/blob/96df739ab91dc5a00a77e3b63ef234658f7677a7/test/hummingbot/connector/derivative/injective_v2_perpetual/test_injective_v2_perpetual_order_book_data_source.py#L648",
        dialect: "python",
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
        index: 10706usize,
        id: "d6292e5553b5231d",
        pattern: "^Device Type:",
        engine: "Python re",
        url: "https://github.com/ansible/ansible/blob/5cc09f98dd8510e8ac4be7d370d768dd1e281d34/lib/ansible/module_utils/facts/network/aix.py#L114",
        dialect: "python",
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
        index: 15277usize,
        id: "da8baa4e2b479352",
        pattern: "^Url",
        engine: "Python re",
        url: "https://github.com/EliteaAI/elitea-testing-public/blob/79229aea3899056aae461ded07e4e91dc4418007/automation/tests/ui/toolkits/test_toolkit_parameterized.py#L735",
        dialect: "python",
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
        index: 15544usize,
        id: "0f4a3344498dd2ab",
        pattern: "^helloworld$",
        engine: "Python re",
        url: "https://github.com/microsoft/playwright-python/blob/010a9cc73f8a90bc2d7b9e34591c4e2c4a4ea566/tests/async/test_selectors_text.py#L32",
        dialect: "python",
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
        index: 15309usize,
        id: "35cbc50f62ed88ad",
        pattern: "^vm\\.tiktok\\.com$",
        engine: "Python re",
        url: "https://github.com/falexsun/PRIZMA/blob/dbf693cbc51b5c911dc83865589967ba2a558a8f/backend/app/services/url_normalize.py#L21",
        dialect: "python",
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
        index: 15311usize,
        id: "6e311153a3e7e479",
        pattern: "^m\\.tiktok\\.com$",
        engine: "Python re",
        url: "https://github.com/falexsun/PRIZMA/blob/dbf693cbc51b5c911dc83865589967ba2a558a8f/backend/app/services/url_normalize.py#L23",
        dialect: "python",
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
        index: 15545usize,
        id: "ec45d9a34b66fc51",
        pattern: "^hello$",
        engine: "Python re",
        url: "https://github.com/microsoft/playwright-python/blob/010a9cc73f8a90bc2d7b9e34591c4e2c4a4ea566/tests/async/test_selectors_text.py#L35",
        dialect: "python",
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
        index: 15310usize,
        id: "effaaf19ee92194e",
        pattern: "^vt\\.tiktok\\.com$",
        engine: "Python re",
        url: "https://github.com/falexsun/PRIZMA/blob/dbf693cbc51b5c911dc83865589967ba2a558a8f/backend/app/services/url_normalize.py#L22",
        dialect: "python",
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
        index: 7998usize,
        id: "7db9148b41759e65",
        pattern: "\\btrigexpand",
        engine: "Python re",
        url: "https://github.com/sympy/sympy/blob/5746517ff8774ae6a1de9c4addd23be77161c7f8/sympy/parsing/maxima.py#L41",
        dialect: "python",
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
        index: 7781usize,
        id: "4f61bae03f6290a7",
        pattern: "\\bHORIZONTALLINE\\b",
        engine: "Python re",
        url: "https://github.com/ansible/ansible/blob/5cc09f98dd8510e8ac4be7d370d768dd1e281d34/lib/ansible/cli/doc.py#L469",
        dialect: "python",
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
        index: 15299usize,
        id: "7a4717a731abac06",
        pattern: "\\bused to be\\b",
        engine: "Python re",
        url: "https://github.com/be-wise-be-kind/thai-lint/blob/515a7b1361360ce7c1a0e0d9372109dab00db536/src/linters/file_header/antecedent_detector.py#L29",
        dialect: "python",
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
    support::Entry {
        local: 11usize,
        index: 15100usize,
        id: "83cad813de13c767",
        pattern: "\\boffline_training\\b",
        engine: "Python re",
        url: "https://github.com/peng-yu523/FaultDiff/blob/0267ea23b9b741d7fa152e80ece4881f2894bb55/scripts/check_release.py#L30",
        dialect: "python",
        native: Some(native_count_11),
        rust: Some(rust_count_11),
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
        local: 12usize,
        index: 7913usize,
        id: "84343472ddcf5471",
        pattern: "\\bfloat\\b",
        engine: "Python re",
        url: "https://github.com/sympy/sympy/blob/5746517ff8774ae6a1de9c4addd23be77161c7f8/sympy/parsing/maxima.py#L40",
        dialect: "python",
        native: Some(native_count_12),
        rust: Some(rust_count_12),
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
        local: 13usize,
        index: 7937usize,
        id: "a10452cd586d5ebf",
        pattern: "\\bminus\\b",
        engine: "Python re",
        url: "https://github.com/sympy/sympy/blob/5746517ff8774ae6a1de9c4addd23be77161c7f8/sympy/parsing/maxima.py#L38",
        dialect: "python",
        native: Some(native_count_13),
        rust: Some(rust_count_13),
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
        local: 14usize,
        index: 7962usize,
        id: "c029a3f1c1c14b98",
        pattern: "\\bproduct\\b",
        engine: "Python re",
        url: "https://github.com/sympy/sympy/blob/5746517ff8774ae6a1de9c4addd23be77161c7f8/sympy/parsing/maxima.py#L43",
        dialect: "python",
        native: Some(native_count_14),
        rust: Some(rust_count_14),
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
        local: 15usize,
        index: 7936usize,
        id: "d23fc5e7818e9b4f",
        pattern: "\\bminf\\b",
        engine: "Python re",
        url: "https://github.com/sympy/sympy/blob/5746517ff8774ae6a1de9c4addd23be77161c7f8/sympy/parsing/maxima.py#L37",
        dialect: "python",
        native: Some(native_count_15),
        rust: Some(rust_count_15),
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
        local: 16usize,
        index: 7907usize,
        id: "f25b7d1104681c3d",
        pattern: "\\bexpand\\b",
        engine: "Python re",
        url: "https://github.com/sympy/sympy/blob/5746517ff8774ae6a1de9c4addd23be77161c7f8/sympy/parsing/maxima.py#L39",
        dialect: "python",
        native: Some(native_count_16),
        rust: Some(rust_count_16),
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
        local: 17usize,
        index: 7964usize,
        id: "fb1a839f2f1c8ca1",
        pattern: "\\bratsimp\\b",
        engine: "Python re",
        url: "https://github.com/sympy/sympy/blob/5746517ff8774ae6a1de9c4addd23be77161c7f8/sympy/parsing/maxima.py#L44",
        dialect: "python",
        native: Some(native_count_17),
        rust: Some(rust_count_17),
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
        local: 18usize,
        index: 13774usize,
        id: "38d63951db1ab98d",
        pattern: "strict-aliasing$",
        engine: "Python re",
        url: "https://github.com/sympy/sympy/blob/5746517ff8774ae6a1de9c4addd23be77161c7f8/sympy/utilities/_compilation/runners.py#L126",
        dialect: "python",
        native: Some(native_count_18),
        rust: Some(rust_count_18),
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
        local: 19usize,
        index: 13584usize,
        id: "fbd8822b82a5571d",
        pattern: "no-strict-aliasing$",
        engine: "Python re",
        url: "https://github.com/sympy/sympy/blob/5746517ff8774ae6a1de9c4addd23be77161c7f8/sympy/utilities/_compilation/runners.py#L125",
        dialect: "python",
        native: Some(native_count_19),
        rust: Some(rust_count_19),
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
    fn setup_rust_5540552eba630375(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5540552EBA630375,
        GROUP_NAME,
        "count_rust_error_processing_oracle_pric_5540552eba630375"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5540552eba630375)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5540552eba630375)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5540552eba630375)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5540552eba630375)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5540552eba630375)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5540552eba630375)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5540552eba630375)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5540552eba630375)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5540552eba630375)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5540552eba630375)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5540552eba630375)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5540552eba630375)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5540552eba630375)]
    fn rust_5540552eba630375(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5540552eba630375"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5540552eba630375(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5540552EBA630375,
        GROUP_NAME,
        "count_rust_error_processing_oracle_pric_5540552eba630375"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5540552eba630375)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5540552eba630375)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5540552eba630375)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5540552eba630375)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5540552eba630375)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5540552eba630375)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5540552eba630375)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5540552eba630375)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5540552eba630375)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5540552eba630375)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5540552eba630375)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5540552eba630375)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5540552eba630375)]
    fn reference_5540552eba630375(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5540552eba630375"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d6292e5553b5231d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D6292E5553B5231D,
        GROUP_NAME,
        "count_rust_device_type_d6292e5553b5231d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d6292e5553b5231d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d6292e5553b5231d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d6292e5553b5231d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d6292e5553b5231d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d6292e5553b5231d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d6292e5553b5231d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d6292e5553b5231d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d6292e5553b5231d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d6292e5553b5231d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d6292e5553b5231d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d6292e5553b5231d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d6292e5553b5231d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d6292e5553b5231d)]
    fn rust_d6292e5553b5231d(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d6292e5553b5231d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d6292e5553b5231d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D6292E5553B5231D,
        GROUP_NAME,
        "count_rust_device_type_d6292e5553b5231d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d6292e5553b5231d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d6292e5553b5231d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d6292e5553b5231d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d6292e5553b5231d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d6292e5553b5231d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d6292e5553b5231d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d6292e5553b5231d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d6292e5553b5231d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d6292e5553b5231d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d6292e5553b5231d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d6292e5553b5231d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d6292e5553b5231d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d6292e5553b5231d)]
    fn reference_d6292e5553b5231d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d6292e5553b5231d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_da8baa4e2b479352(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_DA8BAA4E2B479352, GROUP_NAME, "count_rust_url_da8baa4e2b479352")]
    #[bench::empty(args = (0usize), setup = setup_rust_da8baa4e2b479352)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_da8baa4e2b479352)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_da8baa4e2b479352)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_da8baa4e2b479352)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_da8baa4e2b479352)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_da8baa4e2b479352)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_da8baa4e2b479352)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_da8baa4e2b479352)]
    #[bench::space_run(args = (8usize), setup = setup_rust_da8baa4e2b479352)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_da8baa4e2b479352)]
    #[bench::alternating(args = (10usize), setup = setup_rust_da8baa4e2b479352)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_da8baa4e2b479352)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_da8baa4e2b479352)]
    fn rust_da8baa4e2b479352(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_da8baa4e2b479352"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_da8baa4e2b479352(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DA8BAA4E2B479352,
        GROUP_NAME,
        "count_rust_url_da8baa4e2b479352"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_da8baa4e2b479352)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_da8baa4e2b479352)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_da8baa4e2b479352)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_da8baa4e2b479352)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_da8baa4e2b479352)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_da8baa4e2b479352)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_da8baa4e2b479352)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_da8baa4e2b479352)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_da8baa4e2b479352)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_da8baa4e2b479352)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_da8baa4e2b479352)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_da8baa4e2b479352)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_da8baa4e2b479352)]
    fn reference_da8baa4e2b479352(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_da8baa4e2b479352"
        );
        std::hint::black_box(result)
    }
    fn setup_native_0f4a3344498dd2ab(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_0F4A3344498DD2AB,
        GROUP_NAME,
        "count_python_helloworld_0f4a3344498dd2ab"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_0f4a3344498dd2ab)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_0f4a3344498dd2ab)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_0f4a3344498dd2ab)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_0f4a3344498dd2ab)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_0f4a3344498dd2ab)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_0f4a3344498dd2ab)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_0f4a3344498dd2ab)]
    #[bench::zero_run(args = (7usize), setup = setup_native_0f4a3344498dd2ab)]
    #[bench::space_run(args = (8usize), setup = setup_native_0f4a3344498dd2ab)]
    #[bench::newline_run(args = (9usize), setup = setup_native_0f4a3344498dd2ab)]
    #[bench::alternating(args = (10usize), setup = setup_native_0f4a3344498dd2ab)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_0f4a3344498dd2ab)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_0f4a3344498dd2ab)]
    fn native_0f4a3344498dd2ab(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_0f4a3344498dd2ab"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0f4a3344498dd2ab(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0F4A3344498DD2AB,
        GROUP_NAME,
        "count_rust_helloworld_0f4a3344498dd2ab"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0f4a3344498dd2ab)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0f4a3344498dd2ab)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0f4a3344498dd2ab)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0f4a3344498dd2ab)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0f4a3344498dd2ab)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0f4a3344498dd2ab)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0f4a3344498dd2ab)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0f4a3344498dd2ab)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0f4a3344498dd2ab)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0f4a3344498dd2ab)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0f4a3344498dd2ab)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0f4a3344498dd2ab)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0f4a3344498dd2ab)]
    fn rust_0f4a3344498dd2ab(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0f4a3344498dd2ab"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0f4a3344498dd2ab(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0F4A3344498DD2AB,
        GROUP_NAME,
        "count_rust_helloworld_0f4a3344498dd2ab"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0f4a3344498dd2ab)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0f4a3344498dd2ab)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0f4a3344498dd2ab)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0f4a3344498dd2ab)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0f4a3344498dd2ab)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0f4a3344498dd2ab)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0f4a3344498dd2ab)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0f4a3344498dd2ab)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0f4a3344498dd2ab)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0f4a3344498dd2ab)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0f4a3344498dd2ab)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0f4a3344498dd2ab)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0f4a3344498dd2ab)]
    fn reference_0f4a3344498dd2ab(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0f4a3344498dd2ab"
        );
        std::hint::black_box(result)
    }
    fn setup_native_35cbc50f62ed88ad(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_35CBC50F62ED88AD,
        GROUP_NAME,
        "count_python_vm_tiktok_com_35cbc50f62ed88ad"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_35cbc50f62ed88ad)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_35cbc50f62ed88ad)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_35cbc50f62ed88ad)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_35cbc50f62ed88ad)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_35cbc50f62ed88ad)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_35cbc50f62ed88ad)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_35cbc50f62ed88ad)]
    #[bench::zero_run(args = (7usize), setup = setup_native_35cbc50f62ed88ad)]
    #[bench::space_run(args = (8usize), setup = setup_native_35cbc50f62ed88ad)]
    #[bench::newline_run(args = (9usize), setup = setup_native_35cbc50f62ed88ad)]
    #[bench::alternating(args = (10usize), setup = setup_native_35cbc50f62ed88ad)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_35cbc50f62ed88ad)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_35cbc50f62ed88ad)]
    fn native_35cbc50f62ed88ad(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_35cbc50f62ed88ad"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_35cbc50f62ed88ad(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_35CBC50F62ED88AD,
        GROUP_NAME,
        "count_rust_vm_tiktok_com_35cbc50f62ed88ad"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_35cbc50f62ed88ad)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_35cbc50f62ed88ad)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_35cbc50f62ed88ad)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_35cbc50f62ed88ad)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_35cbc50f62ed88ad)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_35cbc50f62ed88ad)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_35cbc50f62ed88ad)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_35cbc50f62ed88ad)]
    #[bench::space_run(args = (8usize), setup = setup_rust_35cbc50f62ed88ad)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_35cbc50f62ed88ad)]
    #[bench::alternating(args = (10usize), setup = setup_rust_35cbc50f62ed88ad)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_35cbc50f62ed88ad)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_35cbc50f62ed88ad)]
    fn rust_35cbc50f62ed88ad(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_35cbc50f62ed88ad"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_35cbc50f62ed88ad(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_35CBC50F62ED88AD,
        GROUP_NAME,
        "count_rust_vm_tiktok_com_35cbc50f62ed88ad"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_35cbc50f62ed88ad)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_35cbc50f62ed88ad)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_35cbc50f62ed88ad)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_35cbc50f62ed88ad)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_35cbc50f62ed88ad)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_35cbc50f62ed88ad)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_35cbc50f62ed88ad)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_35cbc50f62ed88ad)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_35cbc50f62ed88ad)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_35cbc50f62ed88ad)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_35cbc50f62ed88ad)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_35cbc50f62ed88ad)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_35cbc50f62ed88ad)]
    fn reference_35cbc50f62ed88ad(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_35cbc50f62ed88ad"
        );
        std::hint::black_box(result)
    }
    fn setup_native_6e311153a3e7e479(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_6E311153A3E7E479,
        GROUP_NAME,
        "count_python_m_tiktok_com_6e311153a3e7e479"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_6e311153a3e7e479)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_6e311153a3e7e479)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_6e311153a3e7e479)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_6e311153a3e7e479)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_6e311153a3e7e479)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_6e311153a3e7e479)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_6e311153a3e7e479)]
    #[bench::zero_run(args = (7usize), setup = setup_native_6e311153a3e7e479)]
    #[bench::space_run(args = (8usize), setup = setup_native_6e311153a3e7e479)]
    #[bench::newline_run(args = (9usize), setup = setup_native_6e311153a3e7e479)]
    #[bench::alternating(args = (10usize), setup = setup_native_6e311153a3e7e479)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_6e311153a3e7e479)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_6e311153a3e7e479)]
    fn native_6e311153a3e7e479(input: support::Input) -> usize {
        let result = native_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_6e311153a3e7e479"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6e311153a3e7e479(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6E311153A3E7E479,
        GROUP_NAME,
        "count_rust_m_tiktok_com_6e311153a3e7e479"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6e311153a3e7e479)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6e311153a3e7e479)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6e311153a3e7e479)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6e311153a3e7e479)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6e311153a3e7e479)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6e311153a3e7e479)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6e311153a3e7e479)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6e311153a3e7e479)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6e311153a3e7e479)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6e311153a3e7e479)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6e311153a3e7e479)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6e311153a3e7e479)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6e311153a3e7e479)]
    fn rust_6e311153a3e7e479(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6e311153a3e7e479"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6e311153a3e7e479(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6E311153A3E7E479,
        GROUP_NAME,
        "count_rust_m_tiktok_com_6e311153a3e7e479"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6e311153a3e7e479)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6e311153a3e7e479)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6e311153a3e7e479)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6e311153a3e7e479)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6e311153a3e7e479)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6e311153a3e7e479)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6e311153a3e7e479)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6e311153a3e7e479)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6e311153a3e7e479)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6e311153a3e7e479)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6e311153a3e7e479)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6e311153a3e7e479)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6e311153a3e7e479)]
    fn reference_6e311153a3e7e479(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6e311153a3e7e479"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ec45d9a34b66fc51(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_EC45D9A34B66FC51,
        GROUP_NAME,
        "count_python_hello_ec45d9a34b66fc51"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ec45d9a34b66fc51)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ec45d9a34b66fc51)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ec45d9a34b66fc51)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ec45d9a34b66fc51)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ec45d9a34b66fc51)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ec45d9a34b66fc51)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ec45d9a34b66fc51)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ec45d9a34b66fc51)]
    #[bench::space_run(args = (8usize), setup = setup_native_ec45d9a34b66fc51)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ec45d9a34b66fc51)]
    #[bench::alternating(args = (10usize), setup = setup_native_ec45d9a34b66fc51)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ec45d9a34b66fc51)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ec45d9a34b66fc51)]
    fn native_ec45d9a34b66fc51(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ec45d9a34b66fc51"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ec45d9a34b66fc51(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_EC45D9A34B66FC51, GROUP_NAME, "count_rust_hello_ec45d9a34b66fc51")]
    #[bench::empty(args = (0usize), setup = setup_rust_ec45d9a34b66fc51)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ec45d9a34b66fc51)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ec45d9a34b66fc51)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ec45d9a34b66fc51)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ec45d9a34b66fc51)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ec45d9a34b66fc51)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ec45d9a34b66fc51)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ec45d9a34b66fc51)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ec45d9a34b66fc51)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ec45d9a34b66fc51)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ec45d9a34b66fc51)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ec45d9a34b66fc51)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ec45d9a34b66fc51)]
    fn rust_ec45d9a34b66fc51(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ec45d9a34b66fc51"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ec45d9a34b66fc51(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_EC45D9A34B66FC51,
        GROUP_NAME,
        "count_rust_hello_ec45d9a34b66fc51"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ec45d9a34b66fc51)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ec45d9a34b66fc51)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ec45d9a34b66fc51)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ec45d9a34b66fc51)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ec45d9a34b66fc51)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ec45d9a34b66fc51)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ec45d9a34b66fc51)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ec45d9a34b66fc51)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ec45d9a34b66fc51)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ec45d9a34b66fc51)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ec45d9a34b66fc51)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ec45d9a34b66fc51)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ec45d9a34b66fc51)]
    fn reference_ec45d9a34b66fc51(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ec45d9a34b66fc51"
        );
        std::hint::black_box(result)
    }
    fn setup_native_effaaf19ee92194e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_EFFAAF19EE92194E,
        GROUP_NAME,
        "count_python_vt_tiktok_com_effaaf19ee92194e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_effaaf19ee92194e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_effaaf19ee92194e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_effaaf19ee92194e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_effaaf19ee92194e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_effaaf19ee92194e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_effaaf19ee92194e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_effaaf19ee92194e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_effaaf19ee92194e)]
    #[bench::space_run(args = (8usize), setup = setup_native_effaaf19ee92194e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_effaaf19ee92194e)]
    #[bench::alternating(args = (10usize), setup = setup_native_effaaf19ee92194e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_effaaf19ee92194e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_effaaf19ee92194e)]
    fn native_effaaf19ee92194e(input: support::Input) -> usize {
        let result = native_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_effaaf19ee92194e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_effaaf19ee92194e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_EFFAAF19EE92194E,
        GROUP_NAME,
        "count_rust_vt_tiktok_com_effaaf19ee92194e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_effaaf19ee92194e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_effaaf19ee92194e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_effaaf19ee92194e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_effaaf19ee92194e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_effaaf19ee92194e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_effaaf19ee92194e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_effaaf19ee92194e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_effaaf19ee92194e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_effaaf19ee92194e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_effaaf19ee92194e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_effaaf19ee92194e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_effaaf19ee92194e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_effaaf19ee92194e)]
    fn rust_effaaf19ee92194e(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_effaaf19ee92194e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_effaaf19ee92194e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_EFFAAF19EE92194E,
        GROUP_NAME,
        "count_rust_vt_tiktok_com_effaaf19ee92194e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_effaaf19ee92194e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_effaaf19ee92194e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_effaaf19ee92194e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_effaaf19ee92194e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_effaaf19ee92194e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_effaaf19ee92194e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_effaaf19ee92194e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_effaaf19ee92194e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_effaaf19ee92194e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_effaaf19ee92194e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_effaaf19ee92194e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_effaaf19ee92194e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_effaaf19ee92194e)]
    fn reference_effaaf19ee92194e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_effaaf19ee92194e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_7db9148b41759e65(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_7DB9148B41759E65,
        GROUP_NAME,
        "count_python_btrigexpand_7db9148b41759e65"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_7db9148b41759e65)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_7db9148b41759e65)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_7db9148b41759e65)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_7db9148b41759e65)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_7db9148b41759e65)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_7db9148b41759e65)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_7db9148b41759e65)]
    #[bench::zero_run(args = (7usize), setup = setup_native_7db9148b41759e65)]
    #[bench::space_run(args = (8usize), setup = setup_native_7db9148b41759e65)]
    #[bench::newline_run(args = (9usize), setup = setup_native_7db9148b41759e65)]
    #[bench::alternating(args = (10usize), setup = setup_native_7db9148b41759e65)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_7db9148b41759e65)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_7db9148b41759e65)]
    fn native_7db9148b41759e65(input: support::Input) -> usize {
        let result = native_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_7db9148b41759e65"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7db9148b41759e65(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7DB9148B41759E65,
        GROUP_NAME,
        "count_rust_btrigexpand_7db9148b41759e65"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7db9148b41759e65)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7db9148b41759e65)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7db9148b41759e65)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7db9148b41759e65)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7db9148b41759e65)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7db9148b41759e65)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7db9148b41759e65)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7db9148b41759e65)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7db9148b41759e65)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7db9148b41759e65)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7db9148b41759e65)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7db9148b41759e65)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7db9148b41759e65)]
    fn rust_7db9148b41759e65(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7db9148b41759e65"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7db9148b41759e65(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7DB9148B41759E65,
        GROUP_NAME,
        "count_rust_btrigexpand_7db9148b41759e65"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7db9148b41759e65)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7db9148b41759e65)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7db9148b41759e65)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7db9148b41759e65)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7db9148b41759e65)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7db9148b41759e65)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7db9148b41759e65)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7db9148b41759e65)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7db9148b41759e65)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7db9148b41759e65)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7db9148b41759e65)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7db9148b41759e65)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7db9148b41759e65)]
    fn reference_7db9148b41759e65(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7db9148b41759e65"
        );
        std::hint::black_box(result)
    }
    fn setup_native_4f61bae03f6290a7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_4F61BAE03F6290A7,
        GROUP_NAME,
        "count_python_bhorizontalline_b_4f61bae03f6290a7"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_4f61bae03f6290a7)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_4f61bae03f6290a7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_4f61bae03f6290a7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_4f61bae03f6290a7)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_4f61bae03f6290a7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_4f61bae03f6290a7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_4f61bae03f6290a7)]
    #[bench::zero_run(args = (7usize), setup = setup_native_4f61bae03f6290a7)]
    #[bench::space_run(args = (8usize), setup = setup_native_4f61bae03f6290a7)]
    #[bench::newline_run(args = (9usize), setup = setup_native_4f61bae03f6290a7)]
    #[bench::alternating(args = (10usize), setup = setup_native_4f61bae03f6290a7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_4f61bae03f6290a7)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_4f61bae03f6290a7)]
    fn native_4f61bae03f6290a7(input: support::Input) -> usize {
        let result = native_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_4f61bae03f6290a7"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4f61bae03f6290a7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4F61BAE03F6290A7,
        GROUP_NAME,
        "count_rust_bhorizontalline_b_4f61bae03f6290a7"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4f61bae03f6290a7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4f61bae03f6290a7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4f61bae03f6290a7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4f61bae03f6290a7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4f61bae03f6290a7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4f61bae03f6290a7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4f61bae03f6290a7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4f61bae03f6290a7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4f61bae03f6290a7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4f61bae03f6290a7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4f61bae03f6290a7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4f61bae03f6290a7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4f61bae03f6290a7)]
    fn rust_4f61bae03f6290a7(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4f61bae03f6290a7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4f61bae03f6290a7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4F61BAE03F6290A7,
        GROUP_NAME,
        "count_rust_bhorizontalline_b_4f61bae03f6290a7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4f61bae03f6290a7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4f61bae03f6290a7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4f61bae03f6290a7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4f61bae03f6290a7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4f61bae03f6290a7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4f61bae03f6290a7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4f61bae03f6290a7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4f61bae03f6290a7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4f61bae03f6290a7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4f61bae03f6290a7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4f61bae03f6290a7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4f61bae03f6290a7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4f61bae03f6290a7)]
    fn reference_4f61bae03f6290a7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4f61bae03f6290a7"
        );
        std::hint::black_box(result)
    }
    fn setup_native_7a4717a731abac06(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_7A4717A731ABAC06,
        GROUP_NAME,
        "count_python_bused_to_be_b_7a4717a731abac06"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_7a4717a731abac06)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_7a4717a731abac06)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_7a4717a731abac06)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_7a4717a731abac06)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_7a4717a731abac06)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_7a4717a731abac06)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_7a4717a731abac06)]
    #[bench::zero_run(args = (7usize), setup = setup_native_7a4717a731abac06)]
    #[bench::space_run(args = (8usize), setup = setup_native_7a4717a731abac06)]
    #[bench::newline_run(args = (9usize), setup = setup_native_7a4717a731abac06)]
    #[bench::alternating(args = (10usize), setup = setup_native_7a4717a731abac06)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_7a4717a731abac06)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_7a4717a731abac06)]
    fn native_7a4717a731abac06(input: support::Input) -> usize {
        let result = native_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_7a4717a731abac06"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7a4717a731abac06(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7A4717A731ABAC06,
        GROUP_NAME,
        "count_rust_bused_to_be_b_7a4717a731abac06"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7a4717a731abac06)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7a4717a731abac06)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7a4717a731abac06)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7a4717a731abac06)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7a4717a731abac06)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7a4717a731abac06)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7a4717a731abac06)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7a4717a731abac06)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7a4717a731abac06)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7a4717a731abac06)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7a4717a731abac06)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7a4717a731abac06)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7a4717a731abac06)]
    fn rust_7a4717a731abac06(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7a4717a731abac06"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7a4717a731abac06(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7A4717A731ABAC06,
        GROUP_NAME,
        "count_rust_bused_to_be_b_7a4717a731abac06"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7a4717a731abac06)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7a4717a731abac06)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7a4717a731abac06)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7a4717a731abac06)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7a4717a731abac06)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7a4717a731abac06)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7a4717a731abac06)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7a4717a731abac06)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7a4717a731abac06)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7a4717a731abac06)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7a4717a731abac06)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7a4717a731abac06)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7a4717a731abac06)]
    fn reference_7a4717a731abac06(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7a4717a731abac06"
        );
        std::hint::black_box(result)
    }
    fn setup_native_83cad813de13c767(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_83CAD813DE13C767,
        GROUP_NAME,
        "count_python_boffline_training_b_83cad813de13c767"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_83cad813de13c767)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_83cad813de13c767)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_83cad813de13c767)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_83cad813de13c767)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_83cad813de13c767)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_83cad813de13c767)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_83cad813de13c767)]
    #[bench::zero_run(args = (7usize), setup = setup_native_83cad813de13c767)]
    #[bench::space_run(args = (8usize), setup = setup_native_83cad813de13c767)]
    #[bench::newline_run(args = (9usize), setup = setup_native_83cad813de13c767)]
    #[bench::alternating(args = (10usize), setup = setup_native_83cad813de13c767)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_83cad813de13c767)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_83cad813de13c767)]
    fn native_83cad813de13c767(input: support::Input) -> usize {
        let result = native_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_83cad813de13c767"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_83cad813de13c767(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_83CAD813DE13C767,
        GROUP_NAME,
        "count_rust_boffline_training_b_83cad813de13c767"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_83cad813de13c767)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_83cad813de13c767)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_83cad813de13c767)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_83cad813de13c767)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_83cad813de13c767)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_83cad813de13c767)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_83cad813de13c767)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_83cad813de13c767)]
    #[bench::space_run(args = (8usize), setup = setup_rust_83cad813de13c767)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_83cad813de13c767)]
    #[bench::alternating(args = (10usize), setup = setup_rust_83cad813de13c767)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_83cad813de13c767)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_83cad813de13c767)]
    fn rust_83cad813de13c767(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_83cad813de13c767"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_83cad813de13c767(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_83CAD813DE13C767,
        GROUP_NAME,
        "count_rust_boffline_training_b_83cad813de13c767"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_83cad813de13c767)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_83cad813de13c767)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_83cad813de13c767)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_83cad813de13c767)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_83cad813de13c767)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_83cad813de13c767)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_83cad813de13c767)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_83cad813de13c767)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_83cad813de13c767)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_83cad813de13c767)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_83cad813de13c767)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_83cad813de13c767)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_83cad813de13c767)]
    fn reference_83cad813de13c767(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_83cad813de13c767"
        );
        std::hint::black_box(result)
    }
    fn setup_native_84343472ddcf5471(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_84343472DDCF5471,
        GROUP_NAME,
        "count_python_bfloat_b_84343472ddcf5471"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_84343472ddcf5471)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_84343472ddcf5471)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_84343472ddcf5471)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_84343472ddcf5471)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_84343472ddcf5471)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_84343472ddcf5471)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_84343472ddcf5471)]
    #[bench::zero_run(args = (7usize), setup = setup_native_84343472ddcf5471)]
    #[bench::space_run(args = (8usize), setup = setup_native_84343472ddcf5471)]
    #[bench::newline_run(args = (9usize), setup = setup_native_84343472ddcf5471)]
    #[bench::alternating(args = (10usize), setup = setup_native_84343472ddcf5471)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_84343472ddcf5471)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_84343472ddcf5471)]
    fn native_84343472ddcf5471(input: support::Input) -> usize {
        let result = native_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_84343472ddcf5471"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_84343472ddcf5471(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_84343472DDCF5471,
        GROUP_NAME,
        "count_rust_bfloat_b_84343472ddcf5471"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_84343472ddcf5471)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_84343472ddcf5471)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_84343472ddcf5471)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_84343472ddcf5471)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_84343472ddcf5471)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_84343472ddcf5471)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_84343472ddcf5471)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_84343472ddcf5471)]
    #[bench::space_run(args = (8usize), setup = setup_rust_84343472ddcf5471)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_84343472ddcf5471)]
    #[bench::alternating(args = (10usize), setup = setup_rust_84343472ddcf5471)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_84343472ddcf5471)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_84343472ddcf5471)]
    fn rust_84343472ddcf5471(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_84343472ddcf5471"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_84343472ddcf5471(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_84343472DDCF5471,
        GROUP_NAME,
        "count_rust_bfloat_b_84343472ddcf5471"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_84343472ddcf5471)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_84343472ddcf5471)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_84343472ddcf5471)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_84343472ddcf5471)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_84343472ddcf5471)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_84343472ddcf5471)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_84343472ddcf5471)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_84343472ddcf5471)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_84343472ddcf5471)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_84343472ddcf5471)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_84343472ddcf5471)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_84343472ddcf5471)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_84343472ddcf5471)]
    fn reference_84343472ddcf5471(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_84343472ddcf5471"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a10452cd586d5ebf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A10452CD586D5EBF,
        GROUP_NAME,
        "count_python_bminus_b_a10452cd586d5ebf"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a10452cd586d5ebf)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a10452cd586d5ebf)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a10452cd586d5ebf)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a10452cd586d5ebf)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a10452cd586d5ebf)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a10452cd586d5ebf)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a10452cd586d5ebf)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a10452cd586d5ebf)]
    #[bench::space_run(args = (8usize), setup = setup_native_a10452cd586d5ebf)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a10452cd586d5ebf)]
    #[bench::alternating(args = (10usize), setup = setup_native_a10452cd586d5ebf)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a10452cd586d5ebf)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a10452cd586d5ebf)]
    fn native_a10452cd586d5ebf(input: support::Input) -> usize {
        let result = native_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a10452cd586d5ebf"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a10452cd586d5ebf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A10452CD586D5EBF,
        GROUP_NAME,
        "count_rust_bminus_b_a10452cd586d5ebf"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a10452cd586d5ebf)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a10452cd586d5ebf)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a10452cd586d5ebf)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a10452cd586d5ebf)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a10452cd586d5ebf)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a10452cd586d5ebf)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a10452cd586d5ebf)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a10452cd586d5ebf)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a10452cd586d5ebf)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a10452cd586d5ebf)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a10452cd586d5ebf)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a10452cd586d5ebf)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a10452cd586d5ebf)]
    fn rust_a10452cd586d5ebf(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a10452cd586d5ebf"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a10452cd586d5ebf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A10452CD586D5EBF,
        GROUP_NAME,
        "count_rust_bminus_b_a10452cd586d5ebf"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a10452cd586d5ebf)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a10452cd586d5ebf)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a10452cd586d5ebf)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a10452cd586d5ebf)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a10452cd586d5ebf)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a10452cd586d5ebf)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a10452cd586d5ebf)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a10452cd586d5ebf)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a10452cd586d5ebf)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a10452cd586d5ebf)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a10452cd586d5ebf)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a10452cd586d5ebf)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a10452cd586d5ebf)]
    fn reference_a10452cd586d5ebf(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a10452cd586d5ebf"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c029a3f1c1c14b98(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_C029A3F1C1C14B98,
        GROUP_NAME,
        "count_python_bproduct_b_c029a3f1c1c14b98"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_c029a3f1c1c14b98)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c029a3f1c1c14b98)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c029a3f1c1c14b98)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c029a3f1c1c14b98)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c029a3f1c1c14b98)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c029a3f1c1c14b98)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c029a3f1c1c14b98)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c029a3f1c1c14b98)]
    #[bench::space_run(args = (8usize), setup = setup_native_c029a3f1c1c14b98)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c029a3f1c1c14b98)]
    #[bench::alternating(args = (10usize), setup = setup_native_c029a3f1c1c14b98)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c029a3f1c1c14b98)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c029a3f1c1c14b98)]
    fn native_c029a3f1c1c14b98(input: support::Input) -> usize {
        let result = native_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c029a3f1c1c14b98"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c029a3f1c1c14b98(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C029A3F1C1C14B98,
        GROUP_NAME,
        "count_rust_bproduct_b_c029a3f1c1c14b98"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c029a3f1c1c14b98)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c029a3f1c1c14b98)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c029a3f1c1c14b98)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c029a3f1c1c14b98)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c029a3f1c1c14b98)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c029a3f1c1c14b98)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c029a3f1c1c14b98)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c029a3f1c1c14b98)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c029a3f1c1c14b98)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c029a3f1c1c14b98)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c029a3f1c1c14b98)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c029a3f1c1c14b98)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c029a3f1c1c14b98)]
    fn rust_c029a3f1c1c14b98(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c029a3f1c1c14b98"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c029a3f1c1c14b98(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C029A3F1C1C14B98,
        GROUP_NAME,
        "count_rust_bproduct_b_c029a3f1c1c14b98"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c029a3f1c1c14b98)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c029a3f1c1c14b98)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c029a3f1c1c14b98)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c029a3f1c1c14b98)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c029a3f1c1c14b98)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c029a3f1c1c14b98)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c029a3f1c1c14b98)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c029a3f1c1c14b98)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c029a3f1c1c14b98)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c029a3f1c1c14b98)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c029a3f1c1c14b98)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c029a3f1c1c14b98)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c029a3f1c1c14b98)]
    fn reference_c029a3f1c1c14b98(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c029a3f1c1c14b98"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d23fc5e7818e9b4f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D23FC5E7818E9B4F,
        GROUP_NAME,
        "count_python_bminf_b_d23fc5e7818e9b4f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d23fc5e7818e9b4f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d23fc5e7818e9b4f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d23fc5e7818e9b4f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d23fc5e7818e9b4f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d23fc5e7818e9b4f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d23fc5e7818e9b4f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d23fc5e7818e9b4f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d23fc5e7818e9b4f)]
    #[bench::space_run(args = (8usize), setup = setup_native_d23fc5e7818e9b4f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d23fc5e7818e9b4f)]
    #[bench::alternating(args = (10usize), setup = setup_native_d23fc5e7818e9b4f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d23fc5e7818e9b4f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d23fc5e7818e9b4f)]
    fn native_d23fc5e7818e9b4f(input: support::Input) -> usize {
        let result = native_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d23fc5e7818e9b4f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d23fc5e7818e9b4f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D23FC5E7818E9B4F,
        GROUP_NAME,
        "count_rust_bminf_b_d23fc5e7818e9b4f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d23fc5e7818e9b4f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d23fc5e7818e9b4f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d23fc5e7818e9b4f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d23fc5e7818e9b4f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d23fc5e7818e9b4f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d23fc5e7818e9b4f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d23fc5e7818e9b4f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d23fc5e7818e9b4f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d23fc5e7818e9b4f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d23fc5e7818e9b4f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d23fc5e7818e9b4f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d23fc5e7818e9b4f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d23fc5e7818e9b4f)]
    fn rust_d23fc5e7818e9b4f(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d23fc5e7818e9b4f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d23fc5e7818e9b4f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D23FC5E7818E9B4F,
        GROUP_NAME,
        "count_rust_bminf_b_d23fc5e7818e9b4f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d23fc5e7818e9b4f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d23fc5e7818e9b4f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d23fc5e7818e9b4f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d23fc5e7818e9b4f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d23fc5e7818e9b4f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d23fc5e7818e9b4f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d23fc5e7818e9b4f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d23fc5e7818e9b4f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d23fc5e7818e9b4f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d23fc5e7818e9b4f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d23fc5e7818e9b4f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d23fc5e7818e9b4f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d23fc5e7818e9b4f)]
    fn reference_d23fc5e7818e9b4f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d23fc5e7818e9b4f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f25b7d1104681c3d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F25B7D1104681C3D,
        GROUP_NAME,
        "count_python_bexpand_b_f25b7d1104681c3d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f25b7d1104681c3d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f25b7d1104681c3d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f25b7d1104681c3d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f25b7d1104681c3d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f25b7d1104681c3d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f25b7d1104681c3d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f25b7d1104681c3d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f25b7d1104681c3d)]
    #[bench::space_run(args = (8usize), setup = setup_native_f25b7d1104681c3d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f25b7d1104681c3d)]
    #[bench::alternating(args = (10usize), setup = setup_native_f25b7d1104681c3d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f25b7d1104681c3d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f25b7d1104681c3d)]
    fn native_f25b7d1104681c3d(input: support::Input) -> usize {
        let result = native_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f25b7d1104681c3d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f25b7d1104681c3d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F25B7D1104681C3D,
        GROUP_NAME,
        "count_rust_bexpand_b_f25b7d1104681c3d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f25b7d1104681c3d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f25b7d1104681c3d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f25b7d1104681c3d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f25b7d1104681c3d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f25b7d1104681c3d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f25b7d1104681c3d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f25b7d1104681c3d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f25b7d1104681c3d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f25b7d1104681c3d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f25b7d1104681c3d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f25b7d1104681c3d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f25b7d1104681c3d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f25b7d1104681c3d)]
    fn rust_f25b7d1104681c3d(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f25b7d1104681c3d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f25b7d1104681c3d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F25B7D1104681C3D,
        GROUP_NAME,
        "count_rust_bexpand_b_f25b7d1104681c3d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f25b7d1104681c3d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f25b7d1104681c3d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f25b7d1104681c3d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f25b7d1104681c3d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f25b7d1104681c3d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f25b7d1104681c3d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f25b7d1104681c3d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f25b7d1104681c3d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f25b7d1104681c3d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f25b7d1104681c3d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f25b7d1104681c3d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f25b7d1104681c3d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f25b7d1104681c3d)]
    fn reference_f25b7d1104681c3d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f25b7d1104681c3d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_fb1a839f2f1c8ca1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_FB1A839F2F1C8CA1,
        GROUP_NAME,
        "count_python_bratsimp_b_fb1a839f2f1c8ca1"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_fb1a839f2f1c8ca1)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_fb1a839f2f1c8ca1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_fb1a839f2f1c8ca1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_fb1a839f2f1c8ca1)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_fb1a839f2f1c8ca1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_fb1a839f2f1c8ca1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_fb1a839f2f1c8ca1)]
    #[bench::zero_run(args = (7usize), setup = setup_native_fb1a839f2f1c8ca1)]
    #[bench::space_run(args = (8usize), setup = setup_native_fb1a839f2f1c8ca1)]
    #[bench::newline_run(args = (9usize), setup = setup_native_fb1a839f2f1c8ca1)]
    #[bench::alternating(args = (10usize), setup = setup_native_fb1a839f2f1c8ca1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_fb1a839f2f1c8ca1)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_fb1a839f2f1c8ca1)]
    fn native_fb1a839f2f1c8ca1(input: support::Input) -> usize {
        let result = native_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_fb1a839f2f1c8ca1"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_fb1a839f2f1c8ca1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_FB1A839F2F1C8CA1,
        GROUP_NAME,
        "count_rust_bratsimp_b_fb1a839f2f1c8ca1"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_fb1a839f2f1c8ca1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_fb1a839f2f1c8ca1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_fb1a839f2f1c8ca1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_fb1a839f2f1c8ca1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_fb1a839f2f1c8ca1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_fb1a839f2f1c8ca1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_fb1a839f2f1c8ca1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_fb1a839f2f1c8ca1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_fb1a839f2f1c8ca1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_fb1a839f2f1c8ca1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_fb1a839f2f1c8ca1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_fb1a839f2f1c8ca1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_fb1a839f2f1c8ca1)]
    fn rust_fb1a839f2f1c8ca1(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_fb1a839f2f1c8ca1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_fb1a839f2f1c8ca1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FB1A839F2F1C8CA1,
        GROUP_NAME,
        "count_rust_bratsimp_b_fb1a839f2f1c8ca1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_fb1a839f2f1c8ca1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_fb1a839f2f1c8ca1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_fb1a839f2f1c8ca1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_fb1a839f2f1c8ca1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_fb1a839f2f1c8ca1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_fb1a839f2f1c8ca1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_fb1a839f2f1c8ca1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_fb1a839f2f1c8ca1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_fb1a839f2f1c8ca1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_fb1a839f2f1c8ca1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_fb1a839f2f1c8ca1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_fb1a839f2f1c8ca1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_fb1a839f2f1c8ca1)]
    fn reference_fb1a839f2f1c8ca1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_fb1a839f2f1c8ca1"
        );
        std::hint::black_box(result)
    }
    fn setup_native_38d63951db1ab98d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_38D63951DB1AB98D,
        GROUP_NAME,
        "count_python_strict_aliasing_38d63951db1ab98d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_38d63951db1ab98d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_38d63951db1ab98d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_38d63951db1ab98d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_38d63951db1ab98d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_38d63951db1ab98d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_38d63951db1ab98d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_38d63951db1ab98d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_38d63951db1ab98d)]
    #[bench::space_run(args = (8usize), setup = setup_native_38d63951db1ab98d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_38d63951db1ab98d)]
    #[bench::alternating(args = (10usize), setup = setup_native_38d63951db1ab98d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_38d63951db1ab98d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_38d63951db1ab98d)]
    fn native_38d63951db1ab98d(input: support::Input) -> usize {
        let result = native_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_38d63951db1ab98d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_38d63951db1ab98d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_38D63951DB1AB98D,
        GROUP_NAME,
        "count_rust_strict_aliasing_38d63951db1ab98d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_38d63951db1ab98d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_38d63951db1ab98d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_38d63951db1ab98d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_38d63951db1ab98d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_38d63951db1ab98d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_38d63951db1ab98d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_38d63951db1ab98d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_38d63951db1ab98d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_38d63951db1ab98d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_38d63951db1ab98d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_38d63951db1ab98d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_38d63951db1ab98d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_38d63951db1ab98d)]
    fn rust_38d63951db1ab98d(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_38d63951db1ab98d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_38d63951db1ab98d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_38D63951DB1AB98D,
        GROUP_NAME,
        "count_rust_strict_aliasing_38d63951db1ab98d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_38d63951db1ab98d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_38d63951db1ab98d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_38d63951db1ab98d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_38d63951db1ab98d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_38d63951db1ab98d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_38d63951db1ab98d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_38d63951db1ab98d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_38d63951db1ab98d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_38d63951db1ab98d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_38d63951db1ab98d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_38d63951db1ab98d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_38d63951db1ab98d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_38d63951db1ab98d)]
    fn reference_38d63951db1ab98d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_38d63951db1ab98d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_fbd8822b82a5571d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_FBD8822B82A5571D,
        GROUP_NAME,
        "count_python_no_strict_aliasing_fbd8822b82a5571d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_fbd8822b82a5571d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_fbd8822b82a5571d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_fbd8822b82a5571d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_fbd8822b82a5571d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_fbd8822b82a5571d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_fbd8822b82a5571d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_fbd8822b82a5571d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_fbd8822b82a5571d)]
    #[bench::space_run(args = (8usize), setup = setup_native_fbd8822b82a5571d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_fbd8822b82a5571d)]
    #[bench::alternating(args = (10usize), setup = setup_native_fbd8822b82a5571d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_fbd8822b82a5571d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_fbd8822b82a5571d)]
    fn native_fbd8822b82a5571d(input: support::Input) -> usize {
        let result = native_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_fbd8822b82a5571d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_fbd8822b82a5571d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_FBD8822B82A5571D,
        GROUP_NAME,
        "count_rust_no_strict_aliasing_fbd8822b82a5571d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_fbd8822b82a5571d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_fbd8822b82a5571d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_fbd8822b82a5571d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_fbd8822b82a5571d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_fbd8822b82a5571d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_fbd8822b82a5571d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_fbd8822b82a5571d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_fbd8822b82a5571d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_fbd8822b82a5571d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_fbd8822b82a5571d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_fbd8822b82a5571d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_fbd8822b82a5571d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_fbd8822b82a5571d)]
    fn rust_fbd8822b82a5571d(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_fbd8822b82a5571d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_fbd8822b82a5571d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FBD8822B82A5571D,
        GROUP_NAME,
        "count_rust_no_strict_aliasing_fbd8822b82a5571d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_fbd8822b82a5571d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_fbd8822b82a5571d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_fbd8822b82a5571d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_fbd8822b82a5571d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_fbd8822b82a5571d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_fbd8822b82a5571d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_fbd8822b82a5571d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_fbd8822b82a5571d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_fbd8822b82a5571d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_fbd8822b82a5571d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_fbd8822b82a5571d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_fbd8822b82a5571d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_fbd8822b82a5571d)]
    fn reference_fbd8822b82a5571d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_fbd8822b82a5571d"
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
                criterion::BenchmarkId::new(RUST_5540552EBA630375.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5540552eba630375(regime);
                    bencher.iter(|| rust_5540552eba630375(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5540552EBA630375.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5540552eba630375(regime);
                    bencher.iter(|| reference_5540552eba630375(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D6292E5553B5231D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d6292e5553b5231d(regime);
                    bencher.iter(|| rust_d6292e5553b5231d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D6292E5553B5231D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d6292e5553b5231d(regime);
                    bencher.iter(|| reference_d6292e5553b5231d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DA8BAA4E2B479352.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_da8baa4e2b479352(regime);
                    bencher.iter(|| rust_da8baa4e2b479352(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DA8BAA4E2B479352.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_da8baa4e2b479352(regime);
                    bencher.iter(|| reference_da8baa4e2b479352(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_0F4A3344498DD2AB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_0f4a3344498dd2ab(regime);
                    bencher.iter(|| native_0f4a3344498dd2ab(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0F4A3344498DD2AB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0f4a3344498dd2ab(regime);
                    bencher.iter(|| rust_0f4a3344498dd2ab(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0F4A3344498DD2AB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0f4a3344498dd2ab(regime);
                    bencher.iter(|| reference_0f4a3344498dd2ab(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_35CBC50F62ED88AD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_35cbc50f62ed88ad(regime);
                    bencher.iter(|| native_35cbc50f62ed88ad(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_35CBC50F62ED88AD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_35cbc50f62ed88ad(regime);
                    bencher.iter(|| rust_35cbc50f62ed88ad(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_35CBC50F62ED88AD.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_35cbc50f62ed88ad(regime);
                    bencher.iter(|| reference_35cbc50f62ed88ad(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_6E311153A3E7E479.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_6e311153a3e7e479(regime);
                    bencher.iter(|| native_6e311153a3e7e479(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6E311153A3E7E479.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6e311153a3e7e479(regime);
                    bencher.iter(|| rust_6e311153a3e7e479(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6E311153A3E7E479.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6e311153a3e7e479(regime);
                    bencher.iter(|| reference_6e311153a3e7e479(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_EC45D9A34B66FC51.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ec45d9a34b66fc51(regime);
                    bencher.iter(|| native_ec45d9a34b66fc51(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_EC45D9A34B66FC51.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ec45d9a34b66fc51(regime);
                    bencher.iter(|| rust_ec45d9a34b66fc51(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_EC45D9A34B66FC51.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ec45d9a34b66fc51(regime);
                    bencher.iter(|| reference_ec45d9a34b66fc51(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_EFFAAF19EE92194E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_effaaf19ee92194e(regime);
                    bencher.iter(|| native_effaaf19ee92194e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_EFFAAF19EE92194E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_effaaf19ee92194e(regime);
                    bencher.iter(|| rust_effaaf19ee92194e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_EFFAAF19EE92194E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_effaaf19ee92194e(regime);
                    bencher.iter(|| reference_effaaf19ee92194e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_7DB9148B41759E65.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_7db9148b41759e65(regime);
                    bencher.iter(|| native_7db9148b41759e65(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7DB9148B41759E65.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7db9148b41759e65(regime);
                    bencher.iter(|| rust_7db9148b41759e65(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7DB9148B41759E65.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7db9148b41759e65(regime);
                    bencher.iter(|| reference_7db9148b41759e65(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_4F61BAE03F6290A7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_4f61bae03f6290a7(regime);
                    bencher.iter(|| native_4f61bae03f6290a7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4F61BAE03F6290A7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4f61bae03f6290a7(regime);
                    bencher.iter(|| rust_4f61bae03f6290a7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4F61BAE03F6290A7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4f61bae03f6290a7(regime);
                    bencher.iter(|| reference_4f61bae03f6290a7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_7A4717A731ABAC06.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_7a4717a731abac06(regime);
                    bencher.iter(|| native_7a4717a731abac06(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7A4717A731ABAC06.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7a4717a731abac06(regime);
                    bencher.iter(|| rust_7a4717a731abac06(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7A4717A731ABAC06.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7a4717a731abac06(regime);
                    bencher.iter(|| reference_7a4717a731abac06(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_83CAD813DE13C767.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_83cad813de13c767(regime);
                    bencher.iter(|| native_83cad813de13c767(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_83CAD813DE13C767.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_83cad813de13c767(regime);
                    bencher.iter(|| rust_83cad813de13c767(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_83CAD813DE13C767.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_83cad813de13c767(regime);
                    bencher.iter(|| reference_83cad813de13c767(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_84343472DDCF5471.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_84343472ddcf5471(regime);
                    bencher.iter(|| native_84343472ddcf5471(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_84343472DDCF5471.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_84343472ddcf5471(regime);
                    bencher.iter(|| rust_84343472ddcf5471(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_84343472DDCF5471.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_84343472ddcf5471(regime);
                    bencher.iter(|| reference_84343472ddcf5471(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A10452CD586D5EBF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a10452cd586d5ebf(regime);
                    bencher.iter(|| native_a10452cd586d5ebf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A10452CD586D5EBF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a10452cd586d5ebf(regime);
                    bencher.iter(|| rust_a10452cd586d5ebf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A10452CD586D5EBF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a10452cd586d5ebf(regime);
                    bencher.iter(|| reference_a10452cd586d5ebf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C029A3F1C1C14B98.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c029a3f1c1c14b98(regime);
                    bencher.iter(|| native_c029a3f1c1c14b98(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C029A3F1C1C14B98.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c029a3f1c1c14b98(regime);
                    bencher.iter(|| rust_c029a3f1c1c14b98(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C029A3F1C1C14B98.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c029a3f1c1c14b98(regime);
                    bencher.iter(|| reference_c029a3f1c1c14b98(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D23FC5E7818E9B4F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d23fc5e7818e9b4f(regime);
                    bencher.iter(|| native_d23fc5e7818e9b4f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D23FC5E7818E9B4F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d23fc5e7818e9b4f(regime);
                    bencher.iter(|| rust_d23fc5e7818e9b4f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D23FC5E7818E9B4F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d23fc5e7818e9b4f(regime);
                    bencher.iter(|| reference_d23fc5e7818e9b4f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F25B7D1104681C3D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f25b7d1104681c3d(regime);
                    bencher.iter(|| native_f25b7d1104681c3d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F25B7D1104681C3D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f25b7d1104681c3d(regime);
                    bencher.iter(|| rust_f25b7d1104681c3d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F25B7D1104681C3D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f25b7d1104681c3d(regime);
                    bencher.iter(|| reference_f25b7d1104681c3d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_FB1A839F2F1C8CA1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_fb1a839f2f1c8ca1(regime);
                    bencher.iter(|| native_fb1a839f2f1c8ca1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FB1A839F2F1C8CA1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_fb1a839f2f1c8ca1(regime);
                    bencher.iter(|| rust_fb1a839f2f1c8ca1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FB1A839F2F1C8CA1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_fb1a839f2f1c8ca1(regime);
                    bencher.iter(|| reference_fb1a839f2f1c8ca1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_38D63951DB1AB98D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_38d63951db1ab98d(regime);
                    bencher.iter(|| native_38d63951db1ab98d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_38D63951DB1AB98D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_38d63951db1ab98d(regime);
                    bencher.iter(|| rust_38d63951db1ab98d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_38D63951DB1AB98D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_38d63951db1ab98d(regime);
                    bencher.iter(|| reference_38d63951db1ab98d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_FBD8822B82A5571D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_fbd8822b82a5571d(regime);
                    bencher.iter(|| native_fbd8822b82a5571d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FBD8822B82A5571D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_fbd8822b82a5571d(regime);
                    bencher.iter(|| rust_fbd8822b82a5571d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FBD8822B82A5571D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_fbd8822b82a5571d(regime);
                    bencher.iter(|| reference_fbd8822b82a5571d(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [RUST_5540552EBA630375 , REFERENCE_5540552EBA630375 , RUST_D6292E5553B5231D , REFERENCE_D6292E5553B5231D , RUST_DA8BAA4E2B479352 , REFERENCE_DA8BAA4E2B479352 , NATIVE_0F4A3344498DD2AB , RUST_0F4A3344498DD2AB , REFERENCE_0F4A3344498DD2AB , NATIVE_35CBC50F62ED88AD , RUST_35CBC50F62ED88AD , REFERENCE_35CBC50F62ED88AD , NATIVE_6E311153A3E7E479 , RUST_6E311153A3E7E479 , REFERENCE_6E311153A3E7E479 , NATIVE_EC45D9A34B66FC51 , RUST_EC45D9A34B66FC51 , REFERENCE_EC45D9A34B66FC51 , NATIVE_EFFAAF19EE92194E , RUST_EFFAAF19EE92194E , REFERENCE_EFFAAF19EE92194E , NATIVE_7DB9148B41759E65 , RUST_7DB9148B41759E65 , REFERENCE_7DB9148B41759E65 , NATIVE_4F61BAE03F6290A7 , RUST_4F61BAE03F6290A7 , REFERENCE_4F61BAE03F6290A7 , NATIVE_7A4717A731ABAC06 , RUST_7A4717A731ABAC06 , REFERENCE_7A4717A731ABAC06 , NATIVE_83CAD813DE13C767 , RUST_83CAD813DE13C767 , REFERENCE_83CAD813DE13C767 , NATIVE_84343472DDCF5471 , RUST_84343472DDCF5471 , REFERENCE_84343472DDCF5471 , NATIVE_A10452CD586D5EBF , RUST_A10452CD586D5EBF , REFERENCE_A10452CD586D5EBF , NATIVE_C029A3F1C1C14B98 , RUST_C029A3F1C1C14B98 , REFERENCE_C029A3F1C1C14B98 , NATIVE_D23FC5E7818E9B4F , RUST_D23FC5E7818E9B4F , REFERENCE_D23FC5E7818E9B4F , NATIVE_F25B7D1104681C3D , RUST_F25B7D1104681C3D , REFERENCE_F25B7D1104681C3D , NATIVE_FB1A839F2F1C8CA1 , RUST_FB1A839F2F1C8CA1 , REFERENCE_FB1A839F2F1C8CA1 , NATIVE_38D63951DB1AB98D , RUST_38D63951DB1AB98D , REFERENCE_38D63951DB1AB98D , NATIVE_FBD8822B82A5571D , RUST_FBD8822B82A5571D , REFERENCE_FBD8822B82A5571D] , } , } ,);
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
