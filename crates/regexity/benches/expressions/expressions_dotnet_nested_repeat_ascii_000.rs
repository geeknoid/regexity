//! Count workloads for related dotnet expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_dotnet_nested_repeat_ascii_000";
regexity::regex!(
    Native0,
    "(?<token>\\{(?:Series)(?<separator>[- ._])(Clean)?Title(The)?(Without)?(Year)?(?::(?<customFormat>[0-9-]+))?\\})",
    dialect = DotNet
);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(
    Rust0,
    "(?<token>\\{(?:Series)(?<separator>[- ._])(Clean)?Title(The)?(Without)?(Year)?(?::(?<customFormat>[0-9-]+))?\\})",
    dialect = Rust
);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(
    Native1,
    "(?<token>\\{(?:Movie)(?<separator>[- ._])(?:Clean)?(?:OriginalTitle|Title(?:The)?)(?::(?<customFormat>[a-z0-9|-]+))?\\})",
    dialect = DotNet
);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(
    Rust1,
    "(?<token>\\{(?:Movie)(?<separator>[- ._])(?:Clean)?(?:OriginalTitle|Title(?:The)?)(?::(?<customFormat>[a-z0-9|-]+))?\\})",
    dialect = Rust
);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(
    Native2,
    "(?<absolute>\\{absolute(?:\\:0+)?})",
    dialect = DotNet
);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, "(?<absolute>\\{absolute(?:\\:0+)?})", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(
    Native3,
    "(?<episode>\\{episode(?:\\:0+)?})",
    dialect = DotNet
);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Rust3, "(?<episode>\\{episode(?:\\:0+)?})", dialect = Rust);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(Native4, "(?<season>\\{season(?:\\:0+)?})", dialect = DotNet);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Rust4, "(?<season>\\{season(?:\\:0+)?})", dialect = Rust);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(
    Native5,
    "(nzbdrone|sonarr)_backup_(v[0-9.]+_)?[._0-9]+\\.zip",
    dialect = DotNet
);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(
    Rust5,
    "(nzbdrone|sonarr)_backup_(v[0-9.]+_)?[._0-9]+\\.zip",
    dialect = Rust
);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(
    Native6,
    "[\\(\\[\\{]REQ(UEST(ED)?)?[\\)\\]\\}]",
    dialect = DotNet
);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(
    Rust6,
    "[\\(\\[\\{]REQ(UEST(ED)?)?[\\)\\]\\}]",
    dialect = Rust
);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(
    Native7,
    "[A-z]{2}([-_][A-z]{4})?([-_][A-z]{2})?",
    dialect = DotNet
);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(
    Rust7,
    "[A-z]{2}([-_][A-z]{4})?([-_][A-z]{2})?",
    dialect = Rust
);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(Native8, "-?[0-9]+(?:\\.[0-9]+)?", dialect = DotNet);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Rust8, "-?[0-9]+(?:\\.[0-9]+)?", dialect = Rust);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(
    Native9,
    "\\{(?<prefix>[- ._\\[(]*)(?<token>(?:quality)(?:(?<separator>[- ._]+)(?:title))?)(?<suffix>[- ._)\\]]*)\\}",
    dialect = DotNet
);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(
    Rust9,
    "\\{(?<prefix>[- ._\\[(]*)(?<token>(?:quality)(?:(?<separator>[- ._]+)(?:title))?)(?<suffix>[- ._)\\]]*)\\}",
    dialect = Rust
);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(Native10, "\u{1b}\\[([0-9]+)?m", dialect = DotNet);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Rust10, "\u{1b}\\[([0-9]+)?m", dialect = Rust);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(Native11, "(\\r?\\n){2,}", dialect = DotNet);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Rust11, "(\\r?\\n){2,}", dialect = Rust);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
static ENTRIES: [support::Entry; 12usize] = [
    support::Entry {
        local: 0usize,
        index: 1370usize,
        id: "455aca8b401183ce",
        pattern: "(?<token>\\{(?:Series)(?<separator>[- ._])(Clean)?Title(The)?(Without)?(Year)?(?::(?<customFormat>[0-9-]+))?\\})",
        engine: ".NET Regex",
        url: "https://github.com/Sonarr/Sonarr/blob/022f69e14bc333588bc775b9cab98f5e8f12df0c/src/NzbDrone.Core/Organizer/FileNameBuilder.cs",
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
        index: 1369usize,
        id: "da6a28f226626f8b",
        pattern: "(?<token>\\{(?:Movie)(?<separator>[- ._])(?:Clean)?(?:OriginalTitle|Title(?:The)?)(?::(?<customFormat>[a-z0-9|-]+))?\\})",
        engine: ".NET Regex",
        url: "https://github.com/Radarr/Radarr/blob/94ef97b1f1187aeeca20d658a747620df8980238/src/NzbDrone.Core/Organizer/FileNameBuilder.cs",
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
        index: 1312usize,
        id: "77849ab3b062ffdf",
        pattern: "(?<absolute>\\{absolute(?:\\:0+)?})",
        engine: ".NET Regex",
        url: "https://github.com/Sonarr/Sonarr/blob/022f69e14bc333588bc775b9cab98f5e8f12df0c/src/NzbDrone.Core/Organizer/FileNameBuilder.cs",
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
        index: 1319usize,
        id: "ec780915e38f6647",
        pattern: "(?<episode>\\{episode(?:\\:0+)?})",
        engine: ".NET Regex",
        url: "https://github.com/Sonarr/Sonarr/blob/022f69e14bc333588bc775b9cab98f5e8f12df0c/src/NzbDrone.Core/Organizer/FileNameBuilder.cs",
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
        index: 1360usize,
        id: "ff9c08a4888e664f",
        pattern: "(?<season>\\{season(?:\\:0+)?})",
        engine: ".NET Regex",
        url: "https://github.com/Sonarr/Sonarr/blob/022f69e14bc333588bc775b9cab98f5e8f12df0c/src/NzbDrone.Core/Organizer/FileNameBuilder.cs",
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
        index: 3159usize,
        id: "b32b698a1d3e5ea2",
        pattern: "(nzbdrone|sonarr)_backup_(v[0-9.]+_)?[._0-9]+\\.zip",
        engine: ".NET Regex",
        url: "https://github.com/Sonarr/Sonarr/blob/022f69e14bc333588bc775b9cab98f5e8f12df0c/src/NzbDrone.Core/Backup/BackupService.cs",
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
        index: 5622usize,
        id: "3e9da2787baf0bc0",
        pattern: "[\\(\\[\\{]REQ(UEST(ED)?)?[\\)\\]\\}]",
        engine: ".NET Regex",
        url: "https://github.com/Jackett/Jackett/blob/6fe4926bc50d78b2f09ec4c1b2d6436f82cb65a9/src/Jackett.Common/Indexers/Definitions/IPTorrents.cs",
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
        index: 5601usize,
        id: "54034a224f8d27a9",
        pattern: "[A-z]{2}([-_][A-z]{4})?([-_][A-z]{2})?",
        engine: ".NET Regex",
        url: "https://github.com/duplicati/duplicati/blob/19b7cbe239ab1e054d6701b63d6da318bc4f9c36/Duplicati/Library/Localization/LocalizationService.cs",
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
        index: 3354usize,
        id: "a7731b5c5f001d52",
        pattern: "-?[0-9]+(?:\\.[0-9]+)?",
        engine: ".NET Regex",
        url: "https://github.com/jellyfin/jellyfin/blob/904699ba21be3479f6133f3903f87f8adfe81c53/MediaBrowser.Controller/MediaEncoding/EncodingHelper.cs",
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
        index: 8456usize,
        id: "61e59d5180245a1a",
        pattern: "\\{(?<prefix>[- ._\\[(]*)(?<token>(?:quality)(?:(?<separator>[- ._]+)(?:title))?)(?<suffix>[- ._)\\]]*)\\}",
        engine: ".NET Regex",
        url: "https://github.com/Sonarr/Sonarr/blob/022f69e14bc333588bc775b9cab98f5e8f12df0c/src/NzbDrone.Core/Datastore/Migration/069_quality_proper.cs",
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
    support::Entry {
        local: 10usize,
        index: 81usize,
        id: "489ea64f95fedabb",
        pattern: "\u{1b}\\[([0-9]+)?m",
        engine: ".NET Regex",
        url: "https://github.com/dotnet/efcore/blob/92af53b4e2f9b761f8aaf2f4b8bd804d2cd39a2c/src/ef/AnsiTextWriter.cs",
        dialect: "dotnet",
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
        index: 2811usize,
        id: "22a95993a9b4d94d",
        pattern: "(\\r?\\n){2,}",
        engine: ".NET Regex",
        url: "https://github.com/microsoft/PowerToys/blob/885459a2f4d63bc9548e3b015490c6e16876ad9a/src/modules/cmdpal/ext/Microsoft.CmdPal.Ext.ClipboardHistory/Helpers/Analyzers/TextMetadataAnalyzer.cs",
        dialect: "dotnet",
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
];
mod measurements {
    use super::*;
    fn setup_rust_455aca8b401183ce(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_455ACA8B401183CE,
        GROUP_NAME,
        "count_rust_token_series_separator_clean_455aca8b401183ce"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_455aca8b401183ce)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_455aca8b401183ce)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_455aca8b401183ce)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_455aca8b401183ce)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_455aca8b401183ce)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_455aca8b401183ce)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_455aca8b401183ce)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_455aca8b401183ce)]
    #[bench::space_run(args = (8usize), setup = setup_rust_455aca8b401183ce)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_455aca8b401183ce)]
    #[bench::alternating(args = (10usize), setup = setup_rust_455aca8b401183ce)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_455aca8b401183ce)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_455aca8b401183ce)]
    fn rust_455aca8b401183ce(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_455aca8b401183ce"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_455aca8b401183ce(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_455ACA8B401183CE,
        GROUP_NAME,
        "count_rust_token_series_separator_clean_455aca8b401183ce"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_455aca8b401183ce)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_455aca8b401183ce)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_455aca8b401183ce)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_455aca8b401183ce)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_455aca8b401183ce)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_455aca8b401183ce)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_455aca8b401183ce)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_455aca8b401183ce)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_455aca8b401183ce)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_455aca8b401183ce)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_455aca8b401183ce)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_455aca8b401183ce)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_455aca8b401183ce)]
    fn reference_455aca8b401183ce(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_455aca8b401183ce"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_da6a28f226626f8b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_DA6A28F226626F8B,
        GROUP_NAME,
        "count_rust_token_movie_separator_clean_da6a28f226626f8b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_da6a28f226626f8b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_da6a28f226626f8b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_da6a28f226626f8b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_da6a28f226626f8b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_da6a28f226626f8b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_da6a28f226626f8b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_da6a28f226626f8b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_da6a28f226626f8b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_da6a28f226626f8b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_da6a28f226626f8b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_da6a28f226626f8b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_da6a28f226626f8b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_da6a28f226626f8b)]
    fn rust_da6a28f226626f8b(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_da6a28f226626f8b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_da6a28f226626f8b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DA6A28F226626F8B,
        GROUP_NAME,
        "count_rust_token_movie_separator_clean_da6a28f226626f8b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_da6a28f226626f8b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_da6a28f226626f8b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_da6a28f226626f8b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_da6a28f226626f8b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_da6a28f226626f8b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_da6a28f226626f8b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_da6a28f226626f8b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_da6a28f226626f8b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_da6a28f226626f8b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_da6a28f226626f8b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_da6a28f226626f8b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_da6a28f226626f8b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_da6a28f226626f8b)]
    fn reference_da6a28f226626f8b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_da6a28f226626f8b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_77849ab3b062ffdf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_77849AB3B062FFDF,
        GROUP_NAME,
        "count_rust_absolute_absolute_0_77849ab3b062ffdf"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_77849ab3b062ffdf)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_77849ab3b062ffdf)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_77849ab3b062ffdf)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_77849ab3b062ffdf)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_77849ab3b062ffdf)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_77849ab3b062ffdf)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_77849ab3b062ffdf)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_77849ab3b062ffdf)]
    #[bench::space_run(args = (8usize), setup = setup_rust_77849ab3b062ffdf)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_77849ab3b062ffdf)]
    #[bench::alternating(args = (10usize), setup = setup_rust_77849ab3b062ffdf)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_77849ab3b062ffdf)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_77849ab3b062ffdf)]
    fn rust_77849ab3b062ffdf(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_77849ab3b062ffdf"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_77849ab3b062ffdf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_77849AB3B062FFDF,
        GROUP_NAME,
        "count_rust_absolute_absolute_0_77849ab3b062ffdf"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_77849ab3b062ffdf)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_77849ab3b062ffdf)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_77849ab3b062ffdf)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_77849ab3b062ffdf)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_77849ab3b062ffdf)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_77849ab3b062ffdf)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_77849ab3b062ffdf)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_77849ab3b062ffdf)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_77849ab3b062ffdf)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_77849ab3b062ffdf)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_77849ab3b062ffdf)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_77849ab3b062ffdf)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_77849ab3b062ffdf)]
    fn reference_77849ab3b062ffdf(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_77849ab3b062ffdf"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ec780915e38f6647(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_EC780915E38F6647,
        GROUP_NAME,
        "count_rust_episode_episode_0_ec780915e38f6647"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ec780915e38f6647)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ec780915e38f6647)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ec780915e38f6647)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ec780915e38f6647)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ec780915e38f6647)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ec780915e38f6647)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ec780915e38f6647)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ec780915e38f6647)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ec780915e38f6647)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ec780915e38f6647)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ec780915e38f6647)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ec780915e38f6647)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ec780915e38f6647)]
    fn rust_ec780915e38f6647(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ec780915e38f6647"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ec780915e38f6647(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_EC780915E38F6647,
        GROUP_NAME,
        "count_rust_episode_episode_0_ec780915e38f6647"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ec780915e38f6647)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ec780915e38f6647)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ec780915e38f6647)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ec780915e38f6647)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ec780915e38f6647)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ec780915e38f6647)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ec780915e38f6647)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ec780915e38f6647)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ec780915e38f6647)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ec780915e38f6647)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ec780915e38f6647)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ec780915e38f6647)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ec780915e38f6647)]
    fn reference_ec780915e38f6647(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ec780915e38f6647"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ff9c08a4888e664f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_FF9C08A4888E664F,
        GROUP_NAME,
        "count_rust_season_season_0_ff9c08a4888e664f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ff9c08a4888e664f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ff9c08a4888e664f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ff9c08a4888e664f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ff9c08a4888e664f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ff9c08a4888e664f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ff9c08a4888e664f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ff9c08a4888e664f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ff9c08a4888e664f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ff9c08a4888e664f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ff9c08a4888e664f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ff9c08a4888e664f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ff9c08a4888e664f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ff9c08a4888e664f)]
    fn rust_ff9c08a4888e664f(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ff9c08a4888e664f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ff9c08a4888e664f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FF9C08A4888E664F,
        GROUP_NAME,
        "count_rust_season_season_0_ff9c08a4888e664f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ff9c08a4888e664f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ff9c08a4888e664f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ff9c08a4888e664f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ff9c08a4888e664f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ff9c08a4888e664f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ff9c08a4888e664f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ff9c08a4888e664f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ff9c08a4888e664f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ff9c08a4888e664f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ff9c08a4888e664f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ff9c08a4888e664f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ff9c08a4888e664f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ff9c08a4888e664f)]
    fn reference_ff9c08a4888e664f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ff9c08a4888e664f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b32b698a1d3e5ea2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B32B698A1D3E5EA2,
        GROUP_NAME,
        "count_rust_nzbdrone_sonarr_backup_v_b32b698a1d3e5ea2"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b32b698a1d3e5ea2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b32b698a1d3e5ea2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b32b698a1d3e5ea2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b32b698a1d3e5ea2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b32b698a1d3e5ea2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b32b698a1d3e5ea2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b32b698a1d3e5ea2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b32b698a1d3e5ea2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b32b698a1d3e5ea2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b32b698a1d3e5ea2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b32b698a1d3e5ea2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b32b698a1d3e5ea2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b32b698a1d3e5ea2)]
    fn rust_b32b698a1d3e5ea2(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b32b698a1d3e5ea2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b32b698a1d3e5ea2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B32B698A1D3E5EA2,
        GROUP_NAME,
        "count_rust_nzbdrone_sonarr_backup_v_b32b698a1d3e5ea2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b32b698a1d3e5ea2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b32b698a1d3e5ea2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b32b698a1d3e5ea2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b32b698a1d3e5ea2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b32b698a1d3e5ea2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b32b698a1d3e5ea2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b32b698a1d3e5ea2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b32b698a1d3e5ea2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b32b698a1d3e5ea2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b32b698a1d3e5ea2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b32b698a1d3e5ea2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b32b698a1d3e5ea2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b32b698a1d3e5ea2)]
    fn reference_b32b698a1d3e5ea2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b32b698a1d3e5ea2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3e9da2787baf0bc0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3E9DA2787BAF0BC0,
        GROUP_NAME,
        "count_rust_req_uest_ed_3e9da2787baf0bc0"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3e9da2787baf0bc0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3e9da2787baf0bc0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3e9da2787baf0bc0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3e9da2787baf0bc0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3e9da2787baf0bc0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3e9da2787baf0bc0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3e9da2787baf0bc0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3e9da2787baf0bc0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3e9da2787baf0bc0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3e9da2787baf0bc0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3e9da2787baf0bc0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3e9da2787baf0bc0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3e9da2787baf0bc0)]
    fn rust_3e9da2787baf0bc0(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3e9da2787baf0bc0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3e9da2787baf0bc0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3E9DA2787BAF0BC0,
        GROUP_NAME,
        "count_rust_req_uest_ed_3e9da2787baf0bc0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3e9da2787baf0bc0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3e9da2787baf0bc0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3e9da2787baf0bc0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3e9da2787baf0bc0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3e9da2787baf0bc0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3e9da2787baf0bc0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3e9da2787baf0bc0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3e9da2787baf0bc0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3e9da2787baf0bc0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3e9da2787baf0bc0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3e9da2787baf0bc0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3e9da2787baf0bc0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3e9da2787baf0bc0)]
    fn reference_3e9da2787baf0bc0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3e9da2787baf0bc0"
        );
        std::hint::black_box(result)
    }
    fn setup_native_54034a224f8d27a9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_54034A224F8D27A9,
        GROUP_NAME,
        "count_dotnet_a_z_2_a_54034a224f8d27a9"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_54034a224f8d27a9)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_54034a224f8d27a9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_54034a224f8d27a9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_54034a224f8d27a9)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_54034a224f8d27a9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_54034a224f8d27a9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_54034a224f8d27a9)]
    #[bench::zero_run(args = (7usize), setup = setup_native_54034a224f8d27a9)]
    #[bench::space_run(args = (8usize), setup = setup_native_54034a224f8d27a9)]
    #[bench::newline_run(args = (9usize), setup = setup_native_54034a224f8d27a9)]
    #[bench::alternating(args = (10usize), setup = setup_native_54034a224f8d27a9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_54034a224f8d27a9)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_54034a224f8d27a9)]
    fn native_54034a224f8d27a9(input: support::Input) -> usize {
        let result = native_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_54034a224f8d27a9"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_54034a224f8d27a9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_54034A224F8D27A9,
        GROUP_NAME,
        "count_rust_a_z_2_a_54034a224f8d27a9"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_54034a224f8d27a9)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_54034a224f8d27a9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_54034a224f8d27a9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_54034a224f8d27a9)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_54034a224f8d27a9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_54034a224f8d27a9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_54034a224f8d27a9)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_54034a224f8d27a9)]
    #[bench::space_run(args = (8usize), setup = setup_rust_54034a224f8d27a9)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_54034a224f8d27a9)]
    #[bench::alternating(args = (10usize), setup = setup_rust_54034a224f8d27a9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_54034a224f8d27a9)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_54034a224f8d27a9)]
    fn rust_54034a224f8d27a9(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_54034a224f8d27a9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_54034a224f8d27a9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_54034A224F8D27A9,
        GROUP_NAME,
        "count_rust_a_z_2_a_54034a224f8d27a9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_54034a224f8d27a9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_54034a224f8d27a9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_54034a224f8d27a9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_54034a224f8d27a9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_54034a224f8d27a9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_54034a224f8d27a9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_54034a224f8d27a9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_54034a224f8d27a9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_54034a224f8d27a9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_54034a224f8d27a9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_54034a224f8d27a9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_54034a224f8d27a9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_54034a224f8d27a9)]
    fn reference_54034a224f8d27a9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_54034a224f8d27a9"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a7731b5c5f001d52(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A7731B5C5F001D52,
        GROUP_NAME,
        "count_rust_0_9_0_9_a7731b5c5f001d52"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a7731b5c5f001d52)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a7731b5c5f001d52)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a7731b5c5f001d52)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a7731b5c5f001d52)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a7731b5c5f001d52)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a7731b5c5f001d52)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a7731b5c5f001d52)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a7731b5c5f001d52)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a7731b5c5f001d52)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a7731b5c5f001d52)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a7731b5c5f001d52)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a7731b5c5f001d52)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a7731b5c5f001d52)]
    fn rust_a7731b5c5f001d52(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a7731b5c5f001d52"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a7731b5c5f001d52(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A7731B5C5F001D52,
        GROUP_NAME,
        "count_rust_0_9_0_9_a7731b5c5f001d52"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a7731b5c5f001d52)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a7731b5c5f001d52)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a7731b5c5f001d52)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a7731b5c5f001d52)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a7731b5c5f001d52)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a7731b5c5f001d52)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a7731b5c5f001d52)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a7731b5c5f001d52)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a7731b5c5f001d52)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a7731b5c5f001d52)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a7731b5c5f001d52)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a7731b5c5f001d52)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a7731b5c5f001d52)]
    fn reference_a7731b5c5f001d52(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a7731b5c5f001d52"
        );
        std::hint::black_box(result)
    }
    fn setup_native_61e59d5180245a1a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_61E59D5180245A1A,
        GROUP_NAME,
        "count_dotnet_prefix_token_quality_separat_61e59d5180245a1a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_61e59d5180245a1a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_61e59d5180245a1a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_61e59d5180245a1a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_61e59d5180245a1a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_61e59d5180245a1a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_61e59d5180245a1a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_61e59d5180245a1a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_61e59d5180245a1a)]
    #[bench::space_run(args = (8usize), setup = setup_native_61e59d5180245a1a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_61e59d5180245a1a)]
    #[bench::alternating(args = (10usize), setup = setup_native_61e59d5180245a1a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_61e59d5180245a1a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_61e59d5180245a1a)]
    fn native_61e59d5180245a1a(input: support::Input) -> usize {
        let result = native_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_61e59d5180245a1a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_61e59d5180245a1a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_61E59D5180245A1A,
        GROUP_NAME,
        "count_rust_prefix_token_quality_separat_61e59d5180245a1a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_61e59d5180245a1a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_61e59d5180245a1a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_61e59d5180245a1a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_61e59d5180245a1a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_61e59d5180245a1a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_61e59d5180245a1a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_61e59d5180245a1a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_61e59d5180245a1a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_61e59d5180245a1a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_61e59d5180245a1a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_61e59d5180245a1a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_61e59d5180245a1a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_61e59d5180245a1a)]
    fn rust_61e59d5180245a1a(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_61e59d5180245a1a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_61e59d5180245a1a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_61E59D5180245A1A,
        GROUP_NAME,
        "count_rust_prefix_token_quality_separat_61e59d5180245a1a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_61e59d5180245a1a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_61e59d5180245a1a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_61e59d5180245a1a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_61e59d5180245a1a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_61e59d5180245a1a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_61e59d5180245a1a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_61e59d5180245a1a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_61e59d5180245a1a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_61e59d5180245a1a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_61e59d5180245a1a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_61e59d5180245a1a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_61e59d5180245a1a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_61e59d5180245a1a)]
    fn reference_61e59d5180245a1a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_61e59d5180245a1a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_489ea64f95fedabb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_489EA64F95FEDABB, GROUP_NAME, "count_rust_0_9_m_489ea64f95fedabb")]
    #[bench::empty(args = (0usize), setup = setup_rust_489ea64f95fedabb)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_489ea64f95fedabb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_489ea64f95fedabb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_489ea64f95fedabb)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_489ea64f95fedabb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_489ea64f95fedabb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_489ea64f95fedabb)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_489ea64f95fedabb)]
    #[bench::space_run(args = (8usize), setup = setup_rust_489ea64f95fedabb)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_489ea64f95fedabb)]
    #[bench::alternating(args = (10usize), setup = setup_rust_489ea64f95fedabb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_489ea64f95fedabb)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_489ea64f95fedabb)]
    fn rust_489ea64f95fedabb(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_489ea64f95fedabb"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_489ea64f95fedabb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_489EA64F95FEDABB,
        GROUP_NAME,
        "count_rust_0_9_m_489ea64f95fedabb"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_489ea64f95fedabb)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_489ea64f95fedabb)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_489ea64f95fedabb)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_489ea64f95fedabb)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_489ea64f95fedabb)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_489ea64f95fedabb)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_489ea64f95fedabb)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_489ea64f95fedabb)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_489ea64f95fedabb)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_489ea64f95fedabb)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_489ea64f95fedabb)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_489ea64f95fedabb)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_489ea64f95fedabb)]
    fn reference_489ea64f95fedabb(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_489ea64f95fedabb"
        );
        std::hint::black_box(result)
    }
    fn setup_native_22a95993a9b4d94d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_22A95993A9B4D94D,
        GROUP_NAME,
        "count_dotnet_r_n_2_22a95993a9b4d94d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_22a95993a9b4d94d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_22a95993a9b4d94d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_22a95993a9b4d94d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_22a95993a9b4d94d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_22a95993a9b4d94d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_22a95993a9b4d94d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_22a95993a9b4d94d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_22a95993a9b4d94d)]
    #[bench::space_run(args = (8usize), setup = setup_native_22a95993a9b4d94d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_22a95993a9b4d94d)]
    #[bench::alternating(args = (10usize), setup = setup_native_22a95993a9b4d94d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_22a95993a9b4d94d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_22a95993a9b4d94d)]
    fn native_22a95993a9b4d94d(input: support::Input) -> usize {
        let result = native_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_22a95993a9b4d94d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_22a95993a9b4d94d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_22A95993A9B4D94D, GROUP_NAME, "count_rust_r_n_2_22a95993a9b4d94d")]
    #[bench::empty(args = (0usize), setup = setup_rust_22a95993a9b4d94d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_22a95993a9b4d94d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_22a95993a9b4d94d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_22a95993a9b4d94d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_22a95993a9b4d94d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_22a95993a9b4d94d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_22a95993a9b4d94d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_22a95993a9b4d94d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_22a95993a9b4d94d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_22a95993a9b4d94d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_22a95993a9b4d94d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_22a95993a9b4d94d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_22a95993a9b4d94d)]
    fn rust_22a95993a9b4d94d(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_22a95993a9b4d94d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_22a95993a9b4d94d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_22A95993A9B4D94D,
        GROUP_NAME,
        "count_rust_r_n_2_22a95993a9b4d94d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_22a95993a9b4d94d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_22a95993a9b4d94d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_22a95993a9b4d94d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_22a95993a9b4d94d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_22a95993a9b4d94d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_22a95993a9b4d94d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_22a95993a9b4d94d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_22a95993a9b4d94d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_22a95993a9b4d94d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_22a95993a9b4d94d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_22a95993a9b4d94d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_22a95993a9b4d94d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_22a95993a9b4d94d)]
    fn reference_22a95993a9b4d94d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_22a95993a9b4d94d"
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
                criterion::BenchmarkId::new(RUST_455ACA8B401183CE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_455aca8b401183ce(regime);
                    bencher.iter(|| rust_455aca8b401183ce(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_455ACA8B401183CE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_455aca8b401183ce(regime);
                    bencher.iter(|| reference_455aca8b401183ce(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DA6A28F226626F8B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_da6a28f226626f8b(regime);
                    bencher.iter(|| rust_da6a28f226626f8b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DA6A28F226626F8B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_da6a28f226626f8b(regime);
                    bencher.iter(|| reference_da6a28f226626f8b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_77849AB3B062FFDF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_77849ab3b062ffdf(regime);
                    bencher.iter(|| rust_77849ab3b062ffdf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_77849AB3B062FFDF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_77849ab3b062ffdf(regime);
                    bencher.iter(|| reference_77849ab3b062ffdf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_EC780915E38F6647.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ec780915e38f6647(regime);
                    bencher.iter(|| rust_ec780915e38f6647(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_EC780915E38F6647.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ec780915e38f6647(regime);
                    bencher.iter(|| reference_ec780915e38f6647(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FF9C08A4888E664F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ff9c08a4888e664f(regime);
                    bencher.iter(|| rust_ff9c08a4888e664f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FF9C08A4888E664F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ff9c08a4888e664f(regime);
                    bencher.iter(|| reference_ff9c08a4888e664f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B32B698A1D3E5EA2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b32b698a1d3e5ea2(regime);
                    bencher.iter(|| rust_b32b698a1d3e5ea2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B32B698A1D3E5EA2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b32b698a1d3e5ea2(regime);
                    bencher.iter(|| reference_b32b698a1d3e5ea2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3E9DA2787BAF0BC0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3e9da2787baf0bc0(regime);
                    bencher.iter(|| rust_3e9da2787baf0bc0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3E9DA2787BAF0BC0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3e9da2787baf0bc0(regime);
                    bencher.iter(|| reference_3e9da2787baf0bc0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_54034A224F8D27A9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_54034a224f8d27a9(regime);
                    bencher.iter(|| native_54034a224f8d27a9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_54034A224F8D27A9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_54034a224f8d27a9(regime);
                    bencher.iter(|| rust_54034a224f8d27a9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_54034A224F8D27A9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_54034a224f8d27a9(regime);
                    bencher.iter(|| reference_54034a224f8d27a9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A7731B5C5F001D52.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a7731b5c5f001d52(regime);
                    bencher.iter(|| rust_a7731b5c5f001d52(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A7731B5C5F001D52.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a7731b5c5f001d52(regime);
                    bencher.iter(|| reference_a7731b5c5f001d52(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_61E59D5180245A1A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_61e59d5180245a1a(regime);
                    bencher.iter(|| native_61e59d5180245a1a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_61E59D5180245A1A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_61e59d5180245a1a(regime);
                    bencher.iter(|| rust_61e59d5180245a1a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_61E59D5180245A1A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_61e59d5180245a1a(regime);
                    bencher.iter(|| reference_61e59d5180245a1a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_489EA64F95FEDABB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_489ea64f95fedabb(regime);
                    bencher.iter(|| rust_489ea64f95fedabb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_489EA64F95FEDABB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_489ea64f95fedabb(regime);
                    bencher.iter(|| reference_489ea64f95fedabb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_22A95993A9B4D94D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_22a95993a9b4d94d(regime);
                    bencher.iter(|| native_22a95993a9b4d94d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_22A95993A9B4D94D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_22a95993a9b4d94d(regime);
                    bencher.iter(|| rust_22a95993a9b4d94d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_22A95993A9B4D94D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_22a95993a9b4d94d(regime);
                    bencher.iter(|| reference_22a95993a9b4d94d(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [RUST_455ACA8B401183CE , REFERENCE_455ACA8B401183CE , RUST_DA6A28F226626F8B , REFERENCE_DA6A28F226626F8B , RUST_77849AB3B062FFDF , REFERENCE_77849AB3B062FFDF , RUST_EC780915E38F6647 , REFERENCE_EC780915E38F6647 , RUST_FF9C08A4888E664F , REFERENCE_FF9C08A4888E664F , RUST_B32B698A1D3E5EA2 , REFERENCE_B32B698A1D3E5EA2 , RUST_3E9DA2787BAF0BC0 , REFERENCE_3E9DA2787BAF0BC0 , NATIVE_54034A224F8D27A9 , RUST_54034A224F8D27A9 , REFERENCE_54034A224F8D27A9 , RUST_A7731B5C5F001D52 , REFERENCE_A7731B5C5F001D52 , NATIVE_61E59D5180245A1A , RUST_61E59D5180245A1A , REFERENCE_61E59D5180245A1A , RUST_489EA64F95FEDABB , REFERENCE_489EA64F95FEDABB , NATIVE_22A95993A9B4D94D , RUST_22A95993A9B4D94D , REFERENCE_22A95993A9B4D94D] , } , } ,);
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
