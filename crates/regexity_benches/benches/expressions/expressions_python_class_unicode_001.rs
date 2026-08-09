//! Count workloads for related python expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_python_class_unicode_001";
regexity::regex!(Native0, "[^()]", dialect = Python);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "[^()]", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(Native1, "[^-\\w\" .()]", dialect = Python);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "[^-\\w\" .()]", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(Native2, "[^a-z0-9._-]", dialect = Python);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, "[^a-z0-9._-]", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(Native3, "[\"'{}\\s]", dialect = Python);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Rust3, "[\"'{}\\s]", dialect = Rust);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(Native4, "[/\\s]", dialect = Python);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Rust4, "[/\\s]", dialect = Rust);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(Native5, "[\\d--0-9]", dialect = Python);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Rust5, "[\\d--0-9]", dialect = Rust);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(Native6, "[^0-9a-zA-Z\\-_.=(),/]", dialect = Python);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Rust6, "[^0-9a-zA-Z\\-_.=(),/]", dialect = Rust);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(Native7, "[^rwxXstugo]", dialect = Python);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Rust7, "[^rwxXstugo]", dialect = Rust);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(Native8, "[^A-Za-z0-9]", dialect = Python);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Rust8, "[^A-Za-z0-9]", dialect = Rust);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(Native9, "[^a-zA-Z\\d]", dialect = Python);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Rust9, "[^a-zA-Z\\d]", dialect = Rust);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(Native10, "[^a-z0-9$&+,/:;=?@.#%_\\\\|-]", dialect = Python);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Rust10, "[^a-z0-9$&+,/:;=?@.#%_\\\\|-]", dialect = Rust);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(Native11, "(?u)[^-\\w.]", dialect = Python);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Rust11, "(?u)[^-\\w.]", dialect = Rust);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(Native12, "[^a-zA-Z0-9_-]", dialect = Python);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Rust12, "[^a-zA-Z0-9_-]", dialect = Rust);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(Native13, "[\\ue000-\\ue0ff]", dialect = Python);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(Rust13, "[\\ue000-\\ue0ff]", dialect = Rust);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(Native14, "[\\u0080-\\uffff]", dialect = Python);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(Rust14, "[\\u0080-\\uffff]", dialect = Rust);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(Native15, "[^\\w\\s-]", dialect = Python);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Rust15, "[^\\w\\s-]", dialect = Rust);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
static ENTRIES: [support::Entry; 16usize] = [
    support::Entry {
        local: 0usize,
        index: 15279usize,
        id: "5c0823fd4fe77c46",
        pattern: "[^()]",
        engine: "Python re",
        url: "https://github.com/aswindas-c-v/BOOK_SPOT-ecommerce-Project/blob/cbfba61cb2036e1ead47b2fcac368386b84fb51e/env/Lib/site-packages/reportlab/pdfbase/pdfdoc.py#L552",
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
        index: 5877usize,
        id: "5cc64bc8013c183c",
        pattern: "[^-\\w\" .()]",
        engine: "Python re",
        url: "https://github.com/mitmproxy/mitmproxy/blob/2ac5b089d953585c66026a53f678270e094e48e5/mitmproxy/tools/web/app.py#L682",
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
        index: 6057usize,
        id: "6cbe5393bb97080f",
        pattern: "[^a-z0-9._-]",
        engine: "Python re",
        url: "https://github.com/huggingface/transformers/blob/6ec0f83563f56335d4227354614459a01d76ba0d/src/transformers/integrations/integration_utils.py#L951",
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
        index: 5333usize,
        id: "743396c583b99527",
        pattern: "[\"'{}\\s]",
        engine: "Python re",
        url: "https://github.com/scikit-learn/scikit-learn/blob/a456b324bc68cf86ef4394f36debe83d829fb124/sklearn/externals/_arff.py#L169",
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
        index: 14941usize,
        id: "7b7de5811c584f49",
        pattern: "[/\\s]",
        engine: "Python re",
        url: "https://github.com/charliegerard/Epoc.js/blob/e7a3d6c7d38269f8afc0f0129b4d25e05224e1b1/build/gyp-mac-tool#L157",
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
        index: 5674usize,
        id: "7bc9f5cc49c7cdd5",
        pattern: "[\\d--0-9]",
        engine: "Python re",
        url: "https://github.com/python/cpython/blob/e2118b0ac21191bfeecdc97758a87d88ffdda154/Lib/_strptime.py#L241",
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
        index: 5914usize,
        id: "83b2d90f9e6236d4",
        pattern: "[^0-9a-zA-Z\\-_.=(),/]",
        engine: "Python re",
        url: "https://github.com/mitmproxy/mitmproxy/blob/2ac5b089d953585c66026a53f678270e094e48e5/mitmproxy/addons/maplocal.py#L71",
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
        index: 6117usize,
        id: "9b33e183cc5af968",
        pattern: "[^rwxXstugo]",
        engine: "Python re",
        url: "https://github.com/ansible/ansible/blob/5cc09f98dd8510e8ac4be7d370d768dd1e281d34/lib/ansible/module_utils/common/file.py#L38",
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
        index: 5941usize,
        id: "a3a219ae0e6c61e1",
        pattern: "[^A-Za-z0-9]",
        engine: "Python re",
        url: "https://github.com/jupyter/jupyter_server/blob/14b40e6717b4093628a748fd46ca86570405bc70/jupyter_server/auth/identity.py#L35",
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
        index: 6106usize,
        id: "b260d1042c9c55f3",
        pattern: "[^a-zA-Z\\d]",
        engine: "Python re",
        url: "https://github.com/scrapy/scrapy/blob/eb778e639bef8a497264201f41bc61d014296820/scrapy/utils/template.py#L28",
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
        index: 6050usize,
        id: "b3ef55c0465cb7b4",
        pattern: "[^a-z0-9$&+,/:;=?@.#%_\\\\|-]",
        engine: "Python re",
        url: "https://github.com/python-poetry/poetry/blob/5370f1397073fb885f2ad80816d03fc07c81c978/src/poetry/repositories/link_sources/base.py#L58",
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
        index: 1754usize,
        id: "c30801f28dc7306e",
        pattern: "(?u)[^-\\w.]",
        engine: "Python re",
        url: "https://github.com/django/django/blob/0b40210e4808937a7c0922e8b7502bff4752faa3/django/utils/text.py#L275",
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
        index: 6098usize,
        id: "d9625dc75b7e52cd",
        pattern: "[^a-zA-Z0-9_-]",
        engine: "Python re",
        url: "https://github.com/sphinx-doc/sphinx/blob/e44a40eb2f810558ccd9da1425421270ccb81351/sphinx/util/osutil.py#L147",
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
        index: 5783usize,
        id: "ddbd88f42ae0d39c",
        pattern: "[\\ue000-\\ue0ff]",
        engine: "Python re",
        url: "https://github.com/mitmproxy/mitmproxy/blob/2ac5b089d953585c66026a53f678270e094e48e5/mitmproxy/utils/strutils.py#L280",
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
        index: 15448usize,
        id: "e33b11b946aa803a",
        pattern: "[\\u0080-\\uffff]",
        engine: "Python re",
        url: "https://github.com/GaoFCoding/AmadeusUI/blob/3d5a5c7e13ecc9d5df5fbe6f77569e1d3c8e6eee/renpy/python.py#L715",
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
        index: 6023usize,
        id: "f8669eb264d80076",
        pattern: "[^\\w\\s-]",
        engine: "Python re",
        url: "https://github.com/django/django/blob/0b40210e4808937a7c0922e8b7502bff4752faa3/django/utils/text.py#L482",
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
];
mod measurements {
    use super::*;
    fn setup_rust_5c0823fd4fe77c46(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5C0823FD4FE77C46,
        GROUP_NAME,
        "count_rust_pattern_5c0823fd4fe77c46"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5c0823fd4fe77c46)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5c0823fd4fe77c46)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5c0823fd4fe77c46)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5c0823fd4fe77c46)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5c0823fd4fe77c46)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5c0823fd4fe77c46)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5c0823fd4fe77c46)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5c0823fd4fe77c46)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5c0823fd4fe77c46)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5c0823fd4fe77c46)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5c0823fd4fe77c46)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5c0823fd4fe77c46)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5c0823fd4fe77c46)]
    fn rust_5c0823fd4fe77c46(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5c0823fd4fe77c46"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5c0823fd4fe77c46(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5C0823FD4FE77C46,
        GROUP_NAME,
        "count_rust_pattern_5c0823fd4fe77c46"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5c0823fd4fe77c46)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5c0823fd4fe77c46)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5c0823fd4fe77c46)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5c0823fd4fe77c46)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5c0823fd4fe77c46)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5c0823fd4fe77c46)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5c0823fd4fe77c46)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5c0823fd4fe77c46)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5c0823fd4fe77c46)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5c0823fd4fe77c46)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5c0823fd4fe77c46)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5c0823fd4fe77c46)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5c0823fd4fe77c46)]
    fn reference_5c0823fd4fe77c46(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5c0823fd4fe77c46"
        );
        std::hint::black_box(result)
    }
    fn setup_native_5cc64bc8013c183c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_5CC64BC8013C183C, GROUP_NAME, "count_python_w_5cc64bc8013c183c")]
    #[bench::empty(args = (0usize), setup = setup_native_5cc64bc8013c183c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_5cc64bc8013c183c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_5cc64bc8013c183c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_5cc64bc8013c183c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_5cc64bc8013c183c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_5cc64bc8013c183c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_5cc64bc8013c183c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_5cc64bc8013c183c)]
    #[bench::space_run(args = (8usize), setup = setup_native_5cc64bc8013c183c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_5cc64bc8013c183c)]
    #[bench::alternating(args = (10usize), setup = setup_native_5cc64bc8013c183c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_5cc64bc8013c183c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_5cc64bc8013c183c)]
    fn native_5cc64bc8013c183c(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_5cc64bc8013c183c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5cc64bc8013c183c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_5CC64BC8013C183C, GROUP_NAME, "count_rust_w_5cc64bc8013c183c")]
    #[bench::empty(args = (0usize), setup = setup_rust_5cc64bc8013c183c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5cc64bc8013c183c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5cc64bc8013c183c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5cc64bc8013c183c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5cc64bc8013c183c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5cc64bc8013c183c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5cc64bc8013c183c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5cc64bc8013c183c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5cc64bc8013c183c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5cc64bc8013c183c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5cc64bc8013c183c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5cc64bc8013c183c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5cc64bc8013c183c)]
    fn rust_5cc64bc8013c183c(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5cc64bc8013c183c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5cc64bc8013c183c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5CC64BC8013C183C,
        GROUP_NAME,
        "count_rust_w_5cc64bc8013c183c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5cc64bc8013c183c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5cc64bc8013c183c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5cc64bc8013c183c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5cc64bc8013c183c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5cc64bc8013c183c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5cc64bc8013c183c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5cc64bc8013c183c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5cc64bc8013c183c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5cc64bc8013c183c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5cc64bc8013c183c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5cc64bc8013c183c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5cc64bc8013c183c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5cc64bc8013c183c)]
    fn reference_5cc64bc8013c183c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5cc64bc8013c183c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6cbe5393bb97080f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6CBE5393BB97080F,
        GROUP_NAME,
        "count_rust_a_z0_9_6cbe5393bb97080f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6cbe5393bb97080f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6cbe5393bb97080f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6cbe5393bb97080f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6cbe5393bb97080f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6cbe5393bb97080f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6cbe5393bb97080f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6cbe5393bb97080f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6cbe5393bb97080f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6cbe5393bb97080f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6cbe5393bb97080f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6cbe5393bb97080f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6cbe5393bb97080f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6cbe5393bb97080f)]
    fn rust_6cbe5393bb97080f(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6cbe5393bb97080f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6cbe5393bb97080f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6CBE5393BB97080F,
        GROUP_NAME,
        "count_rust_a_z0_9_6cbe5393bb97080f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6cbe5393bb97080f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6cbe5393bb97080f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6cbe5393bb97080f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6cbe5393bb97080f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6cbe5393bb97080f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6cbe5393bb97080f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6cbe5393bb97080f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6cbe5393bb97080f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6cbe5393bb97080f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6cbe5393bb97080f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6cbe5393bb97080f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6cbe5393bb97080f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6cbe5393bb97080f)]
    fn reference_6cbe5393bb97080f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6cbe5393bb97080f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_743396c583b99527(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_743396C583B99527, GROUP_NAME, "count_python_s_743396c583b99527")]
    #[bench::empty(args = (0usize), setup = setup_native_743396c583b99527)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_743396c583b99527)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_743396c583b99527)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_743396c583b99527)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_743396c583b99527)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_743396c583b99527)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_743396c583b99527)]
    #[bench::zero_run(args = (7usize), setup = setup_native_743396c583b99527)]
    #[bench::space_run(args = (8usize), setup = setup_native_743396c583b99527)]
    #[bench::newline_run(args = (9usize), setup = setup_native_743396c583b99527)]
    #[bench::alternating(args = (10usize), setup = setup_native_743396c583b99527)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_743396c583b99527)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_743396c583b99527)]
    fn native_743396c583b99527(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_743396c583b99527"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_743396c583b99527(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_743396C583B99527, GROUP_NAME, "count_rust_s_743396c583b99527")]
    #[bench::empty(args = (0usize), setup = setup_rust_743396c583b99527)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_743396c583b99527)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_743396c583b99527)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_743396c583b99527)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_743396c583b99527)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_743396c583b99527)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_743396c583b99527)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_743396c583b99527)]
    #[bench::space_run(args = (8usize), setup = setup_rust_743396c583b99527)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_743396c583b99527)]
    #[bench::alternating(args = (10usize), setup = setup_rust_743396c583b99527)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_743396c583b99527)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_743396c583b99527)]
    fn rust_743396c583b99527(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_743396c583b99527"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_743396c583b99527(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_743396C583B99527,
        GROUP_NAME,
        "count_rust_s_743396c583b99527"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_743396c583b99527)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_743396c583b99527)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_743396c583b99527)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_743396c583b99527)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_743396c583b99527)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_743396c583b99527)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_743396c583b99527)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_743396c583b99527)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_743396c583b99527)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_743396c583b99527)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_743396c583b99527)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_743396c583b99527)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_743396c583b99527)]
    fn reference_743396c583b99527(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_743396c583b99527"
        );
        std::hint::black_box(result)
    }
    fn setup_native_7b7de5811c584f49(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_7B7DE5811C584F49, GROUP_NAME, "count_python_s_7b7de5811c584f49")]
    #[bench::empty(args = (0usize), setup = setup_native_7b7de5811c584f49)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_7b7de5811c584f49)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_7b7de5811c584f49)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_7b7de5811c584f49)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_7b7de5811c584f49)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_7b7de5811c584f49)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_7b7de5811c584f49)]
    #[bench::zero_run(args = (7usize), setup = setup_native_7b7de5811c584f49)]
    #[bench::space_run(args = (8usize), setup = setup_native_7b7de5811c584f49)]
    #[bench::newline_run(args = (9usize), setup = setup_native_7b7de5811c584f49)]
    #[bench::alternating(args = (10usize), setup = setup_native_7b7de5811c584f49)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_7b7de5811c584f49)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_7b7de5811c584f49)]
    fn native_7b7de5811c584f49(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_7b7de5811c584f49"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7b7de5811c584f49(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_7B7DE5811C584F49, GROUP_NAME, "count_rust_s_7b7de5811c584f49")]
    #[bench::empty(args = (0usize), setup = setup_rust_7b7de5811c584f49)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7b7de5811c584f49)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7b7de5811c584f49)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7b7de5811c584f49)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7b7de5811c584f49)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7b7de5811c584f49)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7b7de5811c584f49)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7b7de5811c584f49)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7b7de5811c584f49)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7b7de5811c584f49)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7b7de5811c584f49)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7b7de5811c584f49)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7b7de5811c584f49)]
    fn rust_7b7de5811c584f49(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7b7de5811c584f49"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7b7de5811c584f49(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7B7DE5811C584F49,
        GROUP_NAME,
        "count_rust_s_7b7de5811c584f49"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7b7de5811c584f49)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7b7de5811c584f49)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7b7de5811c584f49)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7b7de5811c584f49)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7b7de5811c584f49)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7b7de5811c584f49)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7b7de5811c584f49)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7b7de5811c584f49)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7b7de5811c584f49)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7b7de5811c584f49)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7b7de5811c584f49)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7b7de5811c584f49)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7b7de5811c584f49)]
    fn reference_7b7de5811c584f49(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7b7de5811c584f49"
        );
        std::hint::black_box(result)
    }
    fn setup_native_7bc9f5cc49c7cdd5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_7BC9F5CC49C7CDD5,
        GROUP_NAME,
        "count_python_d_0_9_7bc9f5cc49c7cdd5"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_7bc9f5cc49c7cdd5)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_7bc9f5cc49c7cdd5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_7bc9f5cc49c7cdd5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_7bc9f5cc49c7cdd5)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_7bc9f5cc49c7cdd5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_7bc9f5cc49c7cdd5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_7bc9f5cc49c7cdd5)]
    #[bench::zero_run(args = (7usize), setup = setup_native_7bc9f5cc49c7cdd5)]
    #[bench::space_run(args = (8usize), setup = setup_native_7bc9f5cc49c7cdd5)]
    #[bench::newline_run(args = (9usize), setup = setup_native_7bc9f5cc49c7cdd5)]
    #[bench::alternating(args = (10usize), setup = setup_native_7bc9f5cc49c7cdd5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_7bc9f5cc49c7cdd5)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_7bc9f5cc49c7cdd5)]
    fn native_7bc9f5cc49c7cdd5(input: support::Input) -> usize {
        let result = native_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_7bc9f5cc49c7cdd5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7bc9f5cc49c7cdd5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_7BC9F5CC49C7CDD5, GROUP_NAME, "count_rust_d_0_9_7bc9f5cc49c7cdd5")]
    #[bench::empty(args = (0usize), setup = setup_rust_7bc9f5cc49c7cdd5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7bc9f5cc49c7cdd5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7bc9f5cc49c7cdd5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7bc9f5cc49c7cdd5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7bc9f5cc49c7cdd5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7bc9f5cc49c7cdd5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7bc9f5cc49c7cdd5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7bc9f5cc49c7cdd5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7bc9f5cc49c7cdd5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7bc9f5cc49c7cdd5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7bc9f5cc49c7cdd5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7bc9f5cc49c7cdd5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7bc9f5cc49c7cdd5)]
    fn rust_7bc9f5cc49c7cdd5(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7bc9f5cc49c7cdd5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7bc9f5cc49c7cdd5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7BC9F5CC49C7CDD5,
        GROUP_NAME,
        "count_rust_d_0_9_7bc9f5cc49c7cdd5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7bc9f5cc49c7cdd5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7bc9f5cc49c7cdd5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7bc9f5cc49c7cdd5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7bc9f5cc49c7cdd5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7bc9f5cc49c7cdd5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7bc9f5cc49c7cdd5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7bc9f5cc49c7cdd5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7bc9f5cc49c7cdd5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7bc9f5cc49c7cdd5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7bc9f5cc49c7cdd5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7bc9f5cc49c7cdd5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7bc9f5cc49c7cdd5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7bc9f5cc49c7cdd5)]
    fn reference_7bc9f5cc49c7cdd5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7bc9f5cc49c7cdd5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_83b2d90f9e6236d4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_83B2D90F9E6236D4,
        GROUP_NAME,
        "count_rust_0_9a_za_z_83b2d90f9e6236d4"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_83b2d90f9e6236d4)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_83b2d90f9e6236d4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_83b2d90f9e6236d4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_83b2d90f9e6236d4)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_83b2d90f9e6236d4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_83b2d90f9e6236d4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_83b2d90f9e6236d4)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_83b2d90f9e6236d4)]
    #[bench::space_run(args = (8usize), setup = setup_rust_83b2d90f9e6236d4)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_83b2d90f9e6236d4)]
    #[bench::alternating(args = (10usize), setup = setup_rust_83b2d90f9e6236d4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_83b2d90f9e6236d4)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_83b2d90f9e6236d4)]
    fn rust_83b2d90f9e6236d4(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_83b2d90f9e6236d4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_83b2d90f9e6236d4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_83B2D90F9E6236D4,
        GROUP_NAME,
        "count_rust_0_9a_za_z_83b2d90f9e6236d4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_83b2d90f9e6236d4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_83b2d90f9e6236d4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_83b2d90f9e6236d4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_83b2d90f9e6236d4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_83b2d90f9e6236d4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_83b2d90f9e6236d4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_83b2d90f9e6236d4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_83b2d90f9e6236d4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_83b2d90f9e6236d4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_83b2d90f9e6236d4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_83b2d90f9e6236d4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_83b2d90f9e6236d4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_83b2d90f9e6236d4)]
    fn reference_83b2d90f9e6236d4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_83b2d90f9e6236d4"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9b33e183cc5af968(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9B33E183CC5AF968,
        GROUP_NAME,
        "count_rust_rwxxstugo_9b33e183cc5af968"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9b33e183cc5af968)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9b33e183cc5af968)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9b33e183cc5af968)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9b33e183cc5af968)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9b33e183cc5af968)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9b33e183cc5af968)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9b33e183cc5af968)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9b33e183cc5af968)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9b33e183cc5af968)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9b33e183cc5af968)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9b33e183cc5af968)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9b33e183cc5af968)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9b33e183cc5af968)]
    fn rust_9b33e183cc5af968(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9b33e183cc5af968"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9b33e183cc5af968(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9B33E183CC5AF968,
        GROUP_NAME,
        "count_rust_rwxxstugo_9b33e183cc5af968"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9b33e183cc5af968)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9b33e183cc5af968)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9b33e183cc5af968)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9b33e183cc5af968)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9b33e183cc5af968)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9b33e183cc5af968)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9b33e183cc5af968)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9b33e183cc5af968)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9b33e183cc5af968)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9b33e183cc5af968)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9b33e183cc5af968)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9b33e183cc5af968)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9b33e183cc5af968)]
    fn reference_9b33e183cc5af968(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9b33e183cc5af968"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a3a219ae0e6c61e1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A3A219AE0E6C61E1,
        GROUP_NAME,
        "count_rust_a_za_z0_9_a3a219ae0e6c61e1"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a3a219ae0e6c61e1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a3a219ae0e6c61e1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a3a219ae0e6c61e1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a3a219ae0e6c61e1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a3a219ae0e6c61e1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a3a219ae0e6c61e1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a3a219ae0e6c61e1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a3a219ae0e6c61e1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a3a219ae0e6c61e1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a3a219ae0e6c61e1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a3a219ae0e6c61e1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a3a219ae0e6c61e1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a3a219ae0e6c61e1)]
    fn rust_a3a219ae0e6c61e1(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a3a219ae0e6c61e1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a3a219ae0e6c61e1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A3A219AE0E6C61E1,
        GROUP_NAME,
        "count_rust_a_za_z0_9_a3a219ae0e6c61e1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a3a219ae0e6c61e1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a3a219ae0e6c61e1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a3a219ae0e6c61e1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a3a219ae0e6c61e1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a3a219ae0e6c61e1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a3a219ae0e6c61e1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a3a219ae0e6c61e1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a3a219ae0e6c61e1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a3a219ae0e6c61e1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a3a219ae0e6c61e1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a3a219ae0e6c61e1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a3a219ae0e6c61e1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a3a219ae0e6c61e1)]
    fn reference_a3a219ae0e6c61e1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a3a219ae0e6c61e1"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b260d1042c9c55f3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B260D1042C9C55F3,
        GROUP_NAME,
        "count_rust_a_za_z_d_b260d1042c9c55f3"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b260d1042c9c55f3)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b260d1042c9c55f3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b260d1042c9c55f3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b260d1042c9c55f3)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b260d1042c9c55f3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b260d1042c9c55f3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b260d1042c9c55f3)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b260d1042c9c55f3)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b260d1042c9c55f3)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b260d1042c9c55f3)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b260d1042c9c55f3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b260d1042c9c55f3)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b260d1042c9c55f3)]
    fn rust_b260d1042c9c55f3(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b260d1042c9c55f3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b260d1042c9c55f3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B260D1042C9C55F3,
        GROUP_NAME,
        "count_rust_a_za_z_d_b260d1042c9c55f3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b260d1042c9c55f3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b260d1042c9c55f3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b260d1042c9c55f3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b260d1042c9c55f3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b260d1042c9c55f3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b260d1042c9c55f3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b260d1042c9c55f3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b260d1042c9c55f3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b260d1042c9c55f3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b260d1042c9c55f3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b260d1042c9c55f3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b260d1042c9c55f3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b260d1042c9c55f3)]
    fn reference_b260d1042c9c55f3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b260d1042c9c55f3"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b3ef55c0465cb7b4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B3EF55C0465CB7B4,
        GROUP_NAME,
        "count_rust_a_z0_9_b3ef55c0465cb7b4"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b3ef55c0465cb7b4)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b3ef55c0465cb7b4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b3ef55c0465cb7b4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b3ef55c0465cb7b4)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b3ef55c0465cb7b4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b3ef55c0465cb7b4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b3ef55c0465cb7b4)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b3ef55c0465cb7b4)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b3ef55c0465cb7b4)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b3ef55c0465cb7b4)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b3ef55c0465cb7b4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b3ef55c0465cb7b4)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b3ef55c0465cb7b4)]
    fn rust_b3ef55c0465cb7b4(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b3ef55c0465cb7b4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b3ef55c0465cb7b4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B3EF55C0465CB7B4,
        GROUP_NAME,
        "count_rust_a_z0_9_b3ef55c0465cb7b4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b3ef55c0465cb7b4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b3ef55c0465cb7b4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b3ef55c0465cb7b4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b3ef55c0465cb7b4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b3ef55c0465cb7b4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b3ef55c0465cb7b4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b3ef55c0465cb7b4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b3ef55c0465cb7b4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b3ef55c0465cb7b4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b3ef55c0465cb7b4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b3ef55c0465cb7b4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b3ef55c0465cb7b4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b3ef55c0465cb7b4)]
    fn reference_b3ef55c0465cb7b4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b3ef55c0465cb7b4"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c30801f28dc7306e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_C30801F28DC7306E,
        GROUP_NAME,
        "count_python_u_w_c30801f28dc7306e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_c30801f28dc7306e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c30801f28dc7306e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c30801f28dc7306e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c30801f28dc7306e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c30801f28dc7306e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c30801f28dc7306e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c30801f28dc7306e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c30801f28dc7306e)]
    #[bench::space_run(args = (8usize), setup = setup_native_c30801f28dc7306e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c30801f28dc7306e)]
    #[bench::alternating(args = (10usize), setup = setup_native_c30801f28dc7306e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c30801f28dc7306e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c30801f28dc7306e)]
    fn native_c30801f28dc7306e(input: support::Input) -> usize {
        let result = native_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c30801f28dc7306e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c30801f28dc7306e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_C30801F28DC7306E, GROUP_NAME, "count_rust_u_w_c30801f28dc7306e")]
    #[bench::empty(args = (0usize), setup = setup_rust_c30801f28dc7306e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c30801f28dc7306e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c30801f28dc7306e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c30801f28dc7306e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c30801f28dc7306e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c30801f28dc7306e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c30801f28dc7306e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c30801f28dc7306e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c30801f28dc7306e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c30801f28dc7306e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c30801f28dc7306e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c30801f28dc7306e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c30801f28dc7306e)]
    fn rust_c30801f28dc7306e(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c30801f28dc7306e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c30801f28dc7306e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C30801F28DC7306E,
        GROUP_NAME,
        "count_rust_u_w_c30801f28dc7306e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c30801f28dc7306e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c30801f28dc7306e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c30801f28dc7306e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c30801f28dc7306e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c30801f28dc7306e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c30801f28dc7306e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c30801f28dc7306e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c30801f28dc7306e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c30801f28dc7306e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c30801f28dc7306e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c30801f28dc7306e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c30801f28dc7306e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c30801f28dc7306e)]
    fn reference_c30801f28dc7306e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c30801f28dc7306e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d9625dc75b7e52cd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D9625DC75B7E52CD,
        GROUP_NAME,
        "count_rust_a_za_z0_9_d9625dc75b7e52cd"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d9625dc75b7e52cd)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d9625dc75b7e52cd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d9625dc75b7e52cd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d9625dc75b7e52cd)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d9625dc75b7e52cd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d9625dc75b7e52cd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d9625dc75b7e52cd)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d9625dc75b7e52cd)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d9625dc75b7e52cd)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d9625dc75b7e52cd)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d9625dc75b7e52cd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d9625dc75b7e52cd)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d9625dc75b7e52cd)]
    fn rust_d9625dc75b7e52cd(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d9625dc75b7e52cd"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d9625dc75b7e52cd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D9625DC75B7E52CD,
        GROUP_NAME,
        "count_rust_a_za_z0_9_d9625dc75b7e52cd"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d9625dc75b7e52cd)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d9625dc75b7e52cd)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d9625dc75b7e52cd)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d9625dc75b7e52cd)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d9625dc75b7e52cd)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d9625dc75b7e52cd)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d9625dc75b7e52cd)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d9625dc75b7e52cd)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d9625dc75b7e52cd)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d9625dc75b7e52cd)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d9625dc75b7e52cd)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d9625dc75b7e52cd)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d9625dc75b7e52cd)]
    fn reference_d9625dc75b7e52cd(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d9625dc75b7e52cd"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ddbd88f42ae0d39c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_DDBD88F42AE0D39C,
        GROUP_NAME,
        "count_rust_ue000_ue0ff_ddbd88f42ae0d39c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ddbd88f42ae0d39c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ddbd88f42ae0d39c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ddbd88f42ae0d39c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ddbd88f42ae0d39c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ddbd88f42ae0d39c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ddbd88f42ae0d39c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ddbd88f42ae0d39c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ddbd88f42ae0d39c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ddbd88f42ae0d39c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ddbd88f42ae0d39c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ddbd88f42ae0d39c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ddbd88f42ae0d39c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ddbd88f42ae0d39c)]
    fn rust_ddbd88f42ae0d39c(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ddbd88f42ae0d39c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ddbd88f42ae0d39c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DDBD88F42AE0D39C,
        GROUP_NAME,
        "count_rust_ue000_ue0ff_ddbd88f42ae0d39c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ddbd88f42ae0d39c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ddbd88f42ae0d39c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ddbd88f42ae0d39c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ddbd88f42ae0d39c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ddbd88f42ae0d39c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ddbd88f42ae0d39c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ddbd88f42ae0d39c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ddbd88f42ae0d39c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ddbd88f42ae0d39c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ddbd88f42ae0d39c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ddbd88f42ae0d39c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ddbd88f42ae0d39c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ddbd88f42ae0d39c)]
    fn reference_ddbd88f42ae0d39c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ddbd88f42ae0d39c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e33b11b946aa803a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E33B11B946AA803A,
        GROUP_NAME,
        "count_rust_u0080_uffff_e33b11b946aa803a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e33b11b946aa803a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e33b11b946aa803a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e33b11b946aa803a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e33b11b946aa803a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e33b11b946aa803a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e33b11b946aa803a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e33b11b946aa803a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e33b11b946aa803a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e33b11b946aa803a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e33b11b946aa803a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e33b11b946aa803a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e33b11b946aa803a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e33b11b946aa803a)]
    fn rust_e33b11b946aa803a(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e33b11b946aa803a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e33b11b946aa803a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E33B11B946AA803A,
        GROUP_NAME,
        "count_rust_u0080_uffff_e33b11b946aa803a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e33b11b946aa803a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e33b11b946aa803a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e33b11b946aa803a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e33b11b946aa803a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e33b11b946aa803a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e33b11b946aa803a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e33b11b946aa803a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e33b11b946aa803a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e33b11b946aa803a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e33b11b946aa803a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e33b11b946aa803a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e33b11b946aa803a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e33b11b946aa803a)]
    fn reference_e33b11b946aa803a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e33b11b946aa803a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f8669eb264d80076(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F8669EB264D80076,
        GROUP_NAME,
        "count_python_w_s_f8669eb264d80076"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f8669eb264d80076)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f8669eb264d80076)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f8669eb264d80076)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f8669eb264d80076)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f8669eb264d80076)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f8669eb264d80076)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f8669eb264d80076)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f8669eb264d80076)]
    #[bench::space_run(args = (8usize), setup = setup_native_f8669eb264d80076)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f8669eb264d80076)]
    #[bench::alternating(args = (10usize), setup = setup_native_f8669eb264d80076)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f8669eb264d80076)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f8669eb264d80076)]
    fn native_f8669eb264d80076(input: support::Input) -> usize {
        let result = native_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f8669eb264d80076"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f8669eb264d80076(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_F8669EB264D80076, GROUP_NAME, "count_rust_w_s_f8669eb264d80076")]
    #[bench::empty(args = (0usize), setup = setup_rust_f8669eb264d80076)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f8669eb264d80076)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f8669eb264d80076)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f8669eb264d80076)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f8669eb264d80076)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f8669eb264d80076)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f8669eb264d80076)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f8669eb264d80076)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f8669eb264d80076)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f8669eb264d80076)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f8669eb264d80076)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f8669eb264d80076)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f8669eb264d80076)]
    fn rust_f8669eb264d80076(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f8669eb264d80076"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f8669eb264d80076(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F8669EB264D80076,
        GROUP_NAME,
        "count_rust_w_s_f8669eb264d80076"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f8669eb264d80076)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f8669eb264d80076)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f8669eb264d80076)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f8669eb264d80076)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f8669eb264d80076)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f8669eb264d80076)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f8669eb264d80076)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f8669eb264d80076)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f8669eb264d80076)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f8669eb264d80076)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f8669eb264d80076)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f8669eb264d80076)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f8669eb264d80076)]
    fn reference_f8669eb264d80076(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f8669eb264d80076"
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
                criterion::BenchmarkId::new(RUST_5C0823FD4FE77C46.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5c0823fd4fe77c46(regime);
                    bencher.iter(|| rust_5c0823fd4fe77c46(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5C0823FD4FE77C46.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5c0823fd4fe77c46(regime);
                    bencher.iter(|| reference_5c0823fd4fe77c46(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_5CC64BC8013C183C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_5cc64bc8013c183c(regime);
                    bencher.iter(|| native_5cc64bc8013c183c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5CC64BC8013C183C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5cc64bc8013c183c(regime);
                    bencher.iter(|| rust_5cc64bc8013c183c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5CC64BC8013C183C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5cc64bc8013c183c(regime);
                    bencher.iter(|| reference_5cc64bc8013c183c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6CBE5393BB97080F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6cbe5393bb97080f(regime);
                    bencher.iter(|| rust_6cbe5393bb97080f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6CBE5393BB97080F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6cbe5393bb97080f(regime);
                    bencher.iter(|| reference_6cbe5393bb97080f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_743396C583B99527.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_743396c583b99527(regime);
                    bencher.iter(|| native_743396c583b99527(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_743396C583B99527.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_743396c583b99527(regime);
                    bencher.iter(|| rust_743396c583b99527(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_743396C583B99527.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_743396c583b99527(regime);
                    bencher.iter(|| reference_743396c583b99527(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_7B7DE5811C584F49.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_7b7de5811c584f49(regime);
                    bencher.iter(|| native_7b7de5811c584f49(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7B7DE5811C584F49.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7b7de5811c584f49(regime);
                    bencher.iter(|| rust_7b7de5811c584f49(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7B7DE5811C584F49.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7b7de5811c584f49(regime);
                    bencher.iter(|| reference_7b7de5811c584f49(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_7BC9F5CC49C7CDD5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_7bc9f5cc49c7cdd5(regime);
                    bencher.iter(|| native_7bc9f5cc49c7cdd5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7BC9F5CC49C7CDD5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7bc9f5cc49c7cdd5(regime);
                    bencher.iter(|| rust_7bc9f5cc49c7cdd5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7BC9F5CC49C7CDD5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7bc9f5cc49c7cdd5(regime);
                    bencher.iter(|| reference_7bc9f5cc49c7cdd5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_83B2D90F9E6236D4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_83b2d90f9e6236d4(regime);
                    bencher.iter(|| rust_83b2d90f9e6236d4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_83B2D90F9E6236D4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_83b2d90f9e6236d4(regime);
                    bencher.iter(|| reference_83b2d90f9e6236d4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9B33E183CC5AF968.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9b33e183cc5af968(regime);
                    bencher.iter(|| rust_9b33e183cc5af968(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9B33E183CC5AF968.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9b33e183cc5af968(regime);
                    bencher.iter(|| reference_9b33e183cc5af968(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A3A219AE0E6C61E1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a3a219ae0e6c61e1(regime);
                    bencher.iter(|| rust_a3a219ae0e6c61e1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A3A219AE0E6C61E1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a3a219ae0e6c61e1(regime);
                    bencher.iter(|| reference_a3a219ae0e6c61e1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B260D1042C9C55F3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b260d1042c9c55f3(regime);
                    bencher.iter(|| rust_b260d1042c9c55f3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B260D1042C9C55F3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b260d1042c9c55f3(regime);
                    bencher.iter(|| reference_b260d1042c9c55f3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B3EF55C0465CB7B4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b3ef55c0465cb7b4(regime);
                    bencher.iter(|| rust_b3ef55c0465cb7b4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B3EF55C0465CB7B4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b3ef55c0465cb7b4(regime);
                    bencher.iter(|| reference_b3ef55c0465cb7b4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C30801F28DC7306E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c30801f28dc7306e(regime);
                    bencher.iter(|| native_c30801f28dc7306e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C30801F28DC7306E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c30801f28dc7306e(regime);
                    bencher.iter(|| rust_c30801f28dc7306e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C30801F28DC7306E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c30801f28dc7306e(regime);
                    bencher.iter(|| reference_c30801f28dc7306e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D9625DC75B7E52CD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d9625dc75b7e52cd(regime);
                    bencher.iter(|| rust_d9625dc75b7e52cd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D9625DC75B7E52CD.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d9625dc75b7e52cd(regime);
                    bencher.iter(|| reference_d9625dc75b7e52cd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DDBD88F42AE0D39C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ddbd88f42ae0d39c(regime);
                    bencher.iter(|| rust_ddbd88f42ae0d39c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DDBD88F42AE0D39C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ddbd88f42ae0d39c(regime);
                    bencher.iter(|| reference_ddbd88f42ae0d39c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E33B11B946AA803A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e33b11b946aa803a(regime);
                    bencher.iter(|| rust_e33b11b946aa803a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E33B11B946AA803A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e33b11b946aa803a(regime);
                    bencher.iter(|| reference_e33b11b946aa803a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F8669EB264D80076.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f8669eb264d80076(regime);
                    bencher.iter(|| native_f8669eb264d80076(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F8669EB264D80076.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f8669eb264d80076(regime);
                    bencher.iter(|| rust_f8669eb264d80076(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F8669EB264D80076.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f8669eb264d80076(regime);
                    bencher.iter(|| reference_f8669eb264d80076(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [RUST_5C0823FD4FE77C46 , REFERENCE_5C0823FD4FE77C46 , NATIVE_5CC64BC8013C183C , RUST_5CC64BC8013C183C , REFERENCE_5CC64BC8013C183C , RUST_6CBE5393BB97080F , REFERENCE_6CBE5393BB97080F , NATIVE_743396C583B99527 , RUST_743396C583B99527 , REFERENCE_743396C583B99527 , NATIVE_7B7DE5811C584F49 , RUST_7B7DE5811C584F49 , REFERENCE_7B7DE5811C584F49 , NATIVE_7BC9F5CC49C7CDD5 , RUST_7BC9F5CC49C7CDD5 , REFERENCE_7BC9F5CC49C7CDD5 , RUST_83B2D90F9E6236D4 , REFERENCE_83B2D90F9E6236D4 , RUST_9B33E183CC5AF968 , REFERENCE_9B33E183CC5AF968 , RUST_A3A219AE0E6C61E1 , REFERENCE_A3A219AE0E6C61E1 , RUST_B260D1042C9C55F3 , REFERENCE_B260D1042C9C55F3 , RUST_B3EF55C0465CB7B4 , REFERENCE_B3EF55C0465CB7B4 , NATIVE_C30801F28DC7306E , RUST_C30801F28DC7306E , REFERENCE_C30801F28DC7306E , RUST_D9625DC75B7E52CD , REFERENCE_D9625DC75B7E52CD , RUST_DDBD88F42AE0D39C , REFERENCE_DDBD88F42AE0D39C , RUST_E33B11B946AA803A , REFERENCE_E33B11B946AA803A , NATIVE_F8669EB264D80076 , RUST_F8669EB264D80076 , REFERENCE_F8669EB264D80076] , } , } ,);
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
