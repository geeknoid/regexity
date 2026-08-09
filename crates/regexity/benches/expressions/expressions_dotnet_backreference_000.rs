//! Count workloads for related dotnet expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_dotnet_backreference_000";
regexity::regex!(
    Native0,
    "(<base\\b[^>]*?\\bhref\\s*=\\s*)(['\"])\\s*[^'\"]*\\s*(?=\\2)",
    dialect = DotNet
);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(
    Native1,
    "(<img\\b[^>]*?\\ssrc\\s*=\\s*)(?:(\"|')(.+?)\\2|([^\\s\"'>]+))",
    dialect = DotNet
);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(
    Native2,
    "(?in)(?<repl>(?<what>(LOCKED|CURRENT))((?<=\\k<what>)VERSION|:(?<spec>(Major|Minor|Patch|Build|\\[-?[1-4]\\]))|-(?<group>[\\w-]+)){1,3})",
    dialect = DotNet
);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Native3, "([- ._])(\\1)+", dialect = DotNet);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(
    Native4,
    "^(?<airyear>19[6-9]\\d|20\\d\\d)(?<sep>[-_]?)(?<airmonth>0\\d|1[0-2])\\k<sep>(?<airday>[0-2]\\d|3[01])(?!\\d)",
    dialect = DotNet
);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(
    Native5,
    "^^(?<title>.+?\\((?<titleyear>\\d{4})\\))[-_. ]+(?<airyear>19[4-9]\\d|20\\d\\d)(?<sep>[-_]?)(?<airmonth>0\\d|1[0-2])\\k<sep>(?<airday>[0-2]\\d|3[01])[-_. ]\\d{2}[-_. ]\\d{2}[-_. ]\\d{2}",
    dialect = DotNet
);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(
    Native6,
    "catl\\[\\d+\\]=(?<seriesID>\\d+).*catIM\\[\\k<seriesID>]='(?<ImdbId>\\d+)'",
    dialect = DotNet
);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
static ENTRIES: [support::Entry; 7usize] = [
    support::Entry {
        local: 0usize,
        index: 793usize,
        id: "e473ea2dca47a022",
        pattern: "(<base\\b[^>]*?\\bhref\\s*=\\s*)(['\"])\\s*[^'\"]*\\s*(?=\\2)",
        engine: ".NET Regex",
        url: "https://github.com/duplicati/duplicati/blob/19b7cbe239ab1e054d6701b63d6da318bc4f9c36/Duplicati/WebserverCore/Middlewares/StaticFilesMiddleware.cs",
        dialect: "dotnet",
        native: Some(native_count_0),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    (<base\\b[^>]*?\\bhref\\s*=\\s*)(['\"])\\s*[^'\"]*\\s*(?=\\2)\n                                                  ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 1usize,
        index: 804usize,
        id: "4d5a88b43bf092a5",
        pattern: "(<img\\b[^>]*?\\ssrc\\s*=\\s*)(?:(\"|')(.+?)\\2|([^\\s\"'>]+))",
        engine: ".NET Regex",
        url: "https://github.com/microsoft/PowerToys/blob/885459a2f4d63bc9548e3b015490c6e16876ad9a/src/common/FilePreviewCommon/MarkdownHelper.cs",
        dialect: "dotnet",
        native: Some(native_count_1),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    (<img\\b[^>]*?\\ssrc\\s*=\\s*)(?:(\"|')(.+?)\\2|([^\\s\"'>]+))\n                                           ^^\nerror: backreferences are not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 2usize,
        index: 1624usize,
        id: "ca012d8ed08f9c01",
        pattern: "(?in)(?<repl>(?<what>(LOCKED|CURRENT))((?<=\\k<what>)VERSION|:(?<spec>(Major|Minor|Patch|Build|\\[-?[1-4]\\]))|-(?<group>[\\w-]+)){1,3})",
        engine: ".NET Regex",
        url: "https://github.com/fsprojects/Paket/blob/21b88e5be90334b8cce3d364ca74965147fa6aff/src/Paket.Core/PaketConfigFiles/TemplateFile.fs",
        dialect: "dotnet",
        native: Some(native_count_2),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    (?in)(?<repl>(?<what>(LOCKED|CURRENT))((?<=\\k<what>)VERSION|:(?<spec>(Major|Minor|Patch|Build|\\[-?[1-4]\\]))|-(?<group>[\\w-]+)){1,3})\n       ^\nerror: unrecognized flag",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 3usize,
        index: 2296usize,
        id: "783600d38be99a8b",
        pattern: "([- ._])(\\1)+",
        engine: ".NET Regex",
        url: "https://github.com/Radarr/Radarr/blob/94ef97b1f1187aeeca20d658a747620df8980238/src/NzbDrone.Core/Organizer/FileNameBuilder.cs",
        dialect: "dotnet",
        native: Some(native_count_3),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    ([- ._])(\\1)+\n             ^^\nerror: backreferences are not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 4usize,
        index: 9337usize,
        id: "060b93791b1f971c",
        pattern: "^(?<airyear>19[6-9]\\d|20\\d\\d)(?<sep>[-_]?)(?<airmonth>0\\d|1[0-2])\\k<sep>(?<airday>[0-2]\\d|3[01])(?!\\d)",
        engine: ".NET Regex",
        url: "https://github.com/Sonarr/Sonarr/blob/022f69e14bc333588bc775b9cab98f5e8f12df0c/src/NzbDrone.Core/Parser/Parser.cs",
        dialect: "dotnet",
        native: Some(native_count_4),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    ^(?<airyear>19[6-9]\\d|20\\d\\d)(?<sep>[-_]?)(?<airmonth>0\\d|1[0-2])\\k<sep>(?<airday>[0-2]\\d|3[01])(?!\\d)\n                                                                     ^^\nerror: unrecognized escape sequence",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 5usize,
        index: 12339usize,
        id: "6dc7ca52aecb0d30",
        pattern: "^^(?<title>.+?\\((?<titleyear>\\d{4})\\))[-_. ]+(?<airyear>19[4-9]\\d|20\\d\\d)(?<sep>[-_]?)(?<airmonth>0\\d|1[0-2])\\k<sep>(?<airday>[0-2]\\d|3[01])[-_. ]\\d{2}[-_. ]\\d{2}[-_. ]\\d{2}",
        engine: ".NET Regex",
        url: "https://github.com/Sonarr/Sonarr/blob/022f69e14bc333588bc775b9cab98f5e8f12df0c/src/NzbDrone.Core/Parser/Parser.cs",
        dialect: "dotnet",
        native: Some(native_count_5),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    ^^(?<title>.+?\\((?<titleyear>\\d{4})\\))[-_. ]+(?<airyear>19[4-9]\\d|20\\d\\d)(?<sep>[-_]?)(?<airmonth>0\\d|1[0-2])\\k<sep>(?<airday>[0-2]\\d|3[01])[-_. ]\\d{2}[-_. ]\\d{2}[-_. ]\\d{2}\n                                                                                                                 ^^\nerror: unrecognized escape sequence",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 6usize,
        index: 13137usize,
        id: "101d290df5614b86",
        pattern: "catl\\[\\d+\\]=(?<seriesID>\\d+).*catIM\\[\\k<seriesID>]='(?<ImdbId>\\d+)'",
        engine: ".NET Regex",
        url: "https://github.com/Jackett/Jackett/blob/6fe4926bc50d78b2f09ec4c1b2d6436f82cb65a9/src/Jackett.Common/Indexers/Definitions/TVStore.cs",
        dialect: "dotnet",
        native: Some(native_count_6),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    catl\\[\\d+\\]=(?<seriesID>\\d+).*catIM\\[\\k<seriesID>]='(?<ImdbId>\\d+)'\n                                         ^^\nerror: unrecognized escape sequence",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
];
mod measurements {
    use super::*;
    fn setup_native_e473ea2dca47a022(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E473EA2DCA47A022,
        GROUP_NAME,
        "count_dotnet_base_b_bhref_s_e473ea2dca47a022"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e473ea2dca47a022)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e473ea2dca47a022)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e473ea2dca47a022)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e473ea2dca47a022)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e473ea2dca47a022)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e473ea2dca47a022)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e473ea2dca47a022)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e473ea2dca47a022)]
    #[bench::space_run(args = (8usize), setup = setup_native_e473ea2dca47a022)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e473ea2dca47a022)]
    #[bench::alternating(args = (10usize), setup = setup_native_e473ea2dca47a022)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e473ea2dca47a022)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e473ea2dca47a022)]
    fn native_e473ea2dca47a022(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e473ea2dca47a022"
        );
        std::hint::black_box(result)
    }
    fn setup_native_4d5a88b43bf092a5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_4D5A88B43BF092A5,
        GROUP_NAME,
        "count_dotnet_img_b_ssrc_s_4d5a88b43bf092a5"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_4d5a88b43bf092a5)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_4d5a88b43bf092a5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_4d5a88b43bf092a5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_4d5a88b43bf092a5)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_4d5a88b43bf092a5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_4d5a88b43bf092a5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_4d5a88b43bf092a5)]
    #[bench::zero_run(args = (7usize), setup = setup_native_4d5a88b43bf092a5)]
    #[bench::space_run(args = (8usize), setup = setup_native_4d5a88b43bf092a5)]
    #[bench::newline_run(args = (9usize), setup = setup_native_4d5a88b43bf092a5)]
    #[bench::alternating(args = (10usize), setup = setup_native_4d5a88b43bf092a5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_4d5a88b43bf092a5)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_4d5a88b43bf092a5)]
    fn native_4d5a88b43bf092a5(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_4d5a88b43bf092a5"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ca012d8ed08f9c01(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_CA012D8ED08F9C01,
        GROUP_NAME,
        "count_dotnet_in_repl_what_locked_ca012d8ed08f9c01"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ca012d8ed08f9c01)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ca012d8ed08f9c01)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ca012d8ed08f9c01)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ca012d8ed08f9c01)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ca012d8ed08f9c01)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ca012d8ed08f9c01)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ca012d8ed08f9c01)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ca012d8ed08f9c01)]
    #[bench::space_run(args = (8usize), setup = setup_native_ca012d8ed08f9c01)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ca012d8ed08f9c01)]
    #[bench::alternating(args = (10usize), setup = setup_native_ca012d8ed08f9c01)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ca012d8ed08f9c01)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ca012d8ed08f9c01)]
    fn native_ca012d8ed08f9c01(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ca012d8ed08f9c01"
        );
        std::hint::black_box(result)
    }
    fn setup_native_783600d38be99a8b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_783600D38BE99A8B, GROUP_NAME, "count_dotnet_1_783600d38be99a8b")]
    #[bench::empty(args = (0usize), setup = setup_native_783600d38be99a8b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_783600d38be99a8b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_783600d38be99a8b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_783600d38be99a8b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_783600d38be99a8b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_783600d38be99a8b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_783600d38be99a8b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_783600d38be99a8b)]
    #[bench::space_run(args = (8usize), setup = setup_native_783600d38be99a8b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_783600d38be99a8b)]
    #[bench::alternating(args = (10usize), setup = setup_native_783600d38be99a8b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_783600d38be99a8b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_783600d38be99a8b)]
    fn native_783600d38be99a8b(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_783600d38be99a8b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_060b93791b1f971c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_060B93791B1F971C,
        GROUP_NAME,
        "count_dotnet_airyear_19_6_9_060b93791b1f971c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_060b93791b1f971c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_060b93791b1f971c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_060b93791b1f971c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_060b93791b1f971c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_060b93791b1f971c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_060b93791b1f971c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_060b93791b1f971c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_060b93791b1f971c)]
    #[bench::space_run(args = (8usize), setup = setup_native_060b93791b1f971c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_060b93791b1f971c)]
    #[bench::alternating(args = (10usize), setup = setup_native_060b93791b1f971c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_060b93791b1f971c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_060b93791b1f971c)]
    fn native_060b93791b1f971c(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_060b93791b1f971c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_6dc7ca52aecb0d30(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_6DC7CA52AECB0D30,
        GROUP_NAME,
        "count_dotnet_title_titleyear_d_4_6dc7ca52aecb0d30"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_6dc7ca52aecb0d30)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_6dc7ca52aecb0d30)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_6dc7ca52aecb0d30)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_6dc7ca52aecb0d30)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_6dc7ca52aecb0d30)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_6dc7ca52aecb0d30)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_6dc7ca52aecb0d30)]
    #[bench::zero_run(args = (7usize), setup = setup_native_6dc7ca52aecb0d30)]
    #[bench::space_run(args = (8usize), setup = setup_native_6dc7ca52aecb0d30)]
    #[bench::newline_run(args = (9usize), setup = setup_native_6dc7ca52aecb0d30)]
    #[bench::alternating(args = (10usize), setup = setup_native_6dc7ca52aecb0d30)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_6dc7ca52aecb0d30)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_6dc7ca52aecb0d30)]
    fn native_6dc7ca52aecb0d30(input: support::Input) -> usize {
        let result = native_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_6dc7ca52aecb0d30"
        );
        std::hint::black_box(result)
    }
    fn setup_native_101d290df5614b86(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_101D290DF5614B86,
        GROUP_NAME,
        "count_dotnet_catl_d_seriesid_d_101d290df5614b86"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_101d290df5614b86)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_101d290df5614b86)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_101d290df5614b86)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_101d290df5614b86)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_101d290df5614b86)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_101d290df5614b86)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_101d290df5614b86)]
    #[bench::zero_run(args = (7usize), setup = setup_native_101d290df5614b86)]
    #[bench::space_run(args = (8usize), setup = setup_native_101d290df5614b86)]
    #[bench::newline_run(args = (9usize), setup = setup_native_101d290df5614b86)]
    #[bench::alternating(args = (10usize), setup = setup_native_101d290df5614b86)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_101d290df5614b86)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_101d290df5614b86)]
    fn native_101d290df5614b86(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_101d290df5614b86"
        );
        std::hint::black_box(result)
    }
    fn criterion_benchmarks(criterion: &mut criterion::Criterion) {
        let mut group = criterion.benchmark_group(GROUP_NAME);
        group.sample_size(20);
        group.warm_up_time(std::time::Duration::from_millis(500));
        group.measurement_time(std::time::Duration::from_secs(2));
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E473EA2DCA47A022.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e473ea2dca47a022(regime);
                    bencher.iter(|| native_e473ea2dca47a022(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_4D5A88B43BF092A5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_4d5a88b43bf092a5(regime);
                    bencher.iter(|| native_4d5a88b43bf092a5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_CA012D8ED08F9C01.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ca012d8ed08f9c01(regime);
                    bencher.iter(|| native_ca012d8ed08f9c01(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_783600D38BE99A8B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_783600d38be99a8b(regime);
                    bencher.iter(|| native_783600d38be99a8b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_060B93791B1F971C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_060b93791b1f971c(regime);
                    bencher.iter(|| native_060b93791b1f971c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_6DC7CA52AECB0D30.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_6dc7ca52aecb0d30(regime);
                    bencher.iter(|| native_6dc7ca52aecb0d30(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_101D290DF5614B86.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_101d290df5614b86(regime);
                    bencher.iter(|| native_101d290df5614b86(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_E473EA2DCA47A022 , NATIVE_4D5A88B43BF092A5 , NATIVE_CA012D8ED08F9C01 , NATIVE_783600D38BE99A8B , NATIVE_060B93791B1F971C , NATIVE_6DC7CA52AECB0D30 , NATIVE_101D290DF5614B86] , } , } ,);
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
