//! Count workloads for related dotnet expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_dotnet_class_unicode_anchored_000";
regexity::regex!(Native0, "(?<position>^\\d\\.\\d)", dialect = DotNet);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "(?<position>^\\d\\.\\d)", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(Native1, "^sep=(.)$", dialect = DotNet);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "^sep=(.)$", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(Native2, "^the\\s", dialect = DotNet);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, "^the\\s", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(Native3, ".Cmdlets.dll$", dialect = DotNet);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Rust3, ".Cmdlets.dll$", dialect = Rust);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(Native4, "-Signed.apk$", dialect = DotNet);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Rust4, "-Signed.apk$", dialect = Rust);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(
    Native5,
    "WindowsAzure.Commands.Utilities.dll$",
    dialect = DotNet
);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(
    Rust5,
    "WindowsAzure.Commands.Utilities.dll$",
    dialect = Rust
);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(Native6, "WindowsAzure.Commands.Sync.dll$", dialect = DotNet);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Rust6, "WindowsAzure.Commands.Sync.dll$", dialect = Rust);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
static ENTRIES: [support::Entry; 7usize] = [
    support::Entry {
        local: 0usize,
        index: 1353usize,
        id: "cb29b203edc2cc7c",
        pattern: "(?<position>^\\d\\.\\d)",
        engine: ".NET Regex",
        url: "https://github.com/Sonarr/Sonarr/blob/022f69e14bc333588bc775b9cab98f5e8f12df0c/src/NzbDrone.Core/MediaFiles/MediaInfo/MediaInfoFormatter.cs",
        dialect: "dotnet",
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
        index: 12842usize,
        id: "1ade23bc75e0eddd",
        pattern: "^sep=(.)$",
        engine: ".NET Regex",
        url: "https://github.com/microsoft/PowerToys/blob/885459a2f4d63bc9548e3b015490c6e16876ad9a/src/modules/AdvancedPaste/AdvancedPaste/Helpers/JsonHelper.cs",
        dialect: "dotnet",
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
        index: 12879usize,
        id: "71852808b27c4ce5",
        pattern: "^the\\s",
        engine: ".NET Regex",
        url: "https://github.com/Sonarr/Sonarr/blob/022f69e14bc333588bc775b9cab98f5e8f12df0c/src/NzbDrone.Core/IndexerSearch/Definitions/SearchCriteriaBase.cs",
        dialect: "dotnet",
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
        index: 3555usize,
        id: "c193e8aa5293b805",
        pattern: ".Cmdlets.dll$",
        engine: ".NET Regex",
        url: "https://github.com/Azure/azure-powershell/blob/5545850085d33463c88c22c10b10d92aa20a320a/tools/StaticAnalysis/HelpAnalyzer/HelpAnalyzer.cs",
        dialect: "dotnet",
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
        index: 3364usize,
        id: "c2443a4c84141284",
        pattern: "-Signed.apk$",
        engine: ".NET Regex",
        url: "https://github.com/fsprojects/FAKE/blob/e8e1cae79e3573167d7421c622b51adc8c536004/src/legacy/FakeLib/XamarinHelper.fs",
        dialect: "dotnet",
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
        index: 5260usize,
        id: "0f1eeffbccf79201",
        pattern: "WindowsAzure.Commands.Utilities.dll$",
        engine: ".NET Regex",
        url: "https://github.com/Azure/azure-powershell/blob/5545850085d33463c88c22c10b10d92aa20a320a/tools/StaticAnalysis/HelpAnalyzer/HelpAnalyzer.cs",
        dialect: "dotnet",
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
        index: 5259usize,
        id: "d33216ed876a491e",
        pattern: "WindowsAzure.Commands.Sync.dll$",
        engine: ".NET Regex",
        url: "https://github.com/Azure/azure-powershell/blob/5545850085d33463c88c22c10b10d92aa20a320a/tools/StaticAnalysis/HelpAnalyzer/HelpAnalyzer.cs",
        dialect: "dotnet",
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
    fn setup_native_cb29b203edc2cc7c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_CB29B203EDC2CC7C,
        GROUP_NAME,
        "count_dotnet_position_d_d_cb29b203edc2cc7c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_cb29b203edc2cc7c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_cb29b203edc2cc7c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_cb29b203edc2cc7c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_cb29b203edc2cc7c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_cb29b203edc2cc7c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_cb29b203edc2cc7c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_cb29b203edc2cc7c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_cb29b203edc2cc7c)]
    #[bench::space_run(args = (8usize), setup = setup_native_cb29b203edc2cc7c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_cb29b203edc2cc7c)]
    #[bench::alternating(args = (10usize), setup = setup_native_cb29b203edc2cc7c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_cb29b203edc2cc7c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_cb29b203edc2cc7c)]
    fn native_cb29b203edc2cc7c(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_cb29b203edc2cc7c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_cb29b203edc2cc7c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_CB29B203EDC2CC7C,
        GROUP_NAME,
        "count_rust_position_d_d_cb29b203edc2cc7c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_cb29b203edc2cc7c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_cb29b203edc2cc7c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_cb29b203edc2cc7c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_cb29b203edc2cc7c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_cb29b203edc2cc7c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_cb29b203edc2cc7c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_cb29b203edc2cc7c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_cb29b203edc2cc7c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_cb29b203edc2cc7c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_cb29b203edc2cc7c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_cb29b203edc2cc7c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_cb29b203edc2cc7c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_cb29b203edc2cc7c)]
    fn rust_cb29b203edc2cc7c(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_cb29b203edc2cc7c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_cb29b203edc2cc7c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CB29B203EDC2CC7C,
        GROUP_NAME,
        "count_rust_position_d_d_cb29b203edc2cc7c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_cb29b203edc2cc7c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_cb29b203edc2cc7c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_cb29b203edc2cc7c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_cb29b203edc2cc7c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_cb29b203edc2cc7c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_cb29b203edc2cc7c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_cb29b203edc2cc7c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_cb29b203edc2cc7c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_cb29b203edc2cc7c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_cb29b203edc2cc7c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_cb29b203edc2cc7c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_cb29b203edc2cc7c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_cb29b203edc2cc7c)]
    fn reference_cb29b203edc2cc7c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_cb29b203edc2cc7c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_1ade23bc75e0eddd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_1ADE23BC75E0EDDD,
        GROUP_NAME,
        "count_dotnet_sep_1ade23bc75e0eddd"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_1ade23bc75e0eddd)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_1ade23bc75e0eddd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_1ade23bc75e0eddd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_1ade23bc75e0eddd)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_1ade23bc75e0eddd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_1ade23bc75e0eddd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_1ade23bc75e0eddd)]
    #[bench::zero_run(args = (7usize), setup = setup_native_1ade23bc75e0eddd)]
    #[bench::space_run(args = (8usize), setup = setup_native_1ade23bc75e0eddd)]
    #[bench::newline_run(args = (9usize), setup = setup_native_1ade23bc75e0eddd)]
    #[bench::alternating(args = (10usize), setup = setup_native_1ade23bc75e0eddd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_1ade23bc75e0eddd)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_1ade23bc75e0eddd)]
    fn native_1ade23bc75e0eddd(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_1ade23bc75e0eddd"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1ade23bc75e0eddd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_1ADE23BC75E0EDDD, GROUP_NAME, "count_rust_sep_1ade23bc75e0eddd")]
    #[bench::empty(args = (0usize), setup = setup_rust_1ade23bc75e0eddd)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1ade23bc75e0eddd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1ade23bc75e0eddd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1ade23bc75e0eddd)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1ade23bc75e0eddd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1ade23bc75e0eddd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1ade23bc75e0eddd)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1ade23bc75e0eddd)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1ade23bc75e0eddd)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1ade23bc75e0eddd)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1ade23bc75e0eddd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1ade23bc75e0eddd)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1ade23bc75e0eddd)]
    fn rust_1ade23bc75e0eddd(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1ade23bc75e0eddd"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1ade23bc75e0eddd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1ADE23BC75E0EDDD,
        GROUP_NAME,
        "count_rust_sep_1ade23bc75e0eddd"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1ade23bc75e0eddd)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1ade23bc75e0eddd)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1ade23bc75e0eddd)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1ade23bc75e0eddd)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1ade23bc75e0eddd)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1ade23bc75e0eddd)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1ade23bc75e0eddd)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1ade23bc75e0eddd)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1ade23bc75e0eddd)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1ade23bc75e0eddd)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1ade23bc75e0eddd)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1ade23bc75e0eddd)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1ade23bc75e0eddd)]
    fn reference_1ade23bc75e0eddd(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1ade23bc75e0eddd"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_71852808b27c4ce5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_71852808B27C4CE5, GROUP_NAME, "count_rust_the_s_71852808b27c4ce5")]
    #[bench::empty(args = (0usize), setup = setup_rust_71852808b27c4ce5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_71852808b27c4ce5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_71852808b27c4ce5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_71852808b27c4ce5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_71852808b27c4ce5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_71852808b27c4ce5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_71852808b27c4ce5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_71852808b27c4ce5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_71852808b27c4ce5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_71852808b27c4ce5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_71852808b27c4ce5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_71852808b27c4ce5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_71852808b27c4ce5)]
    fn rust_71852808b27c4ce5(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_71852808b27c4ce5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_71852808b27c4ce5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_71852808B27C4CE5,
        GROUP_NAME,
        "count_rust_the_s_71852808b27c4ce5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_71852808b27c4ce5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_71852808b27c4ce5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_71852808b27c4ce5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_71852808b27c4ce5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_71852808b27c4ce5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_71852808b27c4ce5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_71852808b27c4ce5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_71852808b27c4ce5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_71852808b27c4ce5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_71852808b27c4ce5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_71852808b27c4ce5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_71852808b27c4ce5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_71852808b27c4ce5)]
    fn reference_71852808b27c4ce5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_71852808b27c4ce5"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c193e8aa5293b805(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_C193E8AA5293B805,
        GROUP_NAME,
        "count_dotnet_cmdlets_dll_c193e8aa5293b805"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_c193e8aa5293b805)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c193e8aa5293b805)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c193e8aa5293b805)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c193e8aa5293b805)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c193e8aa5293b805)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c193e8aa5293b805)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c193e8aa5293b805)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c193e8aa5293b805)]
    #[bench::space_run(args = (8usize), setup = setup_native_c193e8aa5293b805)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c193e8aa5293b805)]
    #[bench::alternating(args = (10usize), setup = setup_native_c193e8aa5293b805)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c193e8aa5293b805)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c193e8aa5293b805)]
    fn native_c193e8aa5293b805(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c193e8aa5293b805"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c193e8aa5293b805(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C193E8AA5293B805,
        GROUP_NAME,
        "count_rust_cmdlets_dll_c193e8aa5293b805"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c193e8aa5293b805)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c193e8aa5293b805)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c193e8aa5293b805)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c193e8aa5293b805)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c193e8aa5293b805)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c193e8aa5293b805)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c193e8aa5293b805)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c193e8aa5293b805)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c193e8aa5293b805)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c193e8aa5293b805)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c193e8aa5293b805)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c193e8aa5293b805)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c193e8aa5293b805)]
    fn rust_c193e8aa5293b805(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c193e8aa5293b805"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c193e8aa5293b805(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C193E8AA5293B805,
        GROUP_NAME,
        "count_rust_cmdlets_dll_c193e8aa5293b805"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c193e8aa5293b805)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c193e8aa5293b805)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c193e8aa5293b805)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c193e8aa5293b805)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c193e8aa5293b805)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c193e8aa5293b805)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c193e8aa5293b805)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c193e8aa5293b805)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c193e8aa5293b805)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c193e8aa5293b805)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c193e8aa5293b805)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c193e8aa5293b805)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c193e8aa5293b805)]
    fn reference_c193e8aa5293b805(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c193e8aa5293b805"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c2443a4c84141284(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_C2443A4C84141284,
        GROUP_NAME,
        "count_dotnet_signed_apk_c2443a4c84141284"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_c2443a4c84141284)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c2443a4c84141284)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c2443a4c84141284)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c2443a4c84141284)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c2443a4c84141284)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c2443a4c84141284)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c2443a4c84141284)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c2443a4c84141284)]
    #[bench::space_run(args = (8usize), setup = setup_native_c2443a4c84141284)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c2443a4c84141284)]
    #[bench::alternating(args = (10usize), setup = setup_native_c2443a4c84141284)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c2443a4c84141284)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c2443a4c84141284)]
    fn native_c2443a4c84141284(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c2443a4c84141284"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c2443a4c84141284(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C2443A4C84141284,
        GROUP_NAME,
        "count_rust_signed_apk_c2443a4c84141284"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c2443a4c84141284)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c2443a4c84141284)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c2443a4c84141284)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c2443a4c84141284)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c2443a4c84141284)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c2443a4c84141284)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c2443a4c84141284)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c2443a4c84141284)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c2443a4c84141284)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c2443a4c84141284)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c2443a4c84141284)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c2443a4c84141284)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c2443a4c84141284)]
    fn rust_c2443a4c84141284(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c2443a4c84141284"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c2443a4c84141284(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C2443A4C84141284,
        GROUP_NAME,
        "count_rust_signed_apk_c2443a4c84141284"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c2443a4c84141284)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c2443a4c84141284)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c2443a4c84141284)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c2443a4c84141284)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c2443a4c84141284)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c2443a4c84141284)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c2443a4c84141284)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c2443a4c84141284)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c2443a4c84141284)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c2443a4c84141284)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c2443a4c84141284)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c2443a4c84141284)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c2443a4c84141284)]
    fn reference_c2443a4c84141284(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c2443a4c84141284"
        );
        std::hint::black_box(result)
    }
    fn setup_native_0f1eeffbccf79201(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_0F1EEFFBCCF79201,
        GROUP_NAME,
        "count_dotnet_windowsazure_commands_utilit_0f1eeffbccf79201"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_0f1eeffbccf79201)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_0f1eeffbccf79201)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_0f1eeffbccf79201)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_0f1eeffbccf79201)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_0f1eeffbccf79201)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_0f1eeffbccf79201)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_0f1eeffbccf79201)]
    #[bench::zero_run(args = (7usize), setup = setup_native_0f1eeffbccf79201)]
    #[bench::space_run(args = (8usize), setup = setup_native_0f1eeffbccf79201)]
    #[bench::newline_run(args = (9usize), setup = setup_native_0f1eeffbccf79201)]
    #[bench::alternating(args = (10usize), setup = setup_native_0f1eeffbccf79201)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_0f1eeffbccf79201)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_0f1eeffbccf79201)]
    fn native_0f1eeffbccf79201(input: support::Input) -> usize {
        let result = native_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_0f1eeffbccf79201"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0f1eeffbccf79201(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0F1EEFFBCCF79201,
        GROUP_NAME,
        "count_rust_windowsazure_commands_utilit_0f1eeffbccf79201"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0f1eeffbccf79201)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0f1eeffbccf79201)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0f1eeffbccf79201)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0f1eeffbccf79201)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0f1eeffbccf79201)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0f1eeffbccf79201)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0f1eeffbccf79201)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0f1eeffbccf79201)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0f1eeffbccf79201)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0f1eeffbccf79201)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0f1eeffbccf79201)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0f1eeffbccf79201)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0f1eeffbccf79201)]
    fn rust_0f1eeffbccf79201(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0f1eeffbccf79201"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0f1eeffbccf79201(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0F1EEFFBCCF79201,
        GROUP_NAME,
        "count_rust_windowsazure_commands_utilit_0f1eeffbccf79201"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0f1eeffbccf79201)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0f1eeffbccf79201)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0f1eeffbccf79201)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0f1eeffbccf79201)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0f1eeffbccf79201)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0f1eeffbccf79201)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0f1eeffbccf79201)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0f1eeffbccf79201)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0f1eeffbccf79201)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0f1eeffbccf79201)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0f1eeffbccf79201)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0f1eeffbccf79201)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0f1eeffbccf79201)]
    fn reference_0f1eeffbccf79201(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0f1eeffbccf79201"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d33216ed876a491e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D33216ED876A491E,
        GROUP_NAME,
        "count_dotnet_windowsazure_commands_sync_d_d33216ed876a491e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d33216ed876a491e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d33216ed876a491e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d33216ed876a491e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d33216ed876a491e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d33216ed876a491e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d33216ed876a491e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d33216ed876a491e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d33216ed876a491e)]
    #[bench::space_run(args = (8usize), setup = setup_native_d33216ed876a491e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d33216ed876a491e)]
    #[bench::alternating(args = (10usize), setup = setup_native_d33216ed876a491e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d33216ed876a491e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d33216ed876a491e)]
    fn native_d33216ed876a491e(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d33216ed876a491e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d33216ed876a491e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D33216ED876A491E,
        GROUP_NAME,
        "count_rust_windowsazure_commands_sync_d_d33216ed876a491e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d33216ed876a491e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d33216ed876a491e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d33216ed876a491e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d33216ed876a491e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d33216ed876a491e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d33216ed876a491e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d33216ed876a491e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d33216ed876a491e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d33216ed876a491e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d33216ed876a491e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d33216ed876a491e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d33216ed876a491e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d33216ed876a491e)]
    fn rust_d33216ed876a491e(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d33216ed876a491e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d33216ed876a491e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D33216ED876A491E,
        GROUP_NAME,
        "count_rust_windowsazure_commands_sync_d_d33216ed876a491e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d33216ed876a491e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d33216ed876a491e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d33216ed876a491e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d33216ed876a491e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d33216ed876a491e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d33216ed876a491e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d33216ed876a491e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d33216ed876a491e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d33216ed876a491e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d33216ed876a491e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d33216ed876a491e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d33216ed876a491e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d33216ed876a491e)]
    fn reference_d33216ed876a491e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d33216ed876a491e"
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
                criterion::BenchmarkId::new(NATIVE_CB29B203EDC2CC7C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_cb29b203edc2cc7c(regime);
                    bencher.iter(|| native_cb29b203edc2cc7c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CB29B203EDC2CC7C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_cb29b203edc2cc7c(regime);
                    bencher.iter(|| rust_cb29b203edc2cc7c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CB29B203EDC2CC7C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_cb29b203edc2cc7c(regime);
                    bencher.iter(|| reference_cb29b203edc2cc7c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_1ADE23BC75E0EDDD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_1ade23bc75e0eddd(regime);
                    bencher.iter(|| native_1ade23bc75e0eddd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1ADE23BC75E0EDDD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1ade23bc75e0eddd(regime);
                    bencher.iter(|| rust_1ade23bc75e0eddd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1ADE23BC75E0EDDD.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1ade23bc75e0eddd(regime);
                    bencher.iter(|| reference_1ade23bc75e0eddd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_71852808B27C4CE5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_71852808b27c4ce5(regime);
                    bencher.iter(|| rust_71852808b27c4ce5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_71852808B27C4CE5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_71852808b27c4ce5(regime);
                    bencher.iter(|| reference_71852808b27c4ce5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C193E8AA5293B805.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c193e8aa5293b805(regime);
                    bencher.iter(|| native_c193e8aa5293b805(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C193E8AA5293B805.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c193e8aa5293b805(regime);
                    bencher.iter(|| rust_c193e8aa5293b805(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C193E8AA5293B805.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c193e8aa5293b805(regime);
                    bencher.iter(|| reference_c193e8aa5293b805(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C2443A4C84141284.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c2443a4c84141284(regime);
                    bencher.iter(|| native_c2443a4c84141284(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C2443A4C84141284.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c2443a4c84141284(regime);
                    bencher.iter(|| rust_c2443a4c84141284(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C2443A4C84141284.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c2443a4c84141284(regime);
                    bencher.iter(|| reference_c2443a4c84141284(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_0F1EEFFBCCF79201.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_0f1eeffbccf79201(regime);
                    bencher.iter(|| native_0f1eeffbccf79201(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0F1EEFFBCCF79201.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0f1eeffbccf79201(regime);
                    bencher.iter(|| rust_0f1eeffbccf79201(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0F1EEFFBCCF79201.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0f1eeffbccf79201(regime);
                    bencher.iter(|| reference_0f1eeffbccf79201(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D33216ED876A491E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d33216ed876a491e(regime);
                    bencher.iter(|| native_d33216ed876a491e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D33216ED876A491E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d33216ed876a491e(regime);
                    bencher.iter(|| rust_d33216ed876a491e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D33216ED876A491E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d33216ed876a491e(regime);
                    bencher.iter(|| reference_d33216ed876a491e(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_CB29B203EDC2CC7C , RUST_CB29B203EDC2CC7C , REFERENCE_CB29B203EDC2CC7C , NATIVE_1ADE23BC75E0EDDD , RUST_1ADE23BC75E0EDDD , REFERENCE_1ADE23BC75E0EDDD , RUST_71852808B27C4CE5 , REFERENCE_71852808B27C4CE5 , NATIVE_C193E8AA5293B805 , RUST_C193E8AA5293B805 , REFERENCE_C193E8AA5293B805 , NATIVE_C2443A4C84141284 , RUST_C2443A4C84141284 , REFERENCE_C2443A4C84141284 , NATIVE_0F1EEFFBCCF79201 , RUST_0F1EEFFBCCF79201 , REFERENCE_0F1EEFFBCCF79201 , NATIVE_D33216ED876A491E , RUST_D33216ED876A491E , REFERENCE_D33216ED876A491E] , } , } ,);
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
