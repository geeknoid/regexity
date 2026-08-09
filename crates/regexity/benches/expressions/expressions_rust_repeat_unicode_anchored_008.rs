//! Count workloads for related rust expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_rust_repeat_unicode_anchored_008";
regexity::regex!(Native0, ".*\\.test\\.[tj]sx?$", dialect = Rust);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Native1, "[\\&\\?]?access_token=\\b\\w+\\b", dialect = Rust);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Native2, "[€£$]0.([0-9]{1,2})\\b", dialect = Rust);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Native3, " is owned by (.+)-(\\d[^\\s]*)$", dialect = Rust);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Native4, "--(\\d+):(\\d+)$", dialect = Rust);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Native5, "\\(#(\\d+)\\)$", dialect = Rust);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Native6, " \\((\\d+)\\)$", dialect = Rust);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(
    Native7,
    "_delta_log/(\\d{20})\\.(checkpoint).*$",
    dialect = Rust
);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Native8, "\\$#CON (.*) \"(.*)\" *$", dialect = Rust);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Native9, "<rect\\b([^>]*)>(?:</rect>)?", dialect = Rust);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Native10, "(?is)<mark\\b[^>]*>(.*?)</mark>", dialect = Rust);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(
    Native11,
    "\\n//[@#]\\s*sourceMappingURL=(\\S*)[\\n\\s]*$",
    dialect = Rust
);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Native12, "node_modules[/\\\\].*\\.[mc]?js$", dialect = Rust);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(
    Native13,
    "Base MAC:\\s+([[:alnum:]]+?)\\s+(.*?)$",
    dialect = Rust
);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(Native14, "FW Release Date:\\s*(.*?)$", dialect = Rust);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(Native15, "FW Version:\\s*(.*?)$", dialect = Rust);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Native16, "Product Version:\\s*(.*?)$", dialect = Rust);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(Native17, "Part Number:\\s*(.*?)$", dialect = Rust);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(Native18, "Description:\\s*(.*?)$", dialect = Rust);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(Native19, "\\.module(s)?\\.[^.]+$", dialect = Rust);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(Native20, "(?is)</?[a-z][a-z0-9]*\\b[^>]*>", dialect = Rust);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(
    Native21,
    "(?is)<span\\b[^>]*class=\"[^\"]*ob-highlight[^\"]*\"[^>]*>(.*?)</span>",
    dialect = Rust
);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(
    Native22,
    "(?is)<span\\b[^>]*style=\"[^\"]*\"[^>]*>(.*?)</span>",
    dialect = Rust
);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
static ENTRIES: [support::Entry; 23usize] = [
    support::Entry {
        local: 0usize,
        index: 3496usize,
        id: "451994f2cd2cd727",
        pattern: ".*\\.test\\.[tj]sx?$",
        engine: "Rust regex",
        url: "https://github.com/oxc-project/oxc/blob/d5d3c76cf6ba69c197c3030aa7a18d5bf9f4066c/crates/oxc_linter/src/rules/vitest/consistent_test_filename.rs#L56",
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
        index: 5617usize,
        id: "3e2623adb5c91f4a",
        pattern: "[\\&\\?]?access_token=\\b\\w+\\b",
        engine: "Rust regex",
        url: "https://github.com/facebook/sapling/blob/ec5a6d75a0f6cccccdeeb78195281fcc4b532f93/eden/scm/lib/commitcloudsubscriber/src/error.rs#L41",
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
        index: 14760usize,
        id: "80a6012fa68de76a",
        pattern: "[€£$]0.([0-9]{1,2})\\b",
        engine: "Rust regex",
        url: "https://github.com/akmathur1/Kiku-/blob/cd500ae0f50757d97935d37cc0a43f12261dffc6/src/normalize.rs#L558",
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
        index: 236usize,
        id: "398703027bc10e98",
        pattern: " is owned by (.+)-(\\d[^\\s]*)$",
        engine: "Rust regex",
        url: "https://github.com/PyO3/maturin/blob/479658ad9bce22c6e4955b2e47182111c166e37c/src/auditwheel/whichprovides.rs#L38",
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
        index: 3325usize,
        id: "1455408c191d23e5",
        pattern: "--(\\d+):(\\d+)$",
        engine: "Rust regex",
        url: "https://github.com/facebook/buck2/blob/6200659522f23add84a9cd842e6689ba7556caca/starlark-rust/starlark_lsp/src/test.rs#L243",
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
        index: 14868usize,
        id: "3296c08df01335bb",
        pattern: "\\(#(\\d+)\\)$",
        engine: "Rust regex",
        url: "https://github.com/kasaiarashi/cherry/blob/f1d8b074ec1e0d08d15226f4f31f88e86d18ca46/crates/git_hosting_providers/src/providers/github.rs#L22",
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
        index: 14876usize,
        id: "596389965eaa273e",
        pattern: " \\((\\d+)\\)$",
        engine: "Rust regex",
        url: "https://github.com/liueggy/warp-zh-cn/blob/8b5aebc24e0fb39739a8e96fa21bc6eb97669abc/app/src/server/cloud_objects/update_manager.rs#L101",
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
        index: 13022usize,
        id: "55856eeca6094274",
        pattern: "_delta_log/(\\d{20})\\.(checkpoint).*$",
        engine: "Rust regex",
        url: "https://github.com/delta-io/delta-rs/blob/d1f9ae1ae3069ef574f56e15fdd6eaf7404ad74f/crates/core/src/protocol/checkpoints.rs#L22",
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
        index: 14384usize,
        id: "8709ef092ea1cae4",
        pattern: "\\$#CON (.*) \"(.*)\" *$",
        engine: "Rust regex",
        url: "https://github.com/stacs-cp/demystify-rs/blob/b173955ca181d8c1acd17b0ab77e049e00af7082/demystify/src/problem/parse.rs#L1278",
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
        index: 14864usize,
        id: "6a4ed5ef0f416df2",
        pattern: "<rect\\b([^>]*)>(?:</rect>)?",
        engine: "Rust regex",
        url: "https://github.com/JYChen-8866/gpui-component/blob/bbda72579c940d71a432a8eb963b15ebcd4f997a/crates/story/examples/markdown.rs#L837",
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
        index: 14573usize,
        id: "adc687216f026cd8",
        pattern: "(?is)<mark\\b[^>]*>(.*?)</mark>",
        engine: "Rust regex",
        url: "https://github.com/whatzhang/mdgo/blob/45e45543178ef442056d6297f7ec9b36e20c5b0b/tauri/src-tauri/src/core/document/html_clean.rs#L77",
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
        index: 14021usize,
        id: "bf1ff999a87023df",
        pattern: "\\n//[@#]\\s*sourceMappingURL=(\\S*)[\\n\\s]*$",
        engine: "Rust regex",
        url: "https://github.com/vercel/next.js/blob/7421a868ad7eb878efcaa27cbc280b39e72ed757/turbopack/crates/turbopack-ecmascript/src/source_map.rs#L76",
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
        index: 14403usize,
        id: "1127df0b651aebd4",
        pattern: "node_modules[/\\\\].*\\.[mc]?js$",
        engine: "Rust regex",
        url: "https://github.com/Aloys7878/ROYAL-MIX-/blob/1ab0ab6779e24a00996644e7d4ed5484e6a0dbc8/rspack/crates/binding/src/handle_externals.rs#L145",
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
        index: 14321usize,
        id: "44d8707326aef6bb",
        pattern: "Base MAC:\\s+([[:alnum:]]+?)\\s+(.*?)$",
        engine: "Rust regex",
        url: "https://github.com/NVIDIA/infra-controller/blob/32857a871002e95457c0e6f600d197764cbc8598/crates/host-support/src/hardware_enumeration/dpu.rs#L85",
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
        index: 14317usize,
        id: "3aaf27a6f2e58246",
        pattern: "FW Release Date:\\s*(.*?)$",
        engine: "Rust regex",
        url: "https://github.com/NVIDIA/infra-controller/blob/32857a871002e95457c0e6f600d197764cbc8598/crates/host-support/src/hardware_enumeration/dpu.rs#L81",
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
        index: 14316usize,
        id: "433ec95189154f89",
        pattern: "FW Version:\\s*(.*?)$",
        engine: "Rust regex",
        url: "https://github.com/NVIDIA/infra-controller/blob/32857a871002e95457c0e6f600d197764cbc8598/crates/host-support/src/hardware_enumeration/dpu.rs#L80",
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
        index: 14320usize,
        id: "5fe0ab400105388f",
        pattern: "Product Version:\\s*(.*?)$",
        engine: "Rust regex",
        url: "https://github.com/NVIDIA/infra-controller/blob/32857a871002e95457c0e6f600d197764cbc8598/crates/host-support/src/hardware_enumeration/dpu.rs#L84",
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
        index: 14318usize,
        id: "d43b85f86a9fe97a",
        pattern: "Part Number:\\s*(.*?)$",
        engine: "Rust regex",
        url: "https://github.com/NVIDIA/infra-controller/blob/32857a871002e95457c0e6f600d197764cbc8598/crates/host-support/src/hardware_enumeration/dpu.rs#L82",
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
        index: 14319usize,
        id: "fcee408ec5ef6376",
        pattern: "Description:\\s*(.*?)$",
        engine: "Rust regex",
        url: "https://github.com/NVIDIA/infra-controller/blob/32857a871002e95457c0e6f600d197764cbc8598/crates/host-support/src/hardware_enumeration/dpu.rs#L83",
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
        index: 6751usize,
        id: "1780abd48689cbab",
        pattern: "\\.module(s)?\\.[^.]+$",
        engine: "Rust regex",
        url: "https://github.com/web-infra-dev/rspack/blob/19f07b50cccabb05ec3eae47c79fb4d0a6889d11/crates/rspack_plugin_css/src/parser_and_generator/mod.rs#L39",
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
        index: 14576usize,
        id: "9c6384034f802393",
        pattern: "(?is)</?[a-z][a-z0-9]*\\b[^>]*>",
        engine: "Rust regex",
        url: "https://github.com/whatzhang/mdgo/blob/45e45543178ef442056d6297f7ec9b36e20c5b0b/tauri/src-tauri/src/core/document/html_clean.rs#L103",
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
    support::Entry {
        local: 21usize,
        index: 14574usize,
        id: "fe790601e7f12541",
        pattern: "(?is)<span\\b[^>]*class=\"[^\"]*ob-highlight[^\"]*\"[^>]*>(.*?)</span>",
        engine: "Rust regex",
        url: "https://github.com/whatzhang/mdgo/blob/45e45543178ef442056d6297f7ec9b36e20c5b0b/tauri/src-tauri/src/core/document/html_clean.rs#L85",
        dialect: "rust",
        native: Some(native_count_21),
        rust: Some(native_count_21),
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
        local: 22usize,
        index: 14575usize,
        id: "21c93b8d86f4d3ea",
        pattern: "(?is)<span\\b[^>]*style=\"[^\"]*\"[^>]*>(.*?)</span>",
        engine: "Rust regex",
        url: "https://github.com/whatzhang/mdgo/blob/45e45543178ef442056d6297f7ec9b36e20c5b0b/tauri/src-tauri/src/core/document/html_clean.rs#L94",
        dialect: "rust",
        native: Some(native_count_22),
        rust: Some(native_count_22),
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
    fn setup_native_451994f2cd2cd727(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_451994F2CD2CD727,
        GROUP_NAME,
        "count_rust_test_tj_sx_451994f2cd2cd727"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_451994f2cd2cd727)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_451994f2cd2cd727)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_451994f2cd2cd727)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_451994f2cd2cd727)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_451994f2cd2cd727)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_451994f2cd2cd727)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_451994f2cd2cd727)]
    #[bench::zero_run(args = (7usize), setup = setup_native_451994f2cd2cd727)]
    #[bench::space_run(args = (8usize), setup = setup_native_451994f2cd2cd727)]
    #[bench::newline_run(args = (9usize), setup = setup_native_451994f2cd2cd727)]
    #[bench::alternating(args = (10usize), setup = setup_native_451994f2cd2cd727)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_451994f2cd2cd727)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_451994f2cd2cd727)]
    fn native_451994f2cd2cd727(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_451994f2cd2cd727"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_451994f2cd2cd727(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_451994F2CD2CD727,
        GROUP_NAME,
        "count_rust_test_tj_sx_451994f2cd2cd727"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_451994f2cd2cd727)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_451994f2cd2cd727)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_451994f2cd2cd727)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_451994f2cd2cd727)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_451994f2cd2cd727)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_451994f2cd2cd727)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_451994f2cd2cd727)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_451994f2cd2cd727)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_451994f2cd2cd727)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_451994f2cd2cd727)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_451994f2cd2cd727)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_451994f2cd2cd727)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_451994f2cd2cd727)]
    fn reference_451994f2cd2cd727(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_451994f2cd2cd727"
        );
        std::hint::black_box(result)
    }
    fn setup_native_3e2623adb5c91f4a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_3E2623ADB5C91F4A,
        GROUP_NAME,
        "count_rust_access_token_b_w_3e2623adb5c91f4a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_3e2623adb5c91f4a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_3e2623adb5c91f4a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_3e2623adb5c91f4a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_3e2623adb5c91f4a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_3e2623adb5c91f4a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_3e2623adb5c91f4a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_3e2623adb5c91f4a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_3e2623adb5c91f4a)]
    #[bench::space_run(args = (8usize), setup = setup_native_3e2623adb5c91f4a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_3e2623adb5c91f4a)]
    #[bench::alternating(args = (10usize), setup = setup_native_3e2623adb5c91f4a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_3e2623adb5c91f4a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_3e2623adb5c91f4a)]
    fn native_3e2623adb5c91f4a(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_3e2623adb5c91f4a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3e2623adb5c91f4a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3E2623ADB5C91F4A,
        GROUP_NAME,
        "count_rust_access_token_b_w_3e2623adb5c91f4a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3e2623adb5c91f4a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3e2623adb5c91f4a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3e2623adb5c91f4a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3e2623adb5c91f4a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3e2623adb5c91f4a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3e2623adb5c91f4a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3e2623adb5c91f4a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3e2623adb5c91f4a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3e2623adb5c91f4a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3e2623adb5c91f4a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3e2623adb5c91f4a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3e2623adb5c91f4a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3e2623adb5c91f4a)]
    fn reference_3e2623adb5c91f4a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3e2623adb5c91f4a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_80a6012fa68de76a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_80A6012FA68DE76A,
        GROUP_NAME,
        "count_rust_0_0_9_1_80a6012fa68de76a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_80a6012fa68de76a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_80a6012fa68de76a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_80a6012fa68de76a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_80a6012fa68de76a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_80a6012fa68de76a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_80a6012fa68de76a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_80a6012fa68de76a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_80a6012fa68de76a)]
    #[bench::space_run(args = (8usize), setup = setup_native_80a6012fa68de76a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_80a6012fa68de76a)]
    #[bench::alternating(args = (10usize), setup = setup_native_80a6012fa68de76a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_80a6012fa68de76a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_80a6012fa68de76a)]
    fn native_80a6012fa68de76a(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_80a6012fa68de76a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_80a6012fa68de76a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_80A6012FA68DE76A,
        GROUP_NAME,
        "count_rust_0_0_9_1_80a6012fa68de76a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_80a6012fa68de76a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_80a6012fa68de76a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_80a6012fa68de76a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_80a6012fa68de76a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_80a6012fa68de76a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_80a6012fa68de76a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_80a6012fa68de76a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_80a6012fa68de76a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_80a6012fa68de76a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_80a6012fa68de76a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_80a6012fa68de76a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_80a6012fa68de76a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_80a6012fa68de76a)]
    fn reference_80a6012fa68de76a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_80a6012fa68de76a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_398703027bc10e98(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_398703027BC10E98,
        GROUP_NAME,
        "count_rust_is_owned_by_d_398703027bc10e98"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_398703027bc10e98)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_398703027bc10e98)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_398703027bc10e98)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_398703027bc10e98)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_398703027bc10e98)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_398703027bc10e98)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_398703027bc10e98)]
    #[bench::zero_run(args = (7usize), setup = setup_native_398703027bc10e98)]
    #[bench::space_run(args = (8usize), setup = setup_native_398703027bc10e98)]
    #[bench::newline_run(args = (9usize), setup = setup_native_398703027bc10e98)]
    #[bench::alternating(args = (10usize), setup = setup_native_398703027bc10e98)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_398703027bc10e98)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_398703027bc10e98)]
    fn native_398703027bc10e98(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_398703027bc10e98"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_398703027bc10e98(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_398703027BC10E98,
        GROUP_NAME,
        "count_rust_is_owned_by_d_398703027bc10e98"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_398703027bc10e98)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_398703027bc10e98)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_398703027bc10e98)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_398703027bc10e98)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_398703027bc10e98)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_398703027bc10e98)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_398703027bc10e98)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_398703027bc10e98)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_398703027bc10e98)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_398703027bc10e98)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_398703027bc10e98)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_398703027bc10e98)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_398703027bc10e98)]
    fn reference_398703027bc10e98(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_398703027bc10e98"
        );
        std::hint::black_box(result)
    }
    fn setup_native_1455408c191d23e5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_1455408C191D23E5, GROUP_NAME, "count_rust_d_d_1455408c191d23e5")]
    #[bench::empty(args = (0usize), setup = setup_native_1455408c191d23e5)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_1455408c191d23e5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_1455408c191d23e5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_1455408c191d23e5)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_1455408c191d23e5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_1455408c191d23e5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_1455408c191d23e5)]
    #[bench::zero_run(args = (7usize), setup = setup_native_1455408c191d23e5)]
    #[bench::space_run(args = (8usize), setup = setup_native_1455408c191d23e5)]
    #[bench::newline_run(args = (9usize), setup = setup_native_1455408c191d23e5)]
    #[bench::alternating(args = (10usize), setup = setup_native_1455408c191d23e5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_1455408c191d23e5)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_1455408c191d23e5)]
    fn native_1455408c191d23e5(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_1455408c191d23e5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1455408c191d23e5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1455408C191D23E5,
        GROUP_NAME,
        "count_rust_d_d_1455408c191d23e5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1455408c191d23e5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1455408c191d23e5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1455408c191d23e5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1455408c191d23e5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1455408c191d23e5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1455408c191d23e5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1455408c191d23e5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1455408c191d23e5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1455408c191d23e5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1455408c191d23e5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1455408c191d23e5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1455408c191d23e5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1455408c191d23e5)]
    fn reference_1455408c191d23e5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1455408c191d23e5"
        );
        std::hint::black_box(result)
    }
    fn setup_native_3296c08df01335bb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_3296C08DF01335BB, GROUP_NAME, "count_rust_d_3296c08df01335bb")]
    #[bench::empty(args = (0usize), setup = setup_native_3296c08df01335bb)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_3296c08df01335bb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_3296c08df01335bb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_3296c08df01335bb)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_3296c08df01335bb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_3296c08df01335bb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_3296c08df01335bb)]
    #[bench::zero_run(args = (7usize), setup = setup_native_3296c08df01335bb)]
    #[bench::space_run(args = (8usize), setup = setup_native_3296c08df01335bb)]
    #[bench::newline_run(args = (9usize), setup = setup_native_3296c08df01335bb)]
    #[bench::alternating(args = (10usize), setup = setup_native_3296c08df01335bb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_3296c08df01335bb)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_3296c08df01335bb)]
    fn native_3296c08df01335bb(input: support::Input) -> usize {
        let result = native_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_3296c08df01335bb"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3296c08df01335bb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3296C08DF01335BB,
        GROUP_NAME,
        "count_rust_d_3296c08df01335bb"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3296c08df01335bb)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3296c08df01335bb)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3296c08df01335bb)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3296c08df01335bb)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3296c08df01335bb)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3296c08df01335bb)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3296c08df01335bb)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3296c08df01335bb)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3296c08df01335bb)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3296c08df01335bb)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3296c08df01335bb)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3296c08df01335bb)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3296c08df01335bb)]
    fn reference_3296c08df01335bb(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3296c08df01335bb"
        );
        std::hint::black_box(result)
    }
    fn setup_native_596389965eaa273e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_596389965EAA273E, GROUP_NAME, "count_rust_d_596389965eaa273e")]
    #[bench::empty(args = (0usize), setup = setup_native_596389965eaa273e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_596389965eaa273e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_596389965eaa273e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_596389965eaa273e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_596389965eaa273e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_596389965eaa273e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_596389965eaa273e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_596389965eaa273e)]
    #[bench::space_run(args = (8usize), setup = setup_native_596389965eaa273e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_596389965eaa273e)]
    #[bench::alternating(args = (10usize), setup = setup_native_596389965eaa273e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_596389965eaa273e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_596389965eaa273e)]
    fn native_596389965eaa273e(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_596389965eaa273e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_596389965eaa273e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_596389965EAA273E,
        GROUP_NAME,
        "count_rust_d_596389965eaa273e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_596389965eaa273e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_596389965eaa273e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_596389965eaa273e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_596389965eaa273e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_596389965eaa273e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_596389965eaa273e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_596389965eaa273e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_596389965eaa273e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_596389965eaa273e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_596389965eaa273e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_596389965eaa273e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_596389965eaa273e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_596389965eaa273e)]
    fn reference_596389965eaa273e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_596389965eaa273e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_55856eeca6094274(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_55856EECA6094274,
        GROUP_NAME,
        "count_rust_delta_log_d_20_55856eeca6094274"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_55856eeca6094274)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_55856eeca6094274)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_55856eeca6094274)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_55856eeca6094274)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_55856eeca6094274)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_55856eeca6094274)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_55856eeca6094274)]
    #[bench::zero_run(args = (7usize), setup = setup_native_55856eeca6094274)]
    #[bench::space_run(args = (8usize), setup = setup_native_55856eeca6094274)]
    #[bench::newline_run(args = (9usize), setup = setup_native_55856eeca6094274)]
    #[bench::alternating(args = (10usize), setup = setup_native_55856eeca6094274)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_55856eeca6094274)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_55856eeca6094274)]
    fn native_55856eeca6094274(input: support::Input) -> usize {
        let result = native_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_55856eeca6094274"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_55856eeca6094274(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_55856EECA6094274,
        GROUP_NAME,
        "count_rust_delta_log_d_20_55856eeca6094274"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_55856eeca6094274)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_55856eeca6094274)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_55856eeca6094274)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_55856eeca6094274)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_55856eeca6094274)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_55856eeca6094274)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_55856eeca6094274)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_55856eeca6094274)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_55856eeca6094274)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_55856eeca6094274)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_55856eeca6094274)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_55856eeca6094274)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_55856eeca6094274)]
    fn reference_55856eeca6094274(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_55856eeca6094274"
        );
        std::hint::black_box(result)
    }
    fn setup_native_8709ef092ea1cae4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_8709EF092EA1CAE4, GROUP_NAME, "count_rust_con_8709ef092ea1cae4")]
    #[bench::empty(args = (0usize), setup = setup_native_8709ef092ea1cae4)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_8709ef092ea1cae4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_8709ef092ea1cae4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_8709ef092ea1cae4)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_8709ef092ea1cae4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_8709ef092ea1cae4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_8709ef092ea1cae4)]
    #[bench::zero_run(args = (7usize), setup = setup_native_8709ef092ea1cae4)]
    #[bench::space_run(args = (8usize), setup = setup_native_8709ef092ea1cae4)]
    #[bench::newline_run(args = (9usize), setup = setup_native_8709ef092ea1cae4)]
    #[bench::alternating(args = (10usize), setup = setup_native_8709ef092ea1cae4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_8709ef092ea1cae4)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_8709ef092ea1cae4)]
    fn native_8709ef092ea1cae4(input: support::Input) -> usize {
        let result = native_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_8709ef092ea1cae4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8709ef092ea1cae4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8709EF092EA1CAE4,
        GROUP_NAME,
        "count_rust_con_8709ef092ea1cae4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8709ef092ea1cae4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8709ef092ea1cae4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8709ef092ea1cae4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8709ef092ea1cae4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8709ef092ea1cae4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8709ef092ea1cae4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8709ef092ea1cae4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8709ef092ea1cae4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8709ef092ea1cae4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8709ef092ea1cae4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8709ef092ea1cae4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8709ef092ea1cae4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8709ef092ea1cae4)]
    fn reference_8709ef092ea1cae4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8709ef092ea1cae4"
        );
        std::hint::black_box(result)
    }
    fn setup_native_6a4ed5ef0f416df2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_6A4ED5EF0F416DF2,
        GROUP_NAME,
        "count_rust_rect_b_rect_6a4ed5ef0f416df2"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_6a4ed5ef0f416df2)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_6a4ed5ef0f416df2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_6a4ed5ef0f416df2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_6a4ed5ef0f416df2)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_6a4ed5ef0f416df2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_6a4ed5ef0f416df2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_6a4ed5ef0f416df2)]
    #[bench::zero_run(args = (7usize), setup = setup_native_6a4ed5ef0f416df2)]
    #[bench::space_run(args = (8usize), setup = setup_native_6a4ed5ef0f416df2)]
    #[bench::newline_run(args = (9usize), setup = setup_native_6a4ed5ef0f416df2)]
    #[bench::alternating(args = (10usize), setup = setup_native_6a4ed5ef0f416df2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_6a4ed5ef0f416df2)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_6a4ed5ef0f416df2)]
    fn native_6a4ed5ef0f416df2(input: support::Input) -> usize {
        let result = native_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_6a4ed5ef0f416df2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6a4ed5ef0f416df2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6A4ED5EF0F416DF2,
        GROUP_NAME,
        "count_rust_rect_b_rect_6a4ed5ef0f416df2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6a4ed5ef0f416df2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6a4ed5ef0f416df2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6a4ed5ef0f416df2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6a4ed5ef0f416df2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6a4ed5ef0f416df2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6a4ed5ef0f416df2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6a4ed5ef0f416df2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6a4ed5ef0f416df2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6a4ed5ef0f416df2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6a4ed5ef0f416df2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6a4ed5ef0f416df2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6a4ed5ef0f416df2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6a4ed5ef0f416df2)]
    fn reference_6a4ed5ef0f416df2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6a4ed5ef0f416df2"
        );
        std::hint::black_box(result)
    }
    fn setup_native_adc687216f026cd8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_ADC687216F026CD8,
        GROUP_NAME,
        "count_rust_is_mark_b_mark_adc687216f026cd8"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_adc687216f026cd8)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_adc687216f026cd8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_adc687216f026cd8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_adc687216f026cd8)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_adc687216f026cd8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_adc687216f026cd8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_adc687216f026cd8)]
    #[bench::zero_run(args = (7usize), setup = setup_native_adc687216f026cd8)]
    #[bench::space_run(args = (8usize), setup = setup_native_adc687216f026cd8)]
    #[bench::newline_run(args = (9usize), setup = setup_native_adc687216f026cd8)]
    #[bench::alternating(args = (10usize), setup = setup_native_adc687216f026cd8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_adc687216f026cd8)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_adc687216f026cd8)]
    fn native_adc687216f026cd8(input: support::Input) -> usize {
        let result = native_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_adc687216f026cd8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_adc687216f026cd8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_ADC687216F026CD8,
        GROUP_NAME,
        "count_rust_is_mark_b_mark_adc687216f026cd8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_adc687216f026cd8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_adc687216f026cd8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_adc687216f026cd8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_adc687216f026cd8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_adc687216f026cd8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_adc687216f026cd8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_adc687216f026cd8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_adc687216f026cd8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_adc687216f026cd8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_adc687216f026cd8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_adc687216f026cd8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_adc687216f026cd8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_adc687216f026cd8)]
    fn reference_adc687216f026cd8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_adc687216f026cd8"
        );
        std::hint::black_box(result)
    }
    fn setup_native_bf1ff999a87023df(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_BF1FF999A87023DF,
        GROUP_NAME,
        "count_rust_n_s_sourcemappingurl_s_bf1ff999a87023df"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_bf1ff999a87023df)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_bf1ff999a87023df)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_bf1ff999a87023df)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_bf1ff999a87023df)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_bf1ff999a87023df)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_bf1ff999a87023df)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_bf1ff999a87023df)]
    #[bench::zero_run(args = (7usize), setup = setup_native_bf1ff999a87023df)]
    #[bench::space_run(args = (8usize), setup = setup_native_bf1ff999a87023df)]
    #[bench::newline_run(args = (9usize), setup = setup_native_bf1ff999a87023df)]
    #[bench::alternating(args = (10usize), setup = setup_native_bf1ff999a87023df)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_bf1ff999a87023df)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_bf1ff999a87023df)]
    fn native_bf1ff999a87023df(input: support::Input) -> usize {
        let result = native_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_bf1ff999a87023df"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_bf1ff999a87023df(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BF1FF999A87023DF,
        GROUP_NAME,
        "count_rust_n_s_sourcemappingurl_s_bf1ff999a87023df"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_bf1ff999a87023df)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_bf1ff999a87023df)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_bf1ff999a87023df)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_bf1ff999a87023df)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_bf1ff999a87023df)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_bf1ff999a87023df)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_bf1ff999a87023df)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_bf1ff999a87023df)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_bf1ff999a87023df)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_bf1ff999a87023df)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_bf1ff999a87023df)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_bf1ff999a87023df)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_bf1ff999a87023df)]
    fn reference_bf1ff999a87023df(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_bf1ff999a87023df"
        );
        std::hint::black_box(result)
    }
    fn setup_native_1127df0b651aebd4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_1127DF0B651AEBD4,
        GROUP_NAME,
        "count_rust_node_modules_mc_js_1127df0b651aebd4"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_1127df0b651aebd4)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_1127df0b651aebd4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_1127df0b651aebd4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_1127df0b651aebd4)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_1127df0b651aebd4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_1127df0b651aebd4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_1127df0b651aebd4)]
    #[bench::zero_run(args = (7usize), setup = setup_native_1127df0b651aebd4)]
    #[bench::space_run(args = (8usize), setup = setup_native_1127df0b651aebd4)]
    #[bench::newline_run(args = (9usize), setup = setup_native_1127df0b651aebd4)]
    #[bench::alternating(args = (10usize), setup = setup_native_1127df0b651aebd4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_1127df0b651aebd4)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_1127df0b651aebd4)]
    fn native_1127df0b651aebd4(input: support::Input) -> usize {
        let result = native_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_1127df0b651aebd4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1127df0b651aebd4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1127DF0B651AEBD4,
        GROUP_NAME,
        "count_rust_node_modules_mc_js_1127df0b651aebd4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1127df0b651aebd4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1127df0b651aebd4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1127df0b651aebd4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1127df0b651aebd4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1127df0b651aebd4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1127df0b651aebd4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1127df0b651aebd4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1127df0b651aebd4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1127df0b651aebd4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1127df0b651aebd4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1127df0b651aebd4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1127df0b651aebd4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1127df0b651aebd4)]
    fn reference_1127df0b651aebd4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1127df0b651aebd4"
        );
        std::hint::black_box(result)
    }
    fn setup_native_44d8707326aef6bb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_44D8707326AEF6BB,
        GROUP_NAME,
        "count_rust_base_mac_s_alnum_44d8707326aef6bb"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_44d8707326aef6bb)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_44d8707326aef6bb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_44d8707326aef6bb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_44d8707326aef6bb)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_44d8707326aef6bb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_44d8707326aef6bb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_44d8707326aef6bb)]
    #[bench::zero_run(args = (7usize), setup = setup_native_44d8707326aef6bb)]
    #[bench::space_run(args = (8usize), setup = setup_native_44d8707326aef6bb)]
    #[bench::newline_run(args = (9usize), setup = setup_native_44d8707326aef6bb)]
    #[bench::alternating(args = (10usize), setup = setup_native_44d8707326aef6bb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_44d8707326aef6bb)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_44d8707326aef6bb)]
    fn native_44d8707326aef6bb(input: support::Input) -> usize {
        let result = native_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_44d8707326aef6bb"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_44d8707326aef6bb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_44D8707326AEF6BB,
        GROUP_NAME,
        "count_rust_base_mac_s_alnum_44d8707326aef6bb"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_44d8707326aef6bb)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_44d8707326aef6bb)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_44d8707326aef6bb)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_44d8707326aef6bb)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_44d8707326aef6bb)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_44d8707326aef6bb)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_44d8707326aef6bb)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_44d8707326aef6bb)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_44d8707326aef6bb)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_44d8707326aef6bb)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_44d8707326aef6bb)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_44d8707326aef6bb)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_44d8707326aef6bb)]
    fn reference_44d8707326aef6bb(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_44d8707326aef6bb"
        );
        std::hint::black_box(result)
    }
    fn setup_native_3aaf27a6f2e58246(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_3AAF27A6F2E58246,
        GROUP_NAME,
        "count_rust_fw_release_date_s_3aaf27a6f2e58246"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_3aaf27a6f2e58246)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_3aaf27a6f2e58246)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_3aaf27a6f2e58246)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_3aaf27a6f2e58246)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_3aaf27a6f2e58246)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_3aaf27a6f2e58246)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_3aaf27a6f2e58246)]
    #[bench::zero_run(args = (7usize), setup = setup_native_3aaf27a6f2e58246)]
    #[bench::space_run(args = (8usize), setup = setup_native_3aaf27a6f2e58246)]
    #[bench::newline_run(args = (9usize), setup = setup_native_3aaf27a6f2e58246)]
    #[bench::alternating(args = (10usize), setup = setup_native_3aaf27a6f2e58246)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_3aaf27a6f2e58246)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_3aaf27a6f2e58246)]
    fn native_3aaf27a6f2e58246(input: support::Input) -> usize {
        let result = native_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_3aaf27a6f2e58246"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3aaf27a6f2e58246(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3AAF27A6F2E58246,
        GROUP_NAME,
        "count_rust_fw_release_date_s_3aaf27a6f2e58246"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3aaf27a6f2e58246)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3aaf27a6f2e58246)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3aaf27a6f2e58246)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3aaf27a6f2e58246)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3aaf27a6f2e58246)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3aaf27a6f2e58246)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3aaf27a6f2e58246)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3aaf27a6f2e58246)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3aaf27a6f2e58246)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3aaf27a6f2e58246)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3aaf27a6f2e58246)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3aaf27a6f2e58246)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3aaf27a6f2e58246)]
    fn reference_3aaf27a6f2e58246(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3aaf27a6f2e58246"
        );
        std::hint::black_box(result)
    }
    fn setup_native_433ec95189154f89(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_433EC95189154F89,
        GROUP_NAME,
        "count_rust_fw_version_s_433ec95189154f89"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_433ec95189154f89)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_433ec95189154f89)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_433ec95189154f89)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_433ec95189154f89)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_433ec95189154f89)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_433ec95189154f89)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_433ec95189154f89)]
    #[bench::zero_run(args = (7usize), setup = setup_native_433ec95189154f89)]
    #[bench::space_run(args = (8usize), setup = setup_native_433ec95189154f89)]
    #[bench::newline_run(args = (9usize), setup = setup_native_433ec95189154f89)]
    #[bench::alternating(args = (10usize), setup = setup_native_433ec95189154f89)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_433ec95189154f89)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_433ec95189154f89)]
    fn native_433ec95189154f89(input: support::Input) -> usize {
        let result = native_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_433ec95189154f89"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_433ec95189154f89(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_433EC95189154F89,
        GROUP_NAME,
        "count_rust_fw_version_s_433ec95189154f89"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_433ec95189154f89)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_433ec95189154f89)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_433ec95189154f89)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_433ec95189154f89)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_433ec95189154f89)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_433ec95189154f89)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_433ec95189154f89)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_433ec95189154f89)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_433ec95189154f89)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_433ec95189154f89)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_433ec95189154f89)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_433ec95189154f89)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_433ec95189154f89)]
    fn reference_433ec95189154f89(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_433ec95189154f89"
        );
        std::hint::black_box(result)
    }
    fn setup_native_5fe0ab400105388f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_5FE0AB400105388F,
        GROUP_NAME,
        "count_rust_product_version_s_5fe0ab400105388f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_5fe0ab400105388f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_5fe0ab400105388f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_5fe0ab400105388f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_5fe0ab400105388f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_5fe0ab400105388f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_5fe0ab400105388f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_5fe0ab400105388f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_5fe0ab400105388f)]
    #[bench::space_run(args = (8usize), setup = setup_native_5fe0ab400105388f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_5fe0ab400105388f)]
    #[bench::alternating(args = (10usize), setup = setup_native_5fe0ab400105388f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_5fe0ab400105388f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_5fe0ab400105388f)]
    fn native_5fe0ab400105388f(input: support::Input) -> usize {
        let result = native_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_5fe0ab400105388f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5fe0ab400105388f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5FE0AB400105388F,
        GROUP_NAME,
        "count_rust_product_version_s_5fe0ab400105388f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5fe0ab400105388f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5fe0ab400105388f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5fe0ab400105388f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5fe0ab400105388f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5fe0ab400105388f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5fe0ab400105388f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5fe0ab400105388f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5fe0ab400105388f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5fe0ab400105388f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5fe0ab400105388f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5fe0ab400105388f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5fe0ab400105388f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5fe0ab400105388f)]
    fn reference_5fe0ab400105388f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5fe0ab400105388f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d43b85f86a9fe97a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D43B85F86A9FE97A,
        GROUP_NAME,
        "count_rust_part_number_s_d43b85f86a9fe97a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d43b85f86a9fe97a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d43b85f86a9fe97a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d43b85f86a9fe97a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d43b85f86a9fe97a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d43b85f86a9fe97a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d43b85f86a9fe97a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d43b85f86a9fe97a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d43b85f86a9fe97a)]
    #[bench::space_run(args = (8usize), setup = setup_native_d43b85f86a9fe97a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d43b85f86a9fe97a)]
    #[bench::alternating(args = (10usize), setup = setup_native_d43b85f86a9fe97a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d43b85f86a9fe97a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d43b85f86a9fe97a)]
    fn native_d43b85f86a9fe97a(input: support::Input) -> usize {
        let result = native_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d43b85f86a9fe97a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d43b85f86a9fe97a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D43B85F86A9FE97A,
        GROUP_NAME,
        "count_rust_part_number_s_d43b85f86a9fe97a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d43b85f86a9fe97a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d43b85f86a9fe97a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d43b85f86a9fe97a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d43b85f86a9fe97a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d43b85f86a9fe97a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d43b85f86a9fe97a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d43b85f86a9fe97a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d43b85f86a9fe97a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d43b85f86a9fe97a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d43b85f86a9fe97a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d43b85f86a9fe97a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d43b85f86a9fe97a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d43b85f86a9fe97a)]
    fn reference_d43b85f86a9fe97a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d43b85f86a9fe97a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_fcee408ec5ef6376(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_FCEE408EC5EF6376,
        GROUP_NAME,
        "count_rust_description_s_fcee408ec5ef6376"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_fcee408ec5ef6376)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_fcee408ec5ef6376)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_fcee408ec5ef6376)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_fcee408ec5ef6376)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_fcee408ec5ef6376)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_fcee408ec5ef6376)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_fcee408ec5ef6376)]
    #[bench::zero_run(args = (7usize), setup = setup_native_fcee408ec5ef6376)]
    #[bench::space_run(args = (8usize), setup = setup_native_fcee408ec5ef6376)]
    #[bench::newline_run(args = (9usize), setup = setup_native_fcee408ec5ef6376)]
    #[bench::alternating(args = (10usize), setup = setup_native_fcee408ec5ef6376)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_fcee408ec5ef6376)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_fcee408ec5ef6376)]
    fn native_fcee408ec5ef6376(input: support::Input) -> usize {
        let result = native_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_fcee408ec5ef6376"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_fcee408ec5ef6376(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FCEE408EC5EF6376,
        GROUP_NAME,
        "count_rust_description_s_fcee408ec5ef6376"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_fcee408ec5ef6376)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_fcee408ec5ef6376)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_fcee408ec5ef6376)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_fcee408ec5ef6376)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_fcee408ec5ef6376)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_fcee408ec5ef6376)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_fcee408ec5ef6376)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_fcee408ec5ef6376)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_fcee408ec5ef6376)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_fcee408ec5ef6376)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_fcee408ec5ef6376)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_fcee408ec5ef6376)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_fcee408ec5ef6376)]
    fn reference_fcee408ec5ef6376(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_fcee408ec5ef6376"
        );
        std::hint::black_box(result)
    }
    fn setup_native_1780abd48689cbab(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_1780ABD48689CBAB,
        GROUP_NAME,
        "count_rust_module_s_1780abd48689cbab"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_1780abd48689cbab)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_1780abd48689cbab)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_1780abd48689cbab)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_1780abd48689cbab)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_1780abd48689cbab)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_1780abd48689cbab)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_1780abd48689cbab)]
    #[bench::zero_run(args = (7usize), setup = setup_native_1780abd48689cbab)]
    #[bench::space_run(args = (8usize), setup = setup_native_1780abd48689cbab)]
    #[bench::newline_run(args = (9usize), setup = setup_native_1780abd48689cbab)]
    #[bench::alternating(args = (10usize), setup = setup_native_1780abd48689cbab)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_1780abd48689cbab)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_1780abd48689cbab)]
    fn native_1780abd48689cbab(input: support::Input) -> usize {
        let result = native_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_1780abd48689cbab"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1780abd48689cbab(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1780ABD48689CBAB,
        GROUP_NAME,
        "count_rust_module_s_1780abd48689cbab"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1780abd48689cbab)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1780abd48689cbab)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1780abd48689cbab)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1780abd48689cbab)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1780abd48689cbab)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1780abd48689cbab)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1780abd48689cbab)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1780abd48689cbab)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1780abd48689cbab)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1780abd48689cbab)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1780abd48689cbab)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1780abd48689cbab)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1780abd48689cbab)]
    fn reference_1780abd48689cbab(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1780abd48689cbab"
        );
        std::hint::black_box(result)
    }
    fn setup_native_9c6384034f802393(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_9C6384034F802393,
        GROUP_NAME,
        "count_rust_is_a_z_a_9c6384034f802393"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_9c6384034f802393)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_9c6384034f802393)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_9c6384034f802393)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_9c6384034f802393)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_9c6384034f802393)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_9c6384034f802393)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_9c6384034f802393)]
    #[bench::zero_run(args = (7usize), setup = setup_native_9c6384034f802393)]
    #[bench::space_run(args = (8usize), setup = setup_native_9c6384034f802393)]
    #[bench::newline_run(args = (9usize), setup = setup_native_9c6384034f802393)]
    #[bench::alternating(args = (10usize), setup = setup_native_9c6384034f802393)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_9c6384034f802393)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_9c6384034f802393)]
    fn native_9c6384034f802393(input: support::Input) -> usize {
        let result = native_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_9c6384034f802393"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9c6384034f802393(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9C6384034F802393,
        GROUP_NAME,
        "count_rust_is_a_z_a_9c6384034f802393"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9c6384034f802393)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9c6384034f802393)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9c6384034f802393)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9c6384034f802393)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9c6384034f802393)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9c6384034f802393)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9c6384034f802393)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9c6384034f802393)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9c6384034f802393)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9c6384034f802393)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9c6384034f802393)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9c6384034f802393)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9c6384034f802393)]
    fn reference_9c6384034f802393(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9c6384034f802393"
        );
        std::hint::black_box(result)
    }
    fn setup_native_fe790601e7f12541(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_FE790601E7F12541,
        GROUP_NAME,
        "count_rust_is_span_b_class_fe790601e7f12541"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_fe790601e7f12541)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_fe790601e7f12541)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_fe790601e7f12541)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_fe790601e7f12541)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_fe790601e7f12541)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_fe790601e7f12541)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_fe790601e7f12541)]
    #[bench::zero_run(args = (7usize), setup = setup_native_fe790601e7f12541)]
    #[bench::space_run(args = (8usize), setup = setup_native_fe790601e7f12541)]
    #[bench::newline_run(args = (9usize), setup = setup_native_fe790601e7f12541)]
    #[bench::alternating(args = (10usize), setup = setup_native_fe790601e7f12541)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_fe790601e7f12541)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_fe790601e7f12541)]
    fn native_fe790601e7f12541(input: support::Input) -> usize {
        let result = native_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_fe790601e7f12541"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_fe790601e7f12541(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FE790601E7F12541,
        GROUP_NAME,
        "count_rust_is_span_b_class_fe790601e7f12541"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_fe790601e7f12541)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_fe790601e7f12541)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_fe790601e7f12541)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_fe790601e7f12541)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_fe790601e7f12541)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_fe790601e7f12541)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_fe790601e7f12541)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_fe790601e7f12541)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_fe790601e7f12541)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_fe790601e7f12541)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_fe790601e7f12541)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_fe790601e7f12541)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_fe790601e7f12541)]
    fn reference_fe790601e7f12541(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_fe790601e7f12541"
        );
        std::hint::black_box(result)
    }
    fn setup_native_21c93b8d86f4d3ea(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_21C93B8D86F4D3EA,
        GROUP_NAME,
        "count_rust_is_span_b_style_21c93b8d86f4d3ea"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_21c93b8d86f4d3ea)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_21c93b8d86f4d3ea)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_21c93b8d86f4d3ea)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_21c93b8d86f4d3ea)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_21c93b8d86f4d3ea)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_21c93b8d86f4d3ea)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_21c93b8d86f4d3ea)]
    #[bench::zero_run(args = (7usize), setup = setup_native_21c93b8d86f4d3ea)]
    #[bench::space_run(args = (8usize), setup = setup_native_21c93b8d86f4d3ea)]
    #[bench::newline_run(args = (9usize), setup = setup_native_21c93b8d86f4d3ea)]
    #[bench::alternating(args = (10usize), setup = setup_native_21c93b8d86f4d3ea)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_21c93b8d86f4d3ea)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_21c93b8d86f4d3ea)]
    fn native_21c93b8d86f4d3ea(input: support::Input) -> usize {
        let result = native_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_21c93b8d86f4d3ea"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_21c93b8d86f4d3ea(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_21C93B8D86F4D3EA,
        GROUP_NAME,
        "count_rust_is_span_b_style_21c93b8d86f4d3ea"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_21c93b8d86f4d3ea)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_21c93b8d86f4d3ea)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_21c93b8d86f4d3ea)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_21c93b8d86f4d3ea)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_21c93b8d86f4d3ea)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_21c93b8d86f4d3ea)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_21c93b8d86f4d3ea)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_21c93b8d86f4d3ea)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_21c93b8d86f4d3ea)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_21c93b8d86f4d3ea)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_21c93b8d86f4d3ea)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_21c93b8d86f4d3ea)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_21c93b8d86f4d3ea)]
    fn reference_21c93b8d86f4d3ea(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_21c93b8d86f4d3ea"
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
                criterion::BenchmarkId::new(NATIVE_451994F2CD2CD727.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_451994f2cd2cd727(regime);
                    bencher.iter(|| native_451994f2cd2cd727(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_451994F2CD2CD727.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_451994f2cd2cd727(regime);
                    bencher.iter(|| reference_451994f2cd2cd727(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_3E2623ADB5C91F4A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_3e2623adb5c91f4a(regime);
                    bencher.iter(|| native_3e2623adb5c91f4a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3E2623ADB5C91F4A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3e2623adb5c91f4a(regime);
                    bencher.iter(|| reference_3e2623adb5c91f4a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_80A6012FA68DE76A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_80a6012fa68de76a(regime);
                    bencher.iter(|| native_80a6012fa68de76a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_80A6012FA68DE76A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_80a6012fa68de76a(regime);
                    bencher.iter(|| reference_80a6012fa68de76a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_398703027BC10E98.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_398703027bc10e98(regime);
                    bencher.iter(|| native_398703027bc10e98(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_398703027BC10E98.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_398703027bc10e98(regime);
                    bencher.iter(|| reference_398703027bc10e98(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_1455408C191D23E5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_1455408c191d23e5(regime);
                    bencher.iter(|| native_1455408c191d23e5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1455408C191D23E5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1455408c191d23e5(regime);
                    bencher.iter(|| reference_1455408c191d23e5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_3296C08DF01335BB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_3296c08df01335bb(regime);
                    bencher.iter(|| native_3296c08df01335bb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3296C08DF01335BB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3296c08df01335bb(regime);
                    bencher.iter(|| reference_3296c08df01335bb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_596389965EAA273E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_596389965eaa273e(regime);
                    bencher.iter(|| native_596389965eaa273e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_596389965EAA273E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_596389965eaa273e(regime);
                    bencher.iter(|| reference_596389965eaa273e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_55856EECA6094274.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_55856eeca6094274(regime);
                    bencher.iter(|| native_55856eeca6094274(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_55856EECA6094274.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_55856eeca6094274(regime);
                    bencher.iter(|| reference_55856eeca6094274(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_8709EF092EA1CAE4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_8709ef092ea1cae4(regime);
                    bencher.iter(|| native_8709ef092ea1cae4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8709EF092EA1CAE4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8709ef092ea1cae4(regime);
                    bencher.iter(|| reference_8709ef092ea1cae4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_6A4ED5EF0F416DF2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_6a4ed5ef0f416df2(regime);
                    bencher.iter(|| native_6a4ed5ef0f416df2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6A4ED5EF0F416DF2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6a4ed5ef0f416df2(regime);
                    bencher.iter(|| reference_6a4ed5ef0f416df2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_ADC687216F026CD8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_adc687216f026cd8(regime);
                    bencher.iter(|| native_adc687216f026cd8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_ADC687216F026CD8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_adc687216f026cd8(regime);
                    bencher.iter(|| reference_adc687216f026cd8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_BF1FF999A87023DF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_bf1ff999a87023df(regime);
                    bencher.iter(|| native_bf1ff999a87023df(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BF1FF999A87023DF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_bf1ff999a87023df(regime);
                    bencher.iter(|| reference_bf1ff999a87023df(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_1127DF0B651AEBD4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_1127df0b651aebd4(regime);
                    bencher.iter(|| native_1127df0b651aebd4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1127DF0B651AEBD4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1127df0b651aebd4(regime);
                    bencher.iter(|| reference_1127df0b651aebd4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_44D8707326AEF6BB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_44d8707326aef6bb(regime);
                    bencher.iter(|| native_44d8707326aef6bb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_44D8707326AEF6BB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_44d8707326aef6bb(regime);
                    bencher.iter(|| reference_44d8707326aef6bb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_3AAF27A6F2E58246.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_3aaf27a6f2e58246(regime);
                    bencher.iter(|| native_3aaf27a6f2e58246(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3AAF27A6F2E58246.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3aaf27a6f2e58246(regime);
                    bencher.iter(|| reference_3aaf27a6f2e58246(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_433EC95189154F89.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_433ec95189154f89(regime);
                    bencher.iter(|| native_433ec95189154f89(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_433EC95189154F89.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_433ec95189154f89(regime);
                    bencher.iter(|| reference_433ec95189154f89(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_5FE0AB400105388F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_5fe0ab400105388f(regime);
                    bencher.iter(|| native_5fe0ab400105388f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5FE0AB400105388F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5fe0ab400105388f(regime);
                    bencher.iter(|| reference_5fe0ab400105388f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D43B85F86A9FE97A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d43b85f86a9fe97a(regime);
                    bencher.iter(|| native_d43b85f86a9fe97a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D43B85F86A9FE97A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d43b85f86a9fe97a(regime);
                    bencher.iter(|| reference_d43b85f86a9fe97a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_FCEE408EC5EF6376.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_fcee408ec5ef6376(regime);
                    bencher.iter(|| native_fcee408ec5ef6376(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FCEE408EC5EF6376.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_fcee408ec5ef6376(regime);
                    bencher.iter(|| reference_fcee408ec5ef6376(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_1780ABD48689CBAB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_1780abd48689cbab(regime);
                    bencher.iter(|| native_1780abd48689cbab(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1780ABD48689CBAB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1780abd48689cbab(regime);
                    bencher.iter(|| reference_1780abd48689cbab(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_9C6384034F802393.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_9c6384034f802393(regime);
                    bencher.iter(|| native_9c6384034f802393(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9C6384034F802393.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9c6384034f802393(regime);
                    bencher.iter(|| reference_9c6384034f802393(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_FE790601E7F12541.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_fe790601e7f12541(regime);
                    bencher.iter(|| native_fe790601e7f12541(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FE790601E7F12541.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_fe790601e7f12541(regime);
                    bencher.iter(|| reference_fe790601e7f12541(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_21C93B8D86F4D3EA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_21c93b8d86f4d3ea(regime);
                    bencher.iter(|| native_21c93b8d86f4d3ea(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_21C93B8D86F4D3EA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_21c93b8d86f4d3ea(regime);
                    bencher.iter(|| reference_21c93b8d86f4d3ea(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_451994F2CD2CD727 , REFERENCE_451994F2CD2CD727 , NATIVE_3E2623ADB5C91F4A , REFERENCE_3E2623ADB5C91F4A , NATIVE_80A6012FA68DE76A , REFERENCE_80A6012FA68DE76A , NATIVE_398703027BC10E98 , REFERENCE_398703027BC10E98 , NATIVE_1455408C191D23E5 , REFERENCE_1455408C191D23E5 , NATIVE_3296C08DF01335BB , REFERENCE_3296C08DF01335BB , NATIVE_596389965EAA273E , REFERENCE_596389965EAA273E , NATIVE_55856EECA6094274 , REFERENCE_55856EECA6094274 , NATIVE_8709EF092EA1CAE4 , REFERENCE_8709EF092EA1CAE4 , NATIVE_6A4ED5EF0F416DF2 , REFERENCE_6A4ED5EF0F416DF2 , NATIVE_ADC687216F026CD8 , REFERENCE_ADC687216F026CD8 , NATIVE_BF1FF999A87023DF , REFERENCE_BF1FF999A87023DF , NATIVE_1127DF0B651AEBD4 , REFERENCE_1127DF0B651AEBD4 , NATIVE_44D8707326AEF6BB , REFERENCE_44D8707326AEF6BB , NATIVE_3AAF27A6F2E58246 , REFERENCE_3AAF27A6F2E58246 , NATIVE_433EC95189154F89 , REFERENCE_433EC95189154F89 , NATIVE_5FE0AB400105388F , REFERENCE_5FE0AB400105388F , NATIVE_D43B85F86A9FE97A , REFERENCE_D43B85F86A9FE97A , NATIVE_FCEE408EC5EF6376 , REFERENCE_FCEE408EC5EF6376 , NATIVE_1780ABD48689CBAB , REFERENCE_1780ABD48689CBAB , NATIVE_9C6384034F802393 , REFERENCE_9C6384034F802393 , NATIVE_FE790601E7F12541 , REFERENCE_FE790601E7F12541 , NATIVE_21C93B8D86F4D3EA , REFERENCE_21C93B8D86F4D3EA] , } , } ,);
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
