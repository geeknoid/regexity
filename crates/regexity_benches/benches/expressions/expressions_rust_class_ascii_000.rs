//! Count workloads for related rust expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_rust_class_ascii_000";
regexity::regex!(Native0, "([0-9])([a-z])", dialect = Rust);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Native1, "(?i)FAILED", dialect = Rust);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Native2, "(?i)removed", dialect = Rust);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Native3, "[0-9]\\.[0-9]", dialect = Rust);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Native4, "['\"]use memo['\"]", dialect = Rust);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Native5, "node_modules[\\\\/]", dialect = Rust);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Native6, "\\\\[nrtf]", dialect = Rust);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Native7, "jap[ao]n", dialect = Rust);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Native8, "jap[A-Z]n", dialect = Rust);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(
    Native9,
    "node_modules[/\\\\]@babel[/\\\\]runtime[/\\\\]",
    dialect = Rust
);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(
    Native10,
    "[\\x00-\\x08\\x0B\\x0C\\x0E-\\x1F\\x7F]",
    dialect = Rust
);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Native11, "[[:cntrl:]]", dialect = Rust);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Native12, "[|&;$`<>@]", dialect = Rust);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Native13, "[_ ]", dialect = Rust);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(Native14, "[/^*]", dialect = Rust);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(Native15, "[\n\r\t]", dialect = Rust);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Native16, "[-\\[\\]\\\\/{}()*+?.^$|]", dialect = Rust);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(Native17, "[.!?]", dialect = Rust);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(Native18, "[|&;$`<>]", dialect = Rust);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(Native19, "[ \t\n&();<>|\\\"'`$/]", dialect = Rust);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(Native20, "[/#?:]", dialect = Rust);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
static ENTRIES: [support::Entry; 21usize] = [
    support::Entry {
        local: 0usize,
        index: 14757usize,
        id: "2fb362de801dcfbd",
        pattern: "([0-9])([a-z])",
        engine: "Rust regex",
        url: "https://github.com/akmathur1/Kiku-/blob/cd500ae0f50757d97935d37cc0a43f12261dffc6/src/normalize.rs#L555",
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
        index: 14726usize,
        id: "b02b756a31df1cbf",
        pattern: "(?i)FAILED",
        engine: "Rust regex",
        url: "https://github.com/webosbrew/ares-cli-rs/blob/bb5ce08e8d7ae2dd9a136f521f0a73cd81e4acee/ares-install/src/install.rs#L261",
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
        index: 14729usize,
        id: "63b0193c621a3bba",
        pattern: "(?i)removed",
        engine: "Rust regex",
        url: "https://github.com/webosbrew/ares-cli-rs/blob/bb5ce08e8d7ae2dd9a136f521f0a73cd81e4acee/ares-install/src/install.rs#L265",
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
        index: 5496usize,
        id: "16f4b393ac35748f",
        pattern: "[0-9]\\.[0-9]",
        engine: "Rust regex",
        url: "https://github.com/monkslc/hyperpolyglot/blob/a55a3b58eaed09b4314ef93d78e50a80cfec36f4/src/detectors/interpreters.rs#L54",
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
        index: 14178usize,
        id: "954a5f0c6ae50f2e",
        pattern: "['\"]use memo['\"]",
        engine: "Rust regex",
        url: "https://github.com/vercel/next.js/blob/7421a868ad7eb878efcaa27cbc280b39e72ed757/crates/next-core/src/next_shared/webpack_rules/babel.rs#L210",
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
        index: 13588usize,
        id: "7a1e31480196d640",
        pattern: "node_modules[\\\\/]",
        engine: "Rust regex",
        url: "https://github.com/web-infra-dev/rspack/blob/19f07b50cccabb05ec3eae47c79fb4d0a6889d11/crates/rspack_loader_swc/src/rsc_transforms/react_server_components.rs#L28",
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
        index: 7521usize,
        id: "8dbe8d3ebd47d78b",
        pattern: "\\\\[nrtf]",
        engine: "Rust regex",
        url: "https://github.com/medialab/xan/blob/60a89e5e2644400dec0f227f0d75ef3962ef92ed/src/util.rs#L507",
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
    support::Entry {
        local: 7usize,
        index: 14258usize,
        id: "25873356d7245556",
        pattern: "jap[ao]n",
        engine: "Rust regex",
        url: "https://github.com/quickwit-oss/tantivy/blob/7b0e97a0b6d311af92da8f1e187982201964c684/src/query/regex_query.rs#L160",
        dialect: "rust",
        native: Some(native_count_7),
        rust: Some(native_count_7),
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
        index: 14259usize,
        id: "481830cc51033234",
        pattern: "jap[A-Z]n",
        engine: "Rust regex",
        url: "https://github.com/quickwit-oss/tantivy/blob/7b0e97a0b6d311af92da8f1e187982201964c684/src/query/regex_query.rs#L161",
        dialect: "rust",
        native: Some(native_count_8),
        rust: Some(native_count_8),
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
        index: 14401usize,
        id: "f24e6d81ba3cf51c",
        pattern: "node_modules[/\\\\]@babel[/\\\\]runtime[/\\\\]",
        engine: "Rust regex",
        url: "https://github.com/Aloys7878/ROYAL-MIX-/blob/1ab0ab6779e24a00996644e7d4ed5484e6a0dbc8/rspack/crates/binding/src/handle_externals.rs#L55",
        dialect: "rust",
        native: Some(native_count_9),
        rust: Some(native_count_9),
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
        index: 14024usize,
        id: "16245bede53526d5",
        pattern: "[\\x00-\\x08\\x0B\\x0C\\x0E-\\x1F\\x7F]",
        engine: "Rust regex",
        url: "https://github.com/rtk-ai/rtk/blob/a93d63b9b99fbbdded5ce22cb83b9bc032b5b2a5/src/cmds/php/utils.rs#L9",
        dialect: "rust",
        native: Some(native_count_10),
        rust: Some(native_count_10),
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
        index: 14306usize,
        id: "2568c30bcb018938",
        pattern: "[[:cntrl:]]",
        engine: "Rust regex",
        url: "https://github.com/kanidm/kanidm/blob/6666b8f692d3c176d8854d44e8af7236409aa65d/server/lib/src/value.rs#L120",
        dialect: "rust",
        native: Some(native_count_11),
        rust: Some(native_count_11),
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
        index: 14324usize,
        id: "5cf1788cea1e442c",
        pattern: "[|&;$`<>@]",
        engine: "Rust regex",
        url: "https://github.com/aannoo/hcom/blob/79ebde134c4d29b5ba64e5c9839a12bedb7ee125/src/identity.rs#L22",
        dialect: "rust",
        native: Some(native_count_12),
        rust: Some(native_count_12),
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
        index: 14582usize,
        id: "5f567166691875d0",
        pattern: "[_ ]",
        engine: "Rust regex",
        url: "https://github.com/codacy-open-source-projects-scans/kubewarden-controller/blob/5c240aca888f4f64cc824ad004bdd63eb44b14eb/crates/policy-server/src/profiling.rs#L20",
        dialect: "rust",
        native: Some(native_count_13),
        rust: Some(native_count_13),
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
        index: 14491usize,
        id: "6852938110f704e2",
        pattern: "[/^*]",
        engine: "Rust regex",
        url: "https://github.com/brave/adblock-rust/blob/2b7ebab7bd59c4d1a470adb5a6624b35a7d8236a/src/filters/network.rs#L734",
        dialect: "rust",
        native: Some(native_count_14),
        rust: Some(native_count_14),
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
        index: 14304usize,
        id: "7e71e74b978b2fb5",
        pattern: "[\n\r\t]",
        engine: "Rust regex",
        url: "https://github.com/kanidm/kanidm/blob/6666b8f692d3c176d8854d44e8af7236409aa65d/server/lib/src/value.rs#L107",
        dialect: "rust",
        native: Some(native_count_15),
        rust: Some(native_count_15),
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
        index: 5434usize,
        id: "7ee4be06c6c3ddd8",
        pattern: "[-\\[\\]\\\\/{}()*+?.^$|]",
        engine: "Rust regex",
        url: "https://github.com/web-infra-dev/rspack/blob/19f07b50cccabb05ec3eae47c79fb4d0a6889d11/crates/rspack_util/src/lib.rs#L110",
        dialect: "rust",
        native: Some(native_count_16),
        rust: Some(native_count_16),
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
        index: 14284usize,
        id: "aaa4f07818fa13ef",
        pattern: "[.!?]",
        engine: "Rust regex",
        url: "https://github.com/xberg-io/xberg/blob/3025e8cbb22bd653443428a4ac352489a7f9b831/crates/xberg/src/text/quality.rs#L66",
        dialect: "rust",
        native: Some(native_count_17),
        rust: Some(native_count_17),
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
        index: 14323usize,
        id: "be019f9bb0808b5a",
        pattern: "[|&;$`<>]",
        engine: "Rust regex",
        url: "https://github.com/aannoo/hcom/blob/79ebde134c4d29b5ba64e5c9839a12bedb7ee125/src/identity.rs#L18",
        dialect: "rust",
        native: Some(native_count_18),
        rust: Some(native_count_18),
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
        index: 14289usize,
        id: "d12cf071c1de2bc6",
        pattern: "[ \t\n&();<>|\\\"'`$/]",
        engine: "Rust regex",
        url: "https://github.com/atuinsh/atuin/blob/e34b9dd1b7e7213cd27c9b4b882cc8bc550a5b22/crates/atuin/src/command/client/dotfiles/alias.rs#L59",
        dialect: "rust",
        native: Some(native_count_19),
        rust: Some(native_count_19),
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
        local: 20usize,
        index: 14203usize,
        id: "db33a91ceca0df14",
        pattern: "[/#?:]",
        engine: "Rust regex",
        url: "https://github.com/vercel/next.js/blob/7421a868ad7eb878efcaa27cbc280b39e72ed757/turbopack/crates/turbopack-core/src/ident.rs#L402",
        dialect: "rust",
        native: Some(native_count_20),
        rust: Some(native_count_20),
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
    fn setup_native_2fb362de801dcfbd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_2FB362DE801DCFBD,
        GROUP_NAME,
        "count_rust_0_9_a_z_2fb362de801dcfbd"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_2fb362de801dcfbd)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_2fb362de801dcfbd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_2fb362de801dcfbd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_2fb362de801dcfbd)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_2fb362de801dcfbd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_2fb362de801dcfbd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_2fb362de801dcfbd)]
    #[bench::zero_run(args = (7usize), setup = setup_native_2fb362de801dcfbd)]
    #[bench::space_run(args = (8usize), setup = setup_native_2fb362de801dcfbd)]
    #[bench::newline_run(args = (9usize), setup = setup_native_2fb362de801dcfbd)]
    #[bench::alternating(args = (10usize), setup = setup_native_2fb362de801dcfbd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_2fb362de801dcfbd)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_2fb362de801dcfbd)]
    fn native_2fb362de801dcfbd(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_2fb362de801dcfbd"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2fb362de801dcfbd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2FB362DE801DCFBD,
        GROUP_NAME,
        "count_rust_0_9_a_z_2fb362de801dcfbd"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2fb362de801dcfbd)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2fb362de801dcfbd)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2fb362de801dcfbd)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2fb362de801dcfbd)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2fb362de801dcfbd)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2fb362de801dcfbd)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2fb362de801dcfbd)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2fb362de801dcfbd)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2fb362de801dcfbd)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2fb362de801dcfbd)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2fb362de801dcfbd)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2fb362de801dcfbd)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2fb362de801dcfbd)]
    fn reference_2fb362de801dcfbd(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2fb362de801dcfbd"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b02b756a31df1cbf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B02B756A31DF1CBF,
        GROUP_NAME,
        "count_rust_i_failed_b02b756a31df1cbf"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b02b756a31df1cbf)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b02b756a31df1cbf)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b02b756a31df1cbf)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b02b756a31df1cbf)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b02b756a31df1cbf)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b02b756a31df1cbf)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b02b756a31df1cbf)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b02b756a31df1cbf)]
    #[bench::space_run(args = (8usize), setup = setup_native_b02b756a31df1cbf)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b02b756a31df1cbf)]
    #[bench::alternating(args = (10usize), setup = setup_native_b02b756a31df1cbf)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b02b756a31df1cbf)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b02b756a31df1cbf)]
    fn native_b02b756a31df1cbf(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b02b756a31df1cbf"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b02b756a31df1cbf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B02B756A31DF1CBF,
        GROUP_NAME,
        "count_rust_i_failed_b02b756a31df1cbf"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b02b756a31df1cbf)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b02b756a31df1cbf)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b02b756a31df1cbf)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b02b756a31df1cbf)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b02b756a31df1cbf)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b02b756a31df1cbf)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b02b756a31df1cbf)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b02b756a31df1cbf)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b02b756a31df1cbf)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b02b756a31df1cbf)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b02b756a31df1cbf)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b02b756a31df1cbf)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b02b756a31df1cbf)]
    fn reference_b02b756a31df1cbf(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b02b756a31df1cbf"
        );
        std::hint::black_box(result)
    }
    fn setup_native_63b0193c621a3bba(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_63B0193C621A3BBA,
        GROUP_NAME,
        "count_rust_i_removed_63b0193c621a3bba"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_63b0193c621a3bba)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_63b0193c621a3bba)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_63b0193c621a3bba)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_63b0193c621a3bba)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_63b0193c621a3bba)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_63b0193c621a3bba)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_63b0193c621a3bba)]
    #[bench::zero_run(args = (7usize), setup = setup_native_63b0193c621a3bba)]
    #[bench::space_run(args = (8usize), setup = setup_native_63b0193c621a3bba)]
    #[bench::newline_run(args = (9usize), setup = setup_native_63b0193c621a3bba)]
    #[bench::alternating(args = (10usize), setup = setup_native_63b0193c621a3bba)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_63b0193c621a3bba)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_63b0193c621a3bba)]
    fn native_63b0193c621a3bba(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_63b0193c621a3bba"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_63b0193c621a3bba(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_63B0193C621A3BBA,
        GROUP_NAME,
        "count_rust_i_removed_63b0193c621a3bba"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_63b0193c621a3bba)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_63b0193c621a3bba)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_63b0193c621a3bba)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_63b0193c621a3bba)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_63b0193c621a3bba)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_63b0193c621a3bba)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_63b0193c621a3bba)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_63b0193c621a3bba)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_63b0193c621a3bba)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_63b0193c621a3bba)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_63b0193c621a3bba)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_63b0193c621a3bba)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_63b0193c621a3bba)]
    fn reference_63b0193c621a3bba(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_63b0193c621a3bba"
        );
        std::hint::black_box(result)
    }
    fn setup_native_16f4b393ac35748f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_16F4B393AC35748F,
        GROUP_NAME,
        "count_rust_0_9_0_9_16f4b393ac35748f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_16f4b393ac35748f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_16f4b393ac35748f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_16f4b393ac35748f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_16f4b393ac35748f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_16f4b393ac35748f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_16f4b393ac35748f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_16f4b393ac35748f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_16f4b393ac35748f)]
    #[bench::space_run(args = (8usize), setup = setup_native_16f4b393ac35748f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_16f4b393ac35748f)]
    #[bench::alternating(args = (10usize), setup = setup_native_16f4b393ac35748f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_16f4b393ac35748f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_16f4b393ac35748f)]
    fn native_16f4b393ac35748f(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_16f4b393ac35748f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_16f4b393ac35748f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_16F4B393AC35748F,
        GROUP_NAME,
        "count_rust_0_9_0_9_16f4b393ac35748f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_16f4b393ac35748f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_16f4b393ac35748f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_16f4b393ac35748f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_16f4b393ac35748f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_16f4b393ac35748f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_16f4b393ac35748f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_16f4b393ac35748f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_16f4b393ac35748f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_16f4b393ac35748f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_16f4b393ac35748f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_16f4b393ac35748f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_16f4b393ac35748f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_16f4b393ac35748f)]
    fn reference_16f4b393ac35748f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_16f4b393ac35748f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_954a5f0c6ae50f2e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_954A5F0C6AE50F2E,
        GROUP_NAME,
        "count_rust_use_memo_954a5f0c6ae50f2e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_954a5f0c6ae50f2e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_954a5f0c6ae50f2e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_954a5f0c6ae50f2e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_954a5f0c6ae50f2e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_954a5f0c6ae50f2e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_954a5f0c6ae50f2e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_954a5f0c6ae50f2e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_954a5f0c6ae50f2e)]
    #[bench::space_run(args = (8usize), setup = setup_native_954a5f0c6ae50f2e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_954a5f0c6ae50f2e)]
    #[bench::alternating(args = (10usize), setup = setup_native_954a5f0c6ae50f2e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_954a5f0c6ae50f2e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_954a5f0c6ae50f2e)]
    fn native_954a5f0c6ae50f2e(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_954a5f0c6ae50f2e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_954a5f0c6ae50f2e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_954A5F0C6AE50F2E,
        GROUP_NAME,
        "count_rust_use_memo_954a5f0c6ae50f2e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_954a5f0c6ae50f2e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_954a5f0c6ae50f2e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_954a5f0c6ae50f2e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_954a5f0c6ae50f2e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_954a5f0c6ae50f2e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_954a5f0c6ae50f2e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_954a5f0c6ae50f2e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_954a5f0c6ae50f2e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_954a5f0c6ae50f2e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_954a5f0c6ae50f2e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_954a5f0c6ae50f2e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_954a5f0c6ae50f2e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_954a5f0c6ae50f2e)]
    fn reference_954a5f0c6ae50f2e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_954a5f0c6ae50f2e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_7a1e31480196d640(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_7A1E31480196D640,
        GROUP_NAME,
        "count_rust_node_modules_7a1e31480196d640"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_7a1e31480196d640)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_7a1e31480196d640)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_7a1e31480196d640)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_7a1e31480196d640)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_7a1e31480196d640)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_7a1e31480196d640)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_7a1e31480196d640)]
    #[bench::zero_run(args = (7usize), setup = setup_native_7a1e31480196d640)]
    #[bench::space_run(args = (8usize), setup = setup_native_7a1e31480196d640)]
    #[bench::newline_run(args = (9usize), setup = setup_native_7a1e31480196d640)]
    #[bench::alternating(args = (10usize), setup = setup_native_7a1e31480196d640)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_7a1e31480196d640)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_7a1e31480196d640)]
    fn native_7a1e31480196d640(input: support::Input) -> usize {
        let result = native_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_7a1e31480196d640"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7a1e31480196d640(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7A1E31480196D640,
        GROUP_NAME,
        "count_rust_node_modules_7a1e31480196d640"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7a1e31480196d640)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7a1e31480196d640)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7a1e31480196d640)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7a1e31480196d640)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7a1e31480196d640)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7a1e31480196d640)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7a1e31480196d640)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7a1e31480196d640)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7a1e31480196d640)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7a1e31480196d640)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7a1e31480196d640)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7a1e31480196d640)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7a1e31480196d640)]
    fn reference_7a1e31480196d640(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7a1e31480196d640"
        );
        std::hint::black_box(result)
    }
    fn setup_native_8dbe8d3ebd47d78b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_8DBE8D3EBD47D78B,
        GROUP_NAME,
        "count_rust_nrtf_8dbe8d3ebd47d78b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_8dbe8d3ebd47d78b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_8dbe8d3ebd47d78b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_8dbe8d3ebd47d78b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_8dbe8d3ebd47d78b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_8dbe8d3ebd47d78b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_8dbe8d3ebd47d78b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_8dbe8d3ebd47d78b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_8dbe8d3ebd47d78b)]
    #[bench::space_run(args = (8usize), setup = setup_native_8dbe8d3ebd47d78b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_8dbe8d3ebd47d78b)]
    #[bench::alternating(args = (10usize), setup = setup_native_8dbe8d3ebd47d78b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_8dbe8d3ebd47d78b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_8dbe8d3ebd47d78b)]
    fn native_8dbe8d3ebd47d78b(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_8dbe8d3ebd47d78b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8dbe8d3ebd47d78b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8DBE8D3EBD47D78B,
        GROUP_NAME,
        "count_rust_nrtf_8dbe8d3ebd47d78b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8dbe8d3ebd47d78b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8dbe8d3ebd47d78b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8dbe8d3ebd47d78b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8dbe8d3ebd47d78b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8dbe8d3ebd47d78b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8dbe8d3ebd47d78b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8dbe8d3ebd47d78b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8dbe8d3ebd47d78b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8dbe8d3ebd47d78b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8dbe8d3ebd47d78b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8dbe8d3ebd47d78b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8dbe8d3ebd47d78b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8dbe8d3ebd47d78b)]
    fn reference_8dbe8d3ebd47d78b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8dbe8d3ebd47d78b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_25873356d7245556(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_25873356D7245556,
        GROUP_NAME,
        "count_rust_jap_ao_n_25873356d7245556"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_25873356d7245556)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_25873356d7245556)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_25873356d7245556)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_25873356d7245556)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_25873356d7245556)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_25873356d7245556)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_25873356d7245556)]
    #[bench::zero_run(args = (7usize), setup = setup_native_25873356d7245556)]
    #[bench::space_run(args = (8usize), setup = setup_native_25873356d7245556)]
    #[bench::newline_run(args = (9usize), setup = setup_native_25873356d7245556)]
    #[bench::alternating(args = (10usize), setup = setup_native_25873356d7245556)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_25873356d7245556)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_25873356d7245556)]
    fn native_25873356d7245556(input: support::Input) -> usize {
        let result = native_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_25873356d7245556"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_25873356d7245556(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_25873356D7245556,
        GROUP_NAME,
        "count_rust_jap_ao_n_25873356d7245556"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_25873356d7245556)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_25873356d7245556)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_25873356d7245556)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_25873356d7245556)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_25873356d7245556)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_25873356d7245556)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_25873356d7245556)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_25873356d7245556)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_25873356d7245556)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_25873356d7245556)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_25873356d7245556)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_25873356d7245556)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_25873356d7245556)]
    fn reference_25873356d7245556(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_25873356d7245556"
        );
        std::hint::black_box(result)
    }
    fn setup_native_481830cc51033234(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_481830CC51033234,
        GROUP_NAME,
        "count_rust_jap_a_z_n_481830cc51033234"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_481830cc51033234)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_481830cc51033234)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_481830cc51033234)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_481830cc51033234)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_481830cc51033234)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_481830cc51033234)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_481830cc51033234)]
    #[bench::zero_run(args = (7usize), setup = setup_native_481830cc51033234)]
    #[bench::space_run(args = (8usize), setup = setup_native_481830cc51033234)]
    #[bench::newline_run(args = (9usize), setup = setup_native_481830cc51033234)]
    #[bench::alternating(args = (10usize), setup = setup_native_481830cc51033234)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_481830cc51033234)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_481830cc51033234)]
    fn native_481830cc51033234(input: support::Input) -> usize {
        let result = native_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_481830cc51033234"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_481830cc51033234(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_481830CC51033234,
        GROUP_NAME,
        "count_rust_jap_a_z_n_481830cc51033234"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_481830cc51033234)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_481830cc51033234)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_481830cc51033234)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_481830cc51033234)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_481830cc51033234)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_481830cc51033234)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_481830cc51033234)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_481830cc51033234)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_481830cc51033234)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_481830cc51033234)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_481830cc51033234)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_481830cc51033234)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_481830cc51033234)]
    fn reference_481830cc51033234(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_481830cc51033234"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f24e6d81ba3cf51c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F24E6D81BA3CF51C,
        GROUP_NAME,
        "count_rust_node_modules_babel_runtime_f24e6d81ba3cf51c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f24e6d81ba3cf51c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f24e6d81ba3cf51c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f24e6d81ba3cf51c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f24e6d81ba3cf51c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f24e6d81ba3cf51c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f24e6d81ba3cf51c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f24e6d81ba3cf51c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f24e6d81ba3cf51c)]
    #[bench::space_run(args = (8usize), setup = setup_native_f24e6d81ba3cf51c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f24e6d81ba3cf51c)]
    #[bench::alternating(args = (10usize), setup = setup_native_f24e6d81ba3cf51c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f24e6d81ba3cf51c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f24e6d81ba3cf51c)]
    fn native_f24e6d81ba3cf51c(input: support::Input) -> usize {
        let result = native_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f24e6d81ba3cf51c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f24e6d81ba3cf51c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F24E6D81BA3CF51C,
        GROUP_NAME,
        "count_rust_node_modules_babel_runtime_f24e6d81ba3cf51c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f24e6d81ba3cf51c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f24e6d81ba3cf51c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f24e6d81ba3cf51c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f24e6d81ba3cf51c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f24e6d81ba3cf51c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f24e6d81ba3cf51c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f24e6d81ba3cf51c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f24e6d81ba3cf51c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f24e6d81ba3cf51c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f24e6d81ba3cf51c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f24e6d81ba3cf51c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f24e6d81ba3cf51c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f24e6d81ba3cf51c)]
    fn reference_f24e6d81ba3cf51c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f24e6d81ba3cf51c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_16245bede53526d5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_16245BEDE53526D5,
        GROUP_NAME,
        "count_rust_x00_x08_x0b_x0c_16245bede53526d5"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_16245bede53526d5)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_16245bede53526d5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_16245bede53526d5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_16245bede53526d5)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_16245bede53526d5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_16245bede53526d5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_16245bede53526d5)]
    #[bench::zero_run(args = (7usize), setup = setup_native_16245bede53526d5)]
    #[bench::space_run(args = (8usize), setup = setup_native_16245bede53526d5)]
    #[bench::newline_run(args = (9usize), setup = setup_native_16245bede53526d5)]
    #[bench::alternating(args = (10usize), setup = setup_native_16245bede53526d5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_16245bede53526d5)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_16245bede53526d5)]
    fn native_16245bede53526d5(input: support::Input) -> usize {
        let result = native_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_16245bede53526d5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_16245bede53526d5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_16245BEDE53526D5,
        GROUP_NAME,
        "count_rust_x00_x08_x0b_x0c_16245bede53526d5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_16245bede53526d5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_16245bede53526d5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_16245bede53526d5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_16245bede53526d5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_16245bede53526d5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_16245bede53526d5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_16245bede53526d5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_16245bede53526d5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_16245bede53526d5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_16245bede53526d5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_16245bede53526d5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_16245bede53526d5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_16245bede53526d5)]
    fn reference_16245bede53526d5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_16245bede53526d5"
        );
        std::hint::black_box(result)
    }
    fn setup_native_2568c30bcb018938(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_2568C30BCB018938,
        GROUP_NAME,
        "count_rust_cntrl_2568c30bcb018938"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_2568c30bcb018938)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_2568c30bcb018938)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_2568c30bcb018938)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_2568c30bcb018938)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_2568c30bcb018938)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_2568c30bcb018938)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_2568c30bcb018938)]
    #[bench::zero_run(args = (7usize), setup = setup_native_2568c30bcb018938)]
    #[bench::space_run(args = (8usize), setup = setup_native_2568c30bcb018938)]
    #[bench::newline_run(args = (9usize), setup = setup_native_2568c30bcb018938)]
    #[bench::alternating(args = (10usize), setup = setup_native_2568c30bcb018938)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_2568c30bcb018938)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_2568c30bcb018938)]
    fn native_2568c30bcb018938(input: support::Input) -> usize {
        let result = native_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_2568c30bcb018938"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2568c30bcb018938(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2568C30BCB018938,
        GROUP_NAME,
        "count_rust_cntrl_2568c30bcb018938"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2568c30bcb018938)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2568c30bcb018938)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2568c30bcb018938)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2568c30bcb018938)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2568c30bcb018938)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2568c30bcb018938)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2568c30bcb018938)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2568c30bcb018938)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2568c30bcb018938)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2568c30bcb018938)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2568c30bcb018938)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2568c30bcb018938)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2568c30bcb018938)]
    fn reference_2568c30bcb018938(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2568c30bcb018938"
        );
        std::hint::black_box(result)
    }
    fn setup_native_5cf1788cea1e442c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_5CF1788CEA1E442C,
        GROUP_NAME,
        "count_rust_pattern_5cf1788cea1e442c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_5cf1788cea1e442c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_5cf1788cea1e442c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_5cf1788cea1e442c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_5cf1788cea1e442c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_5cf1788cea1e442c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_5cf1788cea1e442c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_5cf1788cea1e442c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_5cf1788cea1e442c)]
    #[bench::space_run(args = (8usize), setup = setup_native_5cf1788cea1e442c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_5cf1788cea1e442c)]
    #[bench::alternating(args = (10usize), setup = setup_native_5cf1788cea1e442c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_5cf1788cea1e442c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_5cf1788cea1e442c)]
    fn native_5cf1788cea1e442c(input: support::Input) -> usize {
        let result = native_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_5cf1788cea1e442c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5cf1788cea1e442c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5CF1788CEA1E442C,
        GROUP_NAME,
        "count_rust_pattern_5cf1788cea1e442c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5cf1788cea1e442c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5cf1788cea1e442c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5cf1788cea1e442c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5cf1788cea1e442c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5cf1788cea1e442c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5cf1788cea1e442c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5cf1788cea1e442c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5cf1788cea1e442c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5cf1788cea1e442c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5cf1788cea1e442c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5cf1788cea1e442c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5cf1788cea1e442c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5cf1788cea1e442c)]
    fn reference_5cf1788cea1e442c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5cf1788cea1e442c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_5f567166691875d0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_5F567166691875D0,
        GROUP_NAME,
        "count_rust_pattern_5f567166691875d0"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_5f567166691875d0)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_5f567166691875d0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_5f567166691875d0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_5f567166691875d0)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_5f567166691875d0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_5f567166691875d0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_5f567166691875d0)]
    #[bench::zero_run(args = (7usize), setup = setup_native_5f567166691875d0)]
    #[bench::space_run(args = (8usize), setup = setup_native_5f567166691875d0)]
    #[bench::newline_run(args = (9usize), setup = setup_native_5f567166691875d0)]
    #[bench::alternating(args = (10usize), setup = setup_native_5f567166691875d0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_5f567166691875d0)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_5f567166691875d0)]
    fn native_5f567166691875d0(input: support::Input) -> usize {
        let result = native_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_5f567166691875d0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5f567166691875d0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5F567166691875D0,
        GROUP_NAME,
        "count_rust_pattern_5f567166691875d0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5f567166691875d0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5f567166691875d0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5f567166691875d0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5f567166691875d0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5f567166691875d0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5f567166691875d0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5f567166691875d0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5f567166691875d0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5f567166691875d0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5f567166691875d0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5f567166691875d0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5f567166691875d0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5f567166691875d0)]
    fn reference_5f567166691875d0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5f567166691875d0"
        );
        std::hint::black_box(result)
    }
    fn setup_native_6852938110f704e2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_6852938110F704E2,
        GROUP_NAME,
        "count_rust_pattern_6852938110f704e2"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_6852938110f704e2)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_6852938110f704e2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_6852938110f704e2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_6852938110f704e2)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_6852938110f704e2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_6852938110f704e2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_6852938110f704e2)]
    #[bench::zero_run(args = (7usize), setup = setup_native_6852938110f704e2)]
    #[bench::space_run(args = (8usize), setup = setup_native_6852938110f704e2)]
    #[bench::newline_run(args = (9usize), setup = setup_native_6852938110f704e2)]
    #[bench::alternating(args = (10usize), setup = setup_native_6852938110f704e2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_6852938110f704e2)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_6852938110f704e2)]
    fn native_6852938110f704e2(input: support::Input) -> usize {
        let result = native_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_6852938110f704e2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6852938110f704e2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6852938110F704E2,
        GROUP_NAME,
        "count_rust_pattern_6852938110f704e2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6852938110f704e2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6852938110f704e2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6852938110f704e2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6852938110f704e2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6852938110f704e2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6852938110f704e2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6852938110f704e2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6852938110f704e2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6852938110f704e2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6852938110f704e2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6852938110f704e2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6852938110f704e2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6852938110f704e2)]
    fn reference_6852938110f704e2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6852938110f704e2"
        );
        std::hint::black_box(result)
    }
    fn setup_native_7e71e74b978b2fb5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_7E71E74B978B2FB5,
        GROUP_NAME,
        "count_rust_pattern_7e71e74b978b2fb5"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_7e71e74b978b2fb5)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_7e71e74b978b2fb5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_7e71e74b978b2fb5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_7e71e74b978b2fb5)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_7e71e74b978b2fb5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_7e71e74b978b2fb5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_7e71e74b978b2fb5)]
    #[bench::zero_run(args = (7usize), setup = setup_native_7e71e74b978b2fb5)]
    #[bench::space_run(args = (8usize), setup = setup_native_7e71e74b978b2fb5)]
    #[bench::newline_run(args = (9usize), setup = setup_native_7e71e74b978b2fb5)]
    #[bench::alternating(args = (10usize), setup = setup_native_7e71e74b978b2fb5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_7e71e74b978b2fb5)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_7e71e74b978b2fb5)]
    fn native_7e71e74b978b2fb5(input: support::Input) -> usize {
        let result = native_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_7e71e74b978b2fb5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7e71e74b978b2fb5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7E71E74B978B2FB5,
        GROUP_NAME,
        "count_rust_pattern_7e71e74b978b2fb5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7e71e74b978b2fb5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7e71e74b978b2fb5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7e71e74b978b2fb5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7e71e74b978b2fb5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7e71e74b978b2fb5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7e71e74b978b2fb5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7e71e74b978b2fb5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7e71e74b978b2fb5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7e71e74b978b2fb5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7e71e74b978b2fb5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7e71e74b978b2fb5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7e71e74b978b2fb5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7e71e74b978b2fb5)]
    fn reference_7e71e74b978b2fb5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7e71e74b978b2fb5"
        );
        std::hint::black_box(result)
    }
    fn setup_native_7ee4be06c6c3ddd8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_7EE4BE06C6C3DDD8,
        GROUP_NAME,
        "count_rust_pattern_7ee4be06c6c3ddd8"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_7ee4be06c6c3ddd8)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_7ee4be06c6c3ddd8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_7ee4be06c6c3ddd8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_7ee4be06c6c3ddd8)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_7ee4be06c6c3ddd8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_7ee4be06c6c3ddd8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_7ee4be06c6c3ddd8)]
    #[bench::zero_run(args = (7usize), setup = setup_native_7ee4be06c6c3ddd8)]
    #[bench::space_run(args = (8usize), setup = setup_native_7ee4be06c6c3ddd8)]
    #[bench::newline_run(args = (9usize), setup = setup_native_7ee4be06c6c3ddd8)]
    #[bench::alternating(args = (10usize), setup = setup_native_7ee4be06c6c3ddd8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_7ee4be06c6c3ddd8)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_7ee4be06c6c3ddd8)]
    fn native_7ee4be06c6c3ddd8(input: support::Input) -> usize {
        let result = native_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_7ee4be06c6c3ddd8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7ee4be06c6c3ddd8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7EE4BE06C6C3DDD8,
        GROUP_NAME,
        "count_rust_pattern_7ee4be06c6c3ddd8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7ee4be06c6c3ddd8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7ee4be06c6c3ddd8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7ee4be06c6c3ddd8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7ee4be06c6c3ddd8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7ee4be06c6c3ddd8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7ee4be06c6c3ddd8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7ee4be06c6c3ddd8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7ee4be06c6c3ddd8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7ee4be06c6c3ddd8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7ee4be06c6c3ddd8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7ee4be06c6c3ddd8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7ee4be06c6c3ddd8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7ee4be06c6c3ddd8)]
    fn reference_7ee4be06c6c3ddd8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7ee4be06c6c3ddd8"
        );
        std::hint::black_box(result)
    }
    fn setup_native_aaa4f07818fa13ef(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_AAA4F07818FA13EF,
        GROUP_NAME,
        "count_rust_pattern_aaa4f07818fa13ef"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_aaa4f07818fa13ef)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_aaa4f07818fa13ef)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_aaa4f07818fa13ef)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_aaa4f07818fa13ef)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_aaa4f07818fa13ef)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_aaa4f07818fa13ef)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_aaa4f07818fa13ef)]
    #[bench::zero_run(args = (7usize), setup = setup_native_aaa4f07818fa13ef)]
    #[bench::space_run(args = (8usize), setup = setup_native_aaa4f07818fa13ef)]
    #[bench::newline_run(args = (9usize), setup = setup_native_aaa4f07818fa13ef)]
    #[bench::alternating(args = (10usize), setup = setup_native_aaa4f07818fa13ef)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_aaa4f07818fa13ef)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_aaa4f07818fa13ef)]
    fn native_aaa4f07818fa13ef(input: support::Input) -> usize {
        let result = native_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_aaa4f07818fa13ef"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_aaa4f07818fa13ef(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_AAA4F07818FA13EF,
        GROUP_NAME,
        "count_rust_pattern_aaa4f07818fa13ef"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_aaa4f07818fa13ef)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_aaa4f07818fa13ef)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_aaa4f07818fa13ef)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_aaa4f07818fa13ef)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_aaa4f07818fa13ef)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_aaa4f07818fa13ef)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_aaa4f07818fa13ef)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_aaa4f07818fa13ef)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_aaa4f07818fa13ef)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_aaa4f07818fa13ef)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_aaa4f07818fa13ef)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_aaa4f07818fa13ef)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_aaa4f07818fa13ef)]
    fn reference_aaa4f07818fa13ef(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_aaa4f07818fa13ef"
        );
        std::hint::black_box(result)
    }
    fn setup_native_be019f9bb0808b5a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_BE019F9BB0808B5A,
        GROUP_NAME,
        "count_rust_pattern_be019f9bb0808b5a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_be019f9bb0808b5a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_be019f9bb0808b5a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_be019f9bb0808b5a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_be019f9bb0808b5a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_be019f9bb0808b5a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_be019f9bb0808b5a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_be019f9bb0808b5a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_be019f9bb0808b5a)]
    #[bench::space_run(args = (8usize), setup = setup_native_be019f9bb0808b5a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_be019f9bb0808b5a)]
    #[bench::alternating(args = (10usize), setup = setup_native_be019f9bb0808b5a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_be019f9bb0808b5a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_be019f9bb0808b5a)]
    fn native_be019f9bb0808b5a(input: support::Input) -> usize {
        let result = native_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_be019f9bb0808b5a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_be019f9bb0808b5a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BE019F9BB0808B5A,
        GROUP_NAME,
        "count_rust_pattern_be019f9bb0808b5a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_be019f9bb0808b5a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_be019f9bb0808b5a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_be019f9bb0808b5a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_be019f9bb0808b5a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_be019f9bb0808b5a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_be019f9bb0808b5a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_be019f9bb0808b5a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_be019f9bb0808b5a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_be019f9bb0808b5a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_be019f9bb0808b5a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_be019f9bb0808b5a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_be019f9bb0808b5a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_be019f9bb0808b5a)]
    fn reference_be019f9bb0808b5a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_be019f9bb0808b5a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d12cf071c1de2bc6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D12CF071C1DE2BC6,
        GROUP_NAME,
        "count_rust_pattern_d12cf071c1de2bc6"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d12cf071c1de2bc6)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d12cf071c1de2bc6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d12cf071c1de2bc6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d12cf071c1de2bc6)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d12cf071c1de2bc6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d12cf071c1de2bc6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d12cf071c1de2bc6)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d12cf071c1de2bc6)]
    #[bench::space_run(args = (8usize), setup = setup_native_d12cf071c1de2bc6)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d12cf071c1de2bc6)]
    #[bench::alternating(args = (10usize), setup = setup_native_d12cf071c1de2bc6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d12cf071c1de2bc6)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d12cf071c1de2bc6)]
    fn native_d12cf071c1de2bc6(input: support::Input) -> usize {
        let result = native_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d12cf071c1de2bc6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d12cf071c1de2bc6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D12CF071C1DE2BC6,
        GROUP_NAME,
        "count_rust_pattern_d12cf071c1de2bc6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d12cf071c1de2bc6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d12cf071c1de2bc6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d12cf071c1de2bc6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d12cf071c1de2bc6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d12cf071c1de2bc6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d12cf071c1de2bc6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d12cf071c1de2bc6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d12cf071c1de2bc6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d12cf071c1de2bc6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d12cf071c1de2bc6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d12cf071c1de2bc6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d12cf071c1de2bc6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d12cf071c1de2bc6)]
    fn reference_d12cf071c1de2bc6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d12cf071c1de2bc6"
        );
        std::hint::black_box(result)
    }
    fn setup_native_db33a91ceca0df14(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_DB33A91CECA0DF14,
        GROUP_NAME,
        "count_rust_pattern_db33a91ceca0df14"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_db33a91ceca0df14)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_db33a91ceca0df14)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_db33a91ceca0df14)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_db33a91ceca0df14)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_db33a91ceca0df14)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_db33a91ceca0df14)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_db33a91ceca0df14)]
    #[bench::zero_run(args = (7usize), setup = setup_native_db33a91ceca0df14)]
    #[bench::space_run(args = (8usize), setup = setup_native_db33a91ceca0df14)]
    #[bench::newline_run(args = (9usize), setup = setup_native_db33a91ceca0df14)]
    #[bench::alternating(args = (10usize), setup = setup_native_db33a91ceca0df14)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_db33a91ceca0df14)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_db33a91ceca0df14)]
    fn native_db33a91ceca0df14(input: support::Input) -> usize {
        let result = native_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_db33a91ceca0df14"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_db33a91ceca0df14(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DB33A91CECA0DF14,
        GROUP_NAME,
        "count_rust_pattern_db33a91ceca0df14"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_db33a91ceca0df14)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_db33a91ceca0df14)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_db33a91ceca0df14)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_db33a91ceca0df14)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_db33a91ceca0df14)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_db33a91ceca0df14)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_db33a91ceca0df14)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_db33a91ceca0df14)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_db33a91ceca0df14)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_db33a91ceca0df14)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_db33a91ceca0df14)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_db33a91ceca0df14)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_db33a91ceca0df14)]
    fn reference_db33a91ceca0df14(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_db33a91ceca0df14"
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
                criterion::BenchmarkId::new(NATIVE_2FB362DE801DCFBD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_2fb362de801dcfbd(regime);
                    bencher.iter(|| native_2fb362de801dcfbd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2FB362DE801DCFBD.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2fb362de801dcfbd(regime);
                    bencher.iter(|| reference_2fb362de801dcfbd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B02B756A31DF1CBF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b02b756a31df1cbf(regime);
                    bencher.iter(|| native_b02b756a31df1cbf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B02B756A31DF1CBF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b02b756a31df1cbf(regime);
                    bencher.iter(|| reference_b02b756a31df1cbf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_63B0193C621A3BBA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_63b0193c621a3bba(regime);
                    bencher.iter(|| native_63b0193c621a3bba(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_63B0193C621A3BBA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_63b0193c621a3bba(regime);
                    bencher.iter(|| reference_63b0193c621a3bba(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_16F4B393AC35748F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_16f4b393ac35748f(regime);
                    bencher.iter(|| native_16f4b393ac35748f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_16F4B393AC35748F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_16f4b393ac35748f(regime);
                    bencher.iter(|| reference_16f4b393ac35748f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_954A5F0C6AE50F2E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_954a5f0c6ae50f2e(regime);
                    bencher.iter(|| native_954a5f0c6ae50f2e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_954A5F0C6AE50F2E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_954a5f0c6ae50f2e(regime);
                    bencher.iter(|| reference_954a5f0c6ae50f2e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_7A1E31480196D640.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_7a1e31480196d640(regime);
                    bencher.iter(|| native_7a1e31480196d640(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7A1E31480196D640.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7a1e31480196d640(regime);
                    bencher.iter(|| reference_7a1e31480196d640(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_8DBE8D3EBD47D78B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_8dbe8d3ebd47d78b(regime);
                    bencher.iter(|| native_8dbe8d3ebd47d78b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8DBE8D3EBD47D78B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8dbe8d3ebd47d78b(regime);
                    bencher.iter(|| reference_8dbe8d3ebd47d78b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_25873356D7245556.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_25873356d7245556(regime);
                    bencher.iter(|| native_25873356d7245556(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_25873356D7245556.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_25873356d7245556(regime);
                    bencher.iter(|| reference_25873356d7245556(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_481830CC51033234.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_481830cc51033234(regime);
                    bencher.iter(|| native_481830cc51033234(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_481830CC51033234.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_481830cc51033234(regime);
                    bencher.iter(|| reference_481830cc51033234(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F24E6D81BA3CF51C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f24e6d81ba3cf51c(regime);
                    bencher.iter(|| native_f24e6d81ba3cf51c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F24E6D81BA3CF51C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f24e6d81ba3cf51c(regime);
                    bencher.iter(|| reference_f24e6d81ba3cf51c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_16245BEDE53526D5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_16245bede53526d5(regime);
                    bencher.iter(|| native_16245bede53526d5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_16245BEDE53526D5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_16245bede53526d5(regime);
                    bencher.iter(|| reference_16245bede53526d5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_2568C30BCB018938.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_2568c30bcb018938(regime);
                    bencher.iter(|| native_2568c30bcb018938(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2568C30BCB018938.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2568c30bcb018938(regime);
                    bencher.iter(|| reference_2568c30bcb018938(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_5CF1788CEA1E442C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_5cf1788cea1e442c(regime);
                    bencher.iter(|| native_5cf1788cea1e442c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5CF1788CEA1E442C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5cf1788cea1e442c(regime);
                    bencher.iter(|| reference_5cf1788cea1e442c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_5F567166691875D0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_5f567166691875d0(regime);
                    bencher.iter(|| native_5f567166691875d0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5F567166691875D0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5f567166691875d0(regime);
                    bencher.iter(|| reference_5f567166691875d0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_6852938110F704E2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_6852938110f704e2(regime);
                    bencher.iter(|| native_6852938110f704e2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6852938110F704E2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6852938110f704e2(regime);
                    bencher.iter(|| reference_6852938110f704e2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_7E71E74B978B2FB5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_7e71e74b978b2fb5(regime);
                    bencher.iter(|| native_7e71e74b978b2fb5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7E71E74B978B2FB5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7e71e74b978b2fb5(regime);
                    bencher.iter(|| reference_7e71e74b978b2fb5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_7EE4BE06C6C3DDD8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_7ee4be06c6c3ddd8(regime);
                    bencher.iter(|| native_7ee4be06c6c3ddd8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7EE4BE06C6C3DDD8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7ee4be06c6c3ddd8(regime);
                    bencher.iter(|| reference_7ee4be06c6c3ddd8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_AAA4F07818FA13EF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_aaa4f07818fa13ef(regime);
                    bencher.iter(|| native_aaa4f07818fa13ef(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_AAA4F07818FA13EF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_aaa4f07818fa13ef(regime);
                    bencher.iter(|| reference_aaa4f07818fa13ef(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_BE019F9BB0808B5A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_be019f9bb0808b5a(regime);
                    bencher.iter(|| native_be019f9bb0808b5a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BE019F9BB0808B5A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_be019f9bb0808b5a(regime);
                    bencher.iter(|| reference_be019f9bb0808b5a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D12CF071C1DE2BC6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d12cf071c1de2bc6(regime);
                    bencher.iter(|| native_d12cf071c1de2bc6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D12CF071C1DE2BC6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d12cf071c1de2bc6(regime);
                    bencher.iter(|| reference_d12cf071c1de2bc6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_DB33A91CECA0DF14.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_db33a91ceca0df14(regime);
                    bencher.iter(|| native_db33a91ceca0df14(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DB33A91CECA0DF14.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_db33a91ceca0df14(regime);
                    bencher.iter(|| reference_db33a91ceca0df14(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_2FB362DE801DCFBD , REFERENCE_2FB362DE801DCFBD , NATIVE_B02B756A31DF1CBF , REFERENCE_B02B756A31DF1CBF , NATIVE_63B0193C621A3BBA , REFERENCE_63B0193C621A3BBA , NATIVE_16F4B393AC35748F , REFERENCE_16F4B393AC35748F , NATIVE_954A5F0C6AE50F2E , REFERENCE_954A5F0C6AE50F2E , NATIVE_7A1E31480196D640 , REFERENCE_7A1E31480196D640 , NATIVE_8DBE8D3EBD47D78B , REFERENCE_8DBE8D3EBD47D78B , NATIVE_25873356D7245556 , REFERENCE_25873356D7245556 , NATIVE_481830CC51033234 , REFERENCE_481830CC51033234 , NATIVE_F24E6D81BA3CF51C , REFERENCE_F24E6D81BA3CF51C , NATIVE_16245BEDE53526D5 , REFERENCE_16245BEDE53526D5 , NATIVE_2568C30BCB018938 , REFERENCE_2568C30BCB018938 , NATIVE_5CF1788CEA1E442C , REFERENCE_5CF1788CEA1E442C , NATIVE_5F567166691875D0 , REFERENCE_5F567166691875D0 , NATIVE_6852938110F704E2 , REFERENCE_6852938110F704E2 , NATIVE_7E71E74B978B2FB5 , REFERENCE_7E71E74B978B2FB5 , NATIVE_7EE4BE06C6C3DDD8 , REFERENCE_7EE4BE06C6C3DDD8 , NATIVE_AAA4F07818FA13EF , REFERENCE_AAA4F07818FA13EF , NATIVE_BE019F9BB0808B5A , REFERENCE_BE019F9BB0808B5A , NATIVE_D12CF071C1DE2BC6 , REFERENCE_D12CF071C1DE2BC6 , NATIVE_DB33A91CECA0DF14 , REFERENCE_DB33A91CECA0DF14] , } , } ,);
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
