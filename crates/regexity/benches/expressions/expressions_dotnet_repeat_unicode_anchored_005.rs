//! Count workloads for related dotnet expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_dotnet_repeat_unicode_anchored_005";
regexity::regex!(Native0, " CHARSET \\w+$", dialect = DotNet);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, " CHARSET \\w+$", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(Native1, "``\\d+$", dialect = DotNet);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "``\\d+$", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(Native2, "-\\d+\\.jpg$", dialect = DotNet);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, "-\\d+\\.jpg$", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(Native3, "\\(\\d+\\)$", dialect = DotNet);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Rust3, "\\(\\d+\\)$", dialect = Rust);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(Native4, "\\.\\w{3}$", dialect = DotNet);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Rust4, "\\.\\w{3}$", dialect = Rust);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(Native5, "\\(\\d{4}\\)$", dialect = DotNet);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Rust5, "\\(\\d{4}\\)$", dialect = Rust);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(Native6, "\\[[^\\[\\]]*\\]$", dialect = DotNet);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Rust6, "\\[[^\\[\\]]*\\]$", dialect = Rust);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(
    Native7,
    "github(?:\\.com)?[:/]+([^/]+)/([^/#]+?)(?:\\.git)?$",
    dialect = DotNet
);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(
    Rust7,
    "github(?:\\.com)?[:/]+([^/]+)/([^/#]+?)(?:\\.git)?$",
    dialect = Rust
);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(
    Native8,
    "Microsoft.WindowsAzure.Commands.[^.]+.dll$",
    dialect = DotNet
);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(
    Rust8,
    "Microsoft.WindowsAzure.Commands.[^.]+.dll$",
    dialect = Rust
);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(
    Native9,
    "Microsoft.Azure.PowerShell.Cmdlets.[^.]+.dll$",
    dialect = DotNet
);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(
    Rust9,
    "Microsoft.Azure.PowerShell.Cmdlets.[^.]+.dll$",
    dialect = Rust
);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
static ENTRIES: [support::Entry; 10usize] = [
    support::Entry {
        local: 0usize,
        index: 143usize,
        id: "04a8a002f9fd1c5d",
        pattern: " CHARSET \\w+$",
        engine: ".NET Regex",
        url: "https://github.com/mono/mono/blob/0f53e9e151d92944cacab3e24ac359410c606df6/mcs/tools/sqlmetal/src/DbLinq.Sqlite/SqliteSchemaLoader.cs",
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
        index: 13036usize,
        id: "8fcf5cb2d441aa0a",
        pattern: "``\\d+$",
        engine: ".NET Regex",
        url: "https://github.com/dotnet/docfx/blob/99467658e2303a46aa238e330e8172c341d586de/src/Docfx.Dotnet/ManagedReference/Visitors/VisitorHelper.cs",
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
        index: 3380usize,
        id: "c537520025f81a72",
        pattern: "-\\d+\\.jpg$",
        engine: ".NET Regex",
        url: "https://github.com/Sonarr/Sonarr/blob/022f69e14bc333588bc775b9cab98f5e8f12df0c/src/Sonarr.Api.V3/MediaCovers/MediaCoverController.cs",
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
        index: 6531usize,
        id: "f390549d8bc79deb",
        pattern: "\\(\\d+\\)$",
        engine: ".NET Regex",
        url: "https://github.com/Sonarr/Sonarr/blob/022f69e14bc333588bc775b9cab98f5e8f12df0c/src/NzbDrone.Core/Parser/Parser.cs",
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
        index: 6708usize,
        id: "1142a278b105c879",
        pattern: "\\.\\w{3}$",
        engine: ".NET Regex",
        url: "https://github.com/Jackett/Jackett/blob/6fe4926bc50d78b2f09ec4c1b2d6436f82cb65a9/src/Jackett.Common/Indexers/Definitions/TVStore.cs",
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
        index: 6533usize,
        id: "573b5cba01912312",
        pattern: "\\(\\d{4}\\)$",
        engine: ".NET Regex",
        url: "https://github.com/Sonarr/Sonarr/blob/022f69e14bc333588bc775b9cab98f5e8f12df0c/src/NzbDrone.Core/Organizer/FileNameBuilder.cs",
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
        index: 7404usize,
        id: "432966ae4ce78a5d",
        pattern: "\\[[^\\[\\]]*\\]$",
        engine: ".NET Regex",
        url: "https://github.com/mono/mono/blob/0f53e9e151d92944cacab3e24ac359410c606df6/mcs/tools/mono-symbolicate/StackFrameData.cs",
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
    support::Entry {
        local: 7usize,
        index: 13328usize,
        id: "17ff21f379ccdef8",
        pattern: "github(?:\\.com)?[:/]+([^/]+)/([^/#]+?)(?:\\.git)?$",
        engine: ".NET Regex",
        url: "https://github.com/AvaloniaUI/Avalonia/blob/27667c71d0cf90b38bb185f11173788a614d9dd3/nukebuild/SbomGenerator.cs",
        dialect: "dotnet",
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
        index: 4979usize,
        id: "0c283756c632b408",
        pattern: "Microsoft.WindowsAzure.Commands.[^.]+.dll$",
        engine: ".NET Regex",
        url: "https://github.com/Azure/azure-powershell/blob/5545850085d33463c88c22c10b10d92aa20a320a/tools/StaticAnalysis/HelpAnalyzer/HelpAnalyzer.cs",
        dialect: "dotnet",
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
        index: 4978usize,
        id: "efeec461979e34dc",
        pattern: "Microsoft.Azure.PowerShell.Cmdlets.[^.]+.dll$",
        engine: ".NET Regex",
        url: "https://github.com/Azure/azure-powershell/blob/5545850085d33463c88c22c10b10d92aa20a320a/tools/StaticAnalysis/HelpAnalyzer/HelpAnalyzer.cs",
        dialect: "dotnet",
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
];
mod measurements {
    use super::*;
    fn setup_native_04a8a002f9fd1c5d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_04A8A002F9FD1C5D,
        GROUP_NAME,
        "count_dotnet_charset_w_04a8a002f9fd1c5d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_04a8a002f9fd1c5d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_04a8a002f9fd1c5d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_04a8a002f9fd1c5d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_04a8a002f9fd1c5d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_04a8a002f9fd1c5d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_04a8a002f9fd1c5d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_04a8a002f9fd1c5d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_04a8a002f9fd1c5d)]
    #[bench::space_run(args = (8usize), setup = setup_native_04a8a002f9fd1c5d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_04a8a002f9fd1c5d)]
    #[bench::alternating(args = (10usize), setup = setup_native_04a8a002f9fd1c5d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_04a8a002f9fd1c5d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_04a8a002f9fd1c5d)]
    fn native_04a8a002f9fd1c5d(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_04a8a002f9fd1c5d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_04a8a002f9fd1c5d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_04A8A002F9FD1C5D,
        GROUP_NAME,
        "count_rust_charset_w_04a8a002f9fd1c5d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_04a8a002f9fd1c5d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_04a8a002f9fd1c5d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_04a8a002f9fd1c5d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_04a8a002f9fd1c5d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_04a8a002f9fd1c5d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_04a8a002f9fd1c5d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_04a8a002f9fd1c5d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_04a8a002f9fd1c5d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_04a8a002f9fd1c5d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_04a8a002f9fd1c5d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_04a8a002f9fd1c5d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_04a8a002f9fd1c5d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_04a8a002f9fd1c5d)]
    fn rust_04a8a002f9fd1c5d(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_04a8a002f9fd1c5d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_04a8a002f9fd1c5d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_04A8A002F9FD1C5D,
        GROUP_NAME,
        "count_rust_charset_w_04a8a002f9fd1c5d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_04a8a002f9fd1c5d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_04a8a002f9fd1c5d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_04a8a002f9fd1c5d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_04a8a002f9fd1c5d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_04a8a002f9fd1c5d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_04a8a002f9fd1c5d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_04a8a002f9fd1c5d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_04a8a002f9fd1c5d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_04a8a002f9fd1c5d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_04a8a002f9fd1c5d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_04a8a002f9fd1c5d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_04a8a002f9fd1c5d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_04a8a002f9fd1c5d)]
    fn reference_04a8a002f9fd1c5d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_04a8a002f9fd1c5d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_8fcf5cb2d441aa0a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_8FCF5CB2D441AA0A, GROUP_NAME, "count_dotnet_d_8fcf5cb2d441aa0a")]
    #[bench::empty(args = (0usize), setup = setup_native_8fcf5cb2d441aa0a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_8fcf5cb2d441aa0a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_8fcf5cb2d441aa0a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_8fcf5cb2d441aa0a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_8fcf5cb2d441aa0a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_8fcf5cb2d441aa0a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_8fcf5cb2d441aa0a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_8fcf5cb2d441aa0a)]
    #[bench::space_run(args = (8usize), setup = setup_native_8fcf5cb2d441aa0a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_8fcf5cb2d441aa0a)]
    #[bench::alternating(args = (10usize), setup = setup_native_8fcf5cb2d441aa0a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_8fcf5cb2d441aa0a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_8fcf5cb2d441aa0a)]
    fn native_8fcf5cb2d441aa0a(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_8fcf5cb2d441aa0a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8fcf5cb2d441aa0a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_8FCF5CB2D441AA0A, GROUP_NAME, "count_rust_d_8fcf5cb2d441aa0a")]
    #[bench::empty(args = (0usize), setup = setup_rust_8fcf5cb2d441aa0a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8fcf5cb2d441aa0a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8fcf5cb2d441aa0a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8fcf5cb2d441aa0a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8fcf5cb2d441aa0a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8fcf5cb2d441aa0a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8fcf5cb2d441aa0a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8fcf5cb2d441aa0a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8fcf5cb2d441aa0a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8fcf5cb2d441aa0a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8fcf5cb2d441aa0a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8fcf5cb2d441aa0a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8fcf5cb2d441aa0a)]
    fn rust_8fcf5cb2d441aa0a(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8fcf5cb2d441aa0a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8fcf5cb2d441aa0a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8FCF5CB2D441AA0A,
        GROUP_NAME,
        "count_rust_d_8fcf5cb2d441aa0a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8fcf5cb2d441aa0a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8fcf5cb2d441aa0a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8fcf5cb2d441aa0a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8fcf5cb2d441aa0a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8fcf5cb2d441aa0a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8fcf5cb2d441aa0a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8fcf5cb2d441aa0a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8fcf5cb2d441aa0a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8fcf5cb2d441aa0a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8fcf5cb2d441aa0a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8fcf5cb2d441aa0a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8fcf5cb2d441aa0a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8fcf5cb2d441aa0a)]
    fn reference_8fcf5cb2d441aa0a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8fcf5cb2d441aa0a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c537520025f81a72(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_C537520025F81A72,
        GROUP_NAME,
        "count_dotnet_d_jpg_c537520025f81a72"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_c537520025f81a72)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c537520025f81a72)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c537520025f81a72)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c537520025f81a72)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c537520025f81a72)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c537520025f81a72)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c537520025f81a72)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c537520025f81a72)]
    #[bench::space_run(args = (8usize), setup = setup_native_c537520025f81a72)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c537520025f81a72)]
    #[bench::alternating(args = (10usize), setup = setup_native_c537520025f81a72)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c537520025f81a72)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c537520025f81a72)]
    fn native_c537520025f81a72(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c537520025f81a72"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c537520025f81a72(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_C537520025F81A72, GROUP_NAME, "count_rust_d_jpg_c537520025f81a72")]
    #[bench::empty(args = (0usize), setup = setup_rust_c537520025f81a72)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c537520025f81a72)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c537520025f81a72)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c537520025f81a72)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c537520025f81a72)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c537520025f81a72)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c537520025f81a72)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c537520025f81a72)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c537520025f81a72)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c537520025f81a72)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c537520025f81a72)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c537520025f81a72)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c537520025f81a72)]
    fn rust_c537520025f81a72(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c537520025f81a72"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c537520025f81a72(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C537520025F81A72,
        GROUP_NAME,
        "count_rust_d_jpg_c537520025f81a72"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c537520025f81a72)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c537520025f81a72)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c537520025f81a72)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c537520025f81a72)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c537520025f81a72)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c537520025f81a72)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c537520025f81a72)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c537520025f81a72)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c537520025f81a72)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c537520025f81a72)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c537520025f81a72)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c537520025f81a72)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c537520025f81a72)]
    fn reference_c537520025f81a72(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c537520025f81a72"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f390549d8bc79deb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_F390549D8BC79DEB, GROUP_NAME, "count_dotnet_d_f390549d8bc79deb")]
    #[bench::empty(args = (0usize), setup = setup_native_f390549d8bc79deb)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f390549d8bc79deb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f390549d8bc79deb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f390549d8bc79deb)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f390549d8bc79deb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f390549d8bc79deb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f390549d8bc79deb)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f390549d8bc79deb)]
    #[bench::space_run(args = (8usize), setup = setup_native_f390549d8bc79deb)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f390549d8bc79deb)]
    #[bench::alternating(args = (10usize), setup = setup_native_f390549d8bc79deb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f390549d8bc79deb)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f390549d8bc79deb)]
    fn native_f390549d8bc79deb(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f390549d8bc79deb"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f390549d8bc79deb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_F390549D8BC79DEB, GROUP_NAME, "count_rust_d_f390549d8bc79deb")]
    #[bench::empty(args = (0usize), setup = setup_rust_f390549d8bc79deb)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f390549d8bc79deb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f390549d8bc79deb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f390549d8bc79deb)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f390549d8bc79deb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f390549d8bc79deb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f390549d8bc79deb)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f390549d8bc79deb)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f390549d8bc79deb)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f390549d8bc79deb)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f390549d8bc79deb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f390549d8bc79deb)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f390549d8bc79deb)]
    fn rust_f390549d8bc79deb(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f390549d8bc79deb"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f390549d8bc79deb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F390549D8BC79DEB,
        GROUP_NAME,
        "count_rust_d_f390549d8bc79deb"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f390549d8bc79deb)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f390549d8bc79deb)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f390549d8bc79deb)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f390549d8bc79deb)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f390549d8bc79deb)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f390549d8bc79deb)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f390549d8bc79deb)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f390549d8bc79deb)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f390549d8bc79deb)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f390549d8bc79deb)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f390549d8bc79deb)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f390549d8bc79deb)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f390549d8bc79deb)]
    fn reference_f390549d8bc79deb(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f390549d8bc79deb"
        );
        std::hint::black_box(result)
    }
    fn setup_native_1142a278b105c879(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_1142A278B105C879,
        GROUP_NAME,
        "count_dotnet_w_3_1142a278b105c879"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_1142a278b105c879)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_1142a278b105c879)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_1142a278b105c879)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_1142a278b105c879)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_1142a278b105c879)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_1142a278b105c879)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_1142a278b105c879)]
    #[bench::zero_run(args = (7usize), setup = setup_native_1142a278b105c879)]
    #[bench::space_run(args = (8usize), setup = setup_native_1142a278b105c879)]
    #[bench::newline_run(args = (9usize), setup = setup_native_1142a278b105c879)]
    #[bench::alternating(args = (10usize), setup = setup_native_1142a278b105c879)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_1142a278b105c879)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_1142a278b105c879)]
    fn native_1142a278b105c879(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_1142a278b105c879"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1142a278b105c879(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_1142A278B105C879, GROUP_NAME, "count_rust_w_3_1142a278b105c879")]
    #[bench::empty(args = (0usize), setup = setup_rust_1142a278b105c879)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1142a278b105c879)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1142a278b105c879)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1142a278b105c879)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1142a278b105c879)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1142a278b105c879)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1142a278b105c879)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1142a278b105c879)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1142a278b105c879)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1142a278b105c879)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1142a278b105c879)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1142a278b105c879)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1142a278b105c879)]
    fn rust_1142a278b105c879(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1142a278b105c879"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1142a278b105c879(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1142A278B105C879,
        GROUP_NAME,
        "count_rust_w_3_1142a278b105c879"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1142a278b105c879)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1142a278b105c879)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1142a278b105c879)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1142a278b105c879)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1142a278b105c879)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1142a278b105c879)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1142a278b105c879)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1142a278b105c879)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1142a278b105c879)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1142a278b105c879)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1142a278b105c879)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1142a278b105c879)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1142a278b105c879)]
    fn reference_1142a278b105c879(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1142a278b105c879"
        );
        std::hint::black_box(result)
    }
    fn setup_native_573b5cba01912312(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_573B5CBA01912312,
        GROUP_NAME,
        "count_dotnet_d_4_573b5cba01912312"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_573b5cba01912312)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_573b5cba01912312)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_573b5cba01912312)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_573b5cba01912312)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_573b5cba01912312)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_573b5cba01912312)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_573b5cba01912312)]
    #[bench::zero_run(args = (7usize), setup = setup_native_573b5cba01912312)]
    #[bench::space_run(args = (8usize), setup = setup_native_573b5cba01912312)]
    #[bench::newline_run(args = (9usize), setup = setup_native_573b5cba01912312)]
    #[bench::alternating(args = (10usize), setup = setup_native_573b5cba01912312)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_573b5cba01912312)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_573b5cba01912312)]
    fn native_573b5cba01912312(input: support::Input) -> usize {
        let result = native_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_573b5cba01912312"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_573b5cba01912312(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_573B5CBA01912312, GROUP_NAME, "count_rust_d_4_573b5cba01912312")]
    #[bench::empty(args = (0usize), setup = setup_rust_573b5cba01912312)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_573b5cba01912312)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_573b5cba01912312)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_573b5cba01912312)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_573b5cba01912312)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_573b5cba01912312)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_573b5cba01912312)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_573b5cba01912312)]
    #[bench::space_run(args = (8usize), setup = setup_rust_573b5cba01912312)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_573b5cba01912312)]
    #[bench::alternating(args = (10usize), setup = setup_rust_573b5cba01912312)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_573b5cba01912312)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_573b5cba01912312)]
    fn rust_573b5cba01912312(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_573b5cba01912312"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_573b5cba01912312(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_573B5CBA01912312,
        GROUP_NAME,
        "count_rust_d_4_573b5cba01912312"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_573b5cba01912312)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_573b5cba01912312)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_573b5cba01912312)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_573b5cba01912312)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_573b5cba01912312)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_573b5cba01912312)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_573b5cba01912312)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_573b5cba01912312)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_573b5cba01912312)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_573b5cba01912312)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_573b5cba01912312)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_573b5cba01912312)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_573b5cba01912312)]
    fn reference_573b5cba01912312(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_573b5cba01912312"
        );
        std::hint::black_box(result)
    }
    fn setup_native_432966ae4ce78a5d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_432966AE4CE78A5D,
        GROUP_NAME,
        "count_dotnet_pattern_432966ae4ce78a5d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_432966ae4ce78a5d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_432966ae4ce78a5d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_432966ae4ce78a5d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_432966ae4ce78a5d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_432966ae4ce78a5d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_432966ae4ce78a5d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_432966ae4ce78a5d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_432966ae4ce78a5d)]
    #[bench::space_run(args = (8usize), setup = setup_native_432966ae4ce78a5d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_432966ae4ce78a5d)]
    #[bench::alternating(args = (10usize), setup = setup_native_432966ae4ce78a5d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_432966ae4ce78a5d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_432966ae4ce78a5d)]
    fn native_432966ae4ce78a5d(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_432966ae4ce78a5d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_432966ae4ce78a5d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_432966AE4CE78A5D,
        GROUP_NAME,
        "count_rust_pattern_432966ae4ce78a5d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_432966ae4ce78a5d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_432966ae4ce78a5d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_432966ae4ce78a5d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_432966ae4ce78a5d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_432966ae4ce78a5d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_432966ae4ce78a5d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_432966ae4ce78a5d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_432966ae4ce78a5d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_432966ae4ce78a5d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_432966ae4ce78a5d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_432966ae4ce78a5d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_432966ae4ce78a5d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_432966ae4ce78a5d)]
    fn rust_432966ae4ce78a5d(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_432966ae4ce78a5d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_432966ae4ce78a5d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_432966AE4CE78A5D,
        GROUP_NAME,
        "count_rust_pattern_432966ae4ce78a5d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_432966ae4ce78a5d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_432966ae4ce78a5d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_432966ae4ce78a5d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_432966ae4ce78a5d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_432966ae4ce78a5d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_432966ae4ce78a5d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_432966ae4ce78a5d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_432966ae4ce78a5d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_432966ae4ce78a5d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_432966ae4ce78a5d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_432966ae4ce78a5d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_432966ae4ce78a5d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_432966ae4ce78a5d)]
    fn reference_432966ae4ce78a5d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_432966ae4ce78a5d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_17ff21f379ccdef8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_17FF21F379CCDEF8,
        GROUP_NAME,
        "count_dotnet_github_com_git_17ff21f379ccdef8"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_17ff21f379ccdef8)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_17ff21f379ccdef8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_17ff21f379ccdef8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_17ff21f379ccdef8)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_17ff21f379ccdef8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_17ff21f379ccdef8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_17ff21f379ccdef8)]
    #[bench::zero_run(args = (7usize), setup = setup_native_17ff21f379ccdef8)]
    #[bench::space_run(args = (8usize), setup = setup_native_17ff21f379ccdef8)]
    #[bench::newline_run(args = (9usize), setup = setup_native_17ff21f379ccdef8)]
    #[bench::alternating(args = (10usize), setup = setup_native_17ff21f379ccdef8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_17ff21f379ccdef8)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_17ff21f379ccdef8)]
    fn native_17ff21f379ccdef8(input: support::Input) -> usize {
        let result = native_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_17ff21f379ccdef8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_17ff21f379ccdef8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_17FF21F379CCDEF8,
        GROUP_NAME,
        "count_rust_github_com_git_17ff21f379ccdef8"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_17ff21f379ccdef8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_17ff21f379ccdef8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_17ff21f379ccdef8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_17ff21f379ccdef8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_17ff21f379ccdef8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_17ff21f379ccdef8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_17ff21f379ccdef8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_17ff21f379ccdef8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_17ff21f379ccdef8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_17ff21f379ccdef8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_17ff21f379ccdef8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_17ff21f379ccdef8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_17ff21f379ccdef8)]
    fn rust_17ff21f379ccdef8(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_17ff21f379ccdef8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_17ff21f379ccdef8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_17FF21F379CCDEF8,
        GROUP_NAME,
        "count_rust_github_com_git_17ff21f379ccdef8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_17ff21f379ccdef8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_17ff21f379ccdef8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_17ff21f379ccdef8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_17ff21f379ccdef8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_17ff21f379ccdef8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_17ff21f379ccdef8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_17ff21f379ccdef8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_17ff21f379ccdef8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_17ff21f379ccdef8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_17ff21f379ccdef8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_17ff21f379ccdef8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_17ff21f379ccdef8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_17ff21f379ccdef8)]
    fn reference_17ff21f379ccdef8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_17ff21f379ccdef8"
        );
        std::hint::black_box(result)
    }
    fn setup_native_0c283756c632b408(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_0C283756C632B408,
        GROUP_NAME,
        "count_dotnet_microsoft_windowsazure_comma_0c283756c632b408"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_0c283756c632b408)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_0c283756c632b408)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_0c283756c632b408)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_0c283756c632b408)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_0c283756c632b408)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_0c283756c632b408)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_0c283756c632b408)]
    #[bench::zero_run(args = (7usize), setup = setup_native_0c283756c632b408)]
    #[bench::space_run(args = (8usize), setup = setup_native_0c283756c632b408)]
    #[bench::newline_run(args = (9usize), setup = setup_native_0c283756c632b408)]
    #[bench::alternating(args = (10usize), setup = setup_native_0c283756c632b408)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_0c283756c632b408)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_0c283756c632b408)]
    fn native_0c283756c632b408(input: support::Input) -> usize {
        let result = native_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_0c283756c632b408"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0c283756c632b408(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0C283756C632B408,
        GROUP_NAME,
        "count_rust_microsoft_windowsazure_comma_0c283756c632b408"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0c283756c632b408)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0c283756c632b408)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0c283756c632b408)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0c283756c632b408)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0c283756c632b408)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0c283756c632b408)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0c283756c632b408)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0c283756c632b408)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0c283756c632b408)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0c283756c632b408)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0c283756c632b408)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0c283756c632b408)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0c283756c632b408)]
    fn rust_0c283756c632b408(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0c283756c632b408"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0c283756c632b408(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0C283756C632B408,
        GROUP_NAME,
        "count_rust_microsoft_windowsazure_comma_0c283756c632b408"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0c283756c632b408)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0c283756c632b408)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0c283756c632b408)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0c283756c632b408)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0c283756c632b408)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0c283756c632b408)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0c283756c632b408)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0c283756c632b408)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0c283756c632b408)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0c283756c632b408)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0c283756c632b408)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0c283756c632b408)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0c283756c632b408)]
    fn reference_0c283756c632b408(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0c283756c632b408"
        );
        std::hint::black_box(result)
    }
    fn setup_native_efeec461979e34dc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_EFEEC461979E34DC,
        GROUP_NAME,
        "count_dotnet_microsoft_azure_powershell_c_efeec461979e34dc"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_efeec461979e34dc)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_efeec461979e34dc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_efeec461979e34dc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_efeec461979e34dc)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_efeec461979e34dc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_efeec461979e34dc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_efeec461979e34dc)]
    #[bench::zero_run(args = (7usize), setup = setup_native_efeec461979e34dc)]
    #[bench::space_run(args = (8usize), setup = setup_native_efeec461979e34dc)]
    #[bench::newline_run(args = (9usize), setup = setup_native_efeec461979e34dc)]
    #[bench::alternating(args = (10usize), setup = setup_native_efeec461979e34dc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_efeec461979e34dc)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_efeec461979e34dc)]
    fn native_efeec461979e34dc(input: support::Input) -> usize {
        let result = native_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_efeec461979e34dc"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_efeec461979e34dc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_EFEEC461979E34DC,
        GROUP_NAME,
        "count_rust_microsoft_azure_powershell_c_efeec461979e34dc"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_efeec461979e34dc)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_efeec461979e34dc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_efeec461979e34dc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_efeec461979e34dc)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_efeec461979e34dc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_efeec461979e34dc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_efeec461979e34dc)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_efeec461979e34dc)]
    #[bench::space_run(args = (8usize), setup = setup_rust_efeec461979e34dc)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_efeec461979e34dc)]
    #[bench::alternating(args = (10usize), setup = setup_rust_efeec461979e34dc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_efeec461979e34dc)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_efeec461979e34dc)]
    fn rust_efeec461979e34dc(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_efeec461979e34dc"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_efeec461979e34dc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_EFEEC461979E34DC,
        GROUP_NAME,
        "count_rust_microsoft_azure_powershell_c_efeec461979e34dc"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_efeec461979e34dc)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_efeec461979e34dc)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_efeec461979e34dc)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_efeec461979e34dc)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_efeec461979e34dc)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_efeec461979e34dc)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_efeec461979e34dc)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_efeec461979e34dc)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_efeec461979e34dc)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_efeec461979e34dc)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_efeec461979e34dc)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_efeec461979e34dc)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_efeec461979e34dc)]
    fn reference_efeec461979e34dc(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_efeec461979e34dc"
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
                criterion::BenchmarkId::new(NATIVE_04A8A002F9FD1C5D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_04a8a002f9fd1c5d(regime);
                    bencher.iter(|| native_04a8a002f9fd1c5d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_04A8A002F9FD1C5D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_04a8a002f9fd1c5d(regime);
                    bencher.iter(|| rust_04a8a002f9fd1c5d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_04A8A002F9FD1C5D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_04a8a002f9fd1c5d(regime);
                    bencher.iter(|| reference_04a8a002f9fd1c5d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_8FCF5CB2D441AA0A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_8fcf5cb2d441aa0a(regime);
                    bencher.iter(|| native_8fcf5cb2d441aa0a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8FCF5CB2D441AA0A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8fcf5cb2d441aa0a(regime);
                    bencher.iter(|| rust_8fcf5cb2d441aa0a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8FCF5CB2D441AA0A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8fcf5cb2d441aa0a(regime);
                    bencher.iter(|| reference_8fcf5cb2d441aa0a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C537520025F81A72.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c537520025f81a72(regime);
                    bencher.iter(|| native_c537520025f81a72(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C537520025F81A72.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c537520025f81a72(regime);
                    bencher.iter(|| rust_c537520025f81a72(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C537520025F81A72.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c537520025f81a72(regime);
                    bencher.iter(|| reference_c537520025f81a72(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F390549D8BC79DEB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f390549d8bc79deb(regime);
                    bencher.iter(|| native_f390549d8bc79deb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F390549D8BC79DEB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f390549d8bc79deb(regime);
                    bencher.iter(|| rust_f390549d8bc79deb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F390549D8BC79DEB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f390549d8bc79deb(regime);
                    bencher.iter(|| reference_f390549d8bc79deb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_1142A278B105C879.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_1142a278b105c879(regime);
                    bencher.iter(|| native_1142a278b105c879(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1142A278B105C879.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1142a278b105c879(regime);
                    bencher.iter(|| rust_1142a278b105c879(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1142A278B105C879.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1142a278b105c879(regime);
                    bencher.iter(|| reference_1142a278b105c879(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_573B5CBA01912312.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_573b5cba01912312(regime);
                    bencher.iter(|| native_573b5cba01912312(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_573B5CBA01912312.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_573b5cba01912312(regime);
                    bencher.iter(|| rust_573b5cba01912312(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_573B5CBA01912312.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_573b5cba01912312(regime);
                    bencher.iter(|| reference_573b5cba01912312(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_432966AE4CE78A5D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_432966ae4ce78a5d(regime);
                    bencher.iter(|| native_432966ae4ce78a5d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_432966AE4CE78A5D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_432966ae4ce78a5d(regime);
                    bencher.iter(|| rust_432966ae4ce78a5d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_432966AE4CE78A5D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_432966ae4ce78a5d(regime);
                    bencher.iter(|| reference_432966ae4ce78a5d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_17FF21F379CCDEF8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_17ff21f379ccdef8(regime);
                    bencher.iter(|| native_17ff21f379ccdef8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_17FF21F379CCDEF8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_17ff21f379ccdef8(regime);
                    bencher.iter(|| rust_17ff21f379ccdef8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_17FF21F379CCDEF8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_17ff21f379ccdef8(regime);
                    bencher.iter(|| reference_17ff21f379ccdef8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_0C283756C632B408.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_0c283756c632b408(regime);
                    bencher.iter(|| native_0c283756c632b408(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0C283756C632B408.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0c283756c632b408(regime);
                    bencher.iter(|| rust_0c283756c632b408(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0C283756C632B408.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0c283756c632b408(regime);
                    bencher.iter(|| reference_0c283756c632b408(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_EFEEC461979E34DC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_efeec461979e34dc(regime);
                    bencher.iter(|| native_efeec461979e34dc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_EFEEC461979E34DC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_efeec461979e34dc(regime);
                    bencher.iter(|| rust_efeec461979e34dc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_EFEEC461979E34DC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_efeec461979e34dc(regime);
                    bencher.iter(|| reference_efeec461979e34dc(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_04A8A002F9FD1C5D , RUST_04A8A002F9FD1C5D , REFERENCE_04A8A002F9FD1C5D , NATIVE_8FCF5CB2D441AA0A , RUST_8FCF5CB2D441AA0A , REFERENCE_8FCF5CB2D441AA0A , NATIVE_C537520025F81A72 , RUST_C537520025F81A72 , REFERENCE_C537520025F81A72 , NATIVE_F390549D8BC79DEB , RUST_F390549D8BC79DEB , REFERENCE_F390549D8BC79DEB , NATIVE_1142A278B105C879 , RUST_1142A278B105C879 , REFERENCE_1142A278B105C879 , NATIVE_573B5CBA01912312 , RUST_573B5CBA01912312 , REFERENCE_573B5CBA01912312 , NATIVE_432966AE4CE78A5D , RUST_432966AE4CE78A5D , REFERENCE_432966AE4CE78A5D , NATIVE_17FF21F379CCDEF8 , RUST_17FF21F379CCDEF8 , REFERENCE_17FF21F379CCDEF8 , NATIVE_0C283756C632B408 , RUST_0C283756C632B408 , REFERENCE_0C283756C632B408 , NATIVE_EFEEC461979E34DC , RUST_EFEEC461979E34DC , REFERENCE_EFEEC461979E34DC] , } , } ,);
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
