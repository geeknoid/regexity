//! Count workloads for related dotnet expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_dotnet_assertion_ascii_anchored_000";
regexity::regex!(Native0, "^\\<\\/a\\>$", dialect = DotNet);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "^\\<\\/a\\>$", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(Native1, "^\\[automated\\] ", dialect = DotNet);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "^\\[automated\\] ", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(Native2, "^\\[ZoneTransfer\\]", dialect = DotNet);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, "^\\[ZoneTransfer\\]", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(Native3, "^b00bs$", dialect = DotNet);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Rust3, "^b00bs$", dialect = Rust);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(Native4, "\\bThe Movie$", dialect = DotNet);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Rust4, "\\bThe Movie$", dialect = Rust);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(Native5, "\\bDCOLON\\b", dialect = DotNet);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Rust5, "\\bDCOLON\\b", dialect = Rust);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(Native6, "\\bWEBDL\\b", dialect = DotNet);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Rust6, "\\bWEBDL\\b", dialect = Rust);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(Native7, "\\bWEBDLRip\\b", dialect = DotNet);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Rust7, "\\bWEBDLRip\\b", dialect = Rust);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(Native8, "\\b-Rip\\b", dialect = DotNet);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Rust8, "\\b-Rip\\b", dialect = Rust);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(Native9, "\\bElement\\b", dialect = DotNet);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Rust9, "\\bElement\\b", dialect = Rust);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(Native10, "\\bELLIPSIS\\b", dialect = DotNet);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Rust10, "\\bELLIPSIS\\b", dialect = Rust);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(Native11, "\\bWEB-DLRip\\b", dialect = DotNet);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Rust11, "\\bWEB-DLRip\\b", dialect = Rust);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(Native12, "\\bHDTVRip\\b", dialect = DotNet);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Rust12, "\\bHDTVRip\\b", dialect = Rust);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(Native13, "\\bServer\\b", dialect = DotNet);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(Rust13, "\\bServer\\b", dialect = Rust);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(Native14, "\\bsample\\b", dialect = DotNet);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(Rust14, "\\bsample\\b", dialect = Rust);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(Native15, "\\bBlu-ray Disc\\b", dialect = DotNet);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Rust15, "\\bBlu-ray Disc\\b", dialect = Rust);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(Native16, "\\bBDMV\\b", dialect = DotNet);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(Rust16, "\\bBDMV\\b", dialect = Rust);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(Native17, "\\bRUS\\b", dialect = DotNet);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(Rust17, "\\bRUS\\b", dialect = Rust);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(Native18, "\\bSD\\b", dialect = DotNet);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(Rust18, "\\bSD\\b", dialect = Rust);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(Native19, "\\[R\\]$", dialect = DotNet);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(Rust19, "\\[R\\]$", dialect = Rust);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
static ENTRIES: [support::Entry; 20usize] = [
    support::Entry {
        local: 0usize,
        index: 11858usize,
        id: "5d2bf967444a5f1f",
        pattern: "^\\<\\/a\\>$",
        engine: ".NET Regex",
        url: "https://github.com/dotnet/docfx/blob/99467658e2303a46aa238e330e8172c341d586de/src/Docfx.MarkdigEngine.Extensions/HeadingId/HeadingIdRewriter.cs",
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
        index: 11926usize,
        id: "9d2159f33e2b3023",
        pattern: "^\\[automated\\] ",
        engine: ".NET Regex",
        url: "https://github.com/dotnet/roslyn/blob/db9d3ac1849fe38e93508992e76309063da6ed4c/src/Tools/dotnet-roslyn-tools/Tool/PRFinder/Hosts/GitHub.cs",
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
        index: 11916usize,
        id: "c8943e37d71969c6",
        pattern: "^\\[ZoneTransfer\\]",
        engine: ".NET Regex",
        url: "https://github.com/PowerShell/PowerShell/blob/5e7d60bac8b5cfe798e92188882a774d19cf1642/src/System.Management.Automation/utils/ClrFacade.cs",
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
        index: 12392usize,
        id: "222357a5d66de0ae",
        pattern: "^b00bs$",
        engine: ".NET Regex",
        url: "https://github.com/Radarr/Radarr/blob/94ef97b1f1187aeeca20d658a747620df8980238/src/NzbDrone.Core/Parser/Parser.cs",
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
        index: 7809usize,
        id: "f9495bae40fa3a12",
        pattern: "\\bThe Movie$",
        engine: ".NET Regex",
        url: "https://github.com/Jackett/Jackett/blob/6fe4926bc50d78b2f09ec4c1b2d6436f82cb65a9/src/Jackett.Common/Indexers/Definitions/AnimeBytes.cs",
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
        index: 7768usize,
        id: "00854f065873c92e",
        pattern: "\\bDCOLON\\b",
        engine: ".NET Regex",
        url: "https://github.com/dotnet/runtime/blob/cd254340926a9de135f596224d5d4daff12c2395/src/coreclr/ilasm/GrammarExtractor/Program.cs",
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
        index: 7817usize,
        id: "2d5d12f39d66ea35",
        pattern: "\\bWEBDL\\b",
        engine: ".NET Regex",
        url: "https://github.com/Jackett/Jackett/blob/6fe4926bc50d78b2f09ec4c1b2d6436f82cb65a9/src/Jackett.Common/Indexers/Definitions/RuTracker.cs",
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
        index: 7816usize,
        id: "376d0b268faf59f8",
        pattern: "\\bWEBDLRip\\b",
        engine: ".NET Regex",
        url: "https://github.com/Jackett/Jackett/blob/6fe4926bc50d78b2f09ec4c1b2d6436f82cb65a9/src/Jackett.Common/Indexers/Definitions/RuTracker.cs",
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
        index: 7756usize,
        id: "39e49a5c85b93a2f",
        pattern: "\\b-Rip\\b",
        engine: ".NET Regex",
        url: "https://github.com/Jackett/Jackett/blob/6fe4926bc50d78b2f09ec4c1b2d6436f82cb65a9/src/Jackett.Common/Indexers/Definitions/RuTracker.cs",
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
        index: 7774usize,
        id: "4c9211a3037db933",
        pattern: "\\bElement\\b",
        engine: ".NET Regex",
        url: "https://github.com/MudBlazor/MudBlazor/blob/e311c3edf9110b2c5391c1b68f25af1952b5b119/src/MudBlazor.Docs/Components/SectionContent.razor.cs",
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
        index: 7771usize,
        id: "873c3a39624809a2",
        pattern: "\\bELLIPSIS\\b",
        engine: ".NET Regex",
        url: "https://github.com/dotnet/runtime/blob/cd254340926a9de135f596224d5d4daff12c2395/src/coreclr/ilasm/GrammarExtractor/Program.cs",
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
        index: 7815usize,
        id: "914b4d53fd650c5f",
        pattern: "\\bWEB-DLRip\\b",
        engine: ".NET Regex",
        url: "https://github.com/Jackett/Jackett/blob/6fe4926bc50d78b2f09ec4c1b2d6436f82cb65a9/src/Jackett.Common/Indexers/Definitions/RuTracker.cs",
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
    support::Entry {
        local: 12usize,
        index: 7780usize,
        id: "a2f154ef2d10161e",
        pattern: "\\bHDTVRip\\b",
        engine: ".NET Regex",
        url: "https://github.com/Jackett/Jackett/blob/6fe4926bc50d78b2f09ec4c1b2d6436f82cb65a9/src/Jackett.Common/Indexers/Definitions/RuTracker.cs",
        dialect: "dotnet",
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
        index: 7807usize,
        id: "aac180273b4ffeea",
        pattern: "\\bServer\\b",
        engine: ".NET Regex",
        url: "https://github.com/MudBlazor/MudBlazor/blob/e311c3edf9110b2c5391c1b68f25af1952b5b119/src/MudBlazor.Docs/Components/SectionContent.razor.cs",
        dialect: "dotnet",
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
        index: 7969usize,
        id: "ac044d4b8f770c4f",
        pattern: "\\bsample\\b",
        engine: ".NET Regex",
        url: "https://github.com/jellyfin/jellyfin/blob/904699ba21be3479f6133f3903f87f8adfe81c53/Emby.Server.Implementations/Library/Resolvers/Movies/MovieResolver.cs",
        dialect: "dotnet",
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
        index: 7763usize,
        id: "acf64e75d6e28f80",
        pattern: "\\bBlu-ray Disc\\b",
        engine: ".NET Regex",
        url: "https://github.com/Jackett/Jackett/blob/6fe4926bc50d78b2f09ec4c1b2d6436f82cb65a9/src/Jackett.Common/Indexers/Definitions/RuTracker.cs",
        dialect: "dotnet",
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
        index: 7760usize,
        id: "ddfdd9126cdc5568",
        pattern: "\\bBDMV\\b",
        engine: ".NET Regex",
        url: "https://github.com/Jackett/Jackett/blob/6fe4926bc50d78b2f09ec4c1b2d6436f82cb65a9/src/Jackett.Common/Indexers/Definitions/SecretCinema.cs",
        dialect: "dotnet",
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
        index: 7796usize,
        id: "f1f385824c81a195",
        pattern: "\\bRUS\\b",
        engine: ".NET Regex",
        url: "https://github.com/Jackett/Jackett/blob/6fe4926bc50d78b2f09ec4c1b2d6436f82cb65a9/src/Jackett.Common/Indexers/Definitions/RuTracker.cs",
        dialect: "dotnet",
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
        index: 7804usize,
        id: "f97d4ac041c3f30e",
        pattern: "\\bSD\\b",
        engine: ".NET Regex",
        url: "https://github.com/Jackett/Jackett/blob/6fe4926bc50d78b2f09ec4c1b2d6436f82cb65a9/src/Jackett.Common/Indexers/Definitions/SecretCinema.cs",
        dialect: "dotnet",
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
        index: 7394usize,
        id: "12646755db4f5a47",
        pattern: "\\[R\\]$",
        engine: ".NET Regex",
        url: "https://github.com/Jackett/Jackett/blob/6fe4926bc50d78b2f09ec4c1b2d6436f82cb65a9/src/Jackett.Common/Indexers/Definitions/XSpeeds.cs",
        dialect: "dotnet",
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
    fn setup_native_5d2bf967444a5f1f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_5D2BF967444A5F1F, GROUP_NAME, "count_dotnet_a_5d2bf967444a5f1f")]
    #[bench::empty(args = (0usize), setup = setup_native_5d2bf967444a5f1f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_5d2bf967444a5f1f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_5d2bf967444a5f1f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_5d2bf967444a5f1f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_5d2bf967444a5f1f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_5d2bf967444a5f1f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_5d2bf967444a5f1f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_5d2bf967444a5f1f)]
    #[bench::space_run(args = (8usize), setup = setup_native_5d2bf967444a5f1f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_5d2bf967444a5f1f)]
    #[bench::alternating(args = (10usize), setup = setup_native_5d2bf967444a5f1f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_5d2bf967444a5f1f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_5d2bf967444a5f1f)]
    fn native_5d2bf967444a5f1f(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_5d2bf967444a5f1f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5d2bf967444a5f1f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_5D2BF967444A5F1F, GROUP_NAME, "count_rust_a_5d2bf967444a5f1f")]
    #[bench::empty(args = (0usize), setup = setup_rust_5d2bf967444a5f1f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5d2bf967444a5f1f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5d2bf967444a5f1f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5d2bf967444a5f1f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5d2bf967444a5f1f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5d2bf967444a5f1f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5d2bf967444a5f1f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5d2bf967444a5f1f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5d2bf967444a5f1f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5d2bf967444a5f1f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5d2bf967444a5f1f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5d2bf967444a5f1f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5d2bf967444a5f1f)]
    fn rust_5d2bf967444a5f1f(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5d2bf967444a5f1f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5d2bf967444a5f1f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5D2BF967444A5F1F,
        GROUP_NAME,
        "count_rust_a_5d2bf967444a5f1f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5d2bf967444a5f1f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5d2bf967444a5f1f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5d2bf967444a5f1f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5d2bf967444a5f1f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5d2bf967444a5f1f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5d2bf967444a5f1f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5d2bf967444a5f1f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5d2bf967444a5f1f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5d2bf967444a5f1f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5d2bf967444a5f1f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5d2bf967444a5f1f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5d2bf967444a5f1f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5d2bf967444a5f1f)]
    fn reference_5d2bf967444a5f1f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5d2bf967444a5f1f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9d2159f33e2b3023(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9D2159F33E2B3023,
        GROUP_NAME,
        "count_rust_automated_9d2159f33e2b3023"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9d2159f33e2b3023)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9d2159f33e2b3023)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9d2159f33e2b3023)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9d2159f33e2b3023)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9d2159f33e2b3023)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9d2159f33e2b3023)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9d2159f33e2b3023)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9d2159f33e2b3023)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9d2159f33e2b3023)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9d2159f33e2b3023)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9d2159f33e2b3023)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9d2159f33e2b3023)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9d2159f33e2b3023)]
    fn rust_9d2159f33e2b3023(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9d2159f33e2b3023"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9d2159f33e2b3023(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9D2159F33E2B3023,
        GROUP_NAME,
        "count_rust_automated_9d2159f33e2b3023"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9d2159f33e2b3023)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9d2159f33e2b3023)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9d2159f33e2b3023)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9d2159f33e2b3023)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9d2159f33e2b3023)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9d2159f33e2b3023)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9d2159f33e2b3023)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9d2159f33e2b3023)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9d2159f33e2b3023)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9d2159f33e2b3023)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9d2159f33e2b3023)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9d2159f33e2b3023)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9d2159f33e2b3023)]
    fn reference_9d2159f33e2b3023(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9d2159f33e2b3023"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c8943e37d71969c6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C8943E37D71969C6,
        GROUP_NAME,
        "count_rust_zonetransfer_c8943e37d71969c6"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c8943e37d71969c6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c8943e37d71969c6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c8943e37d71969c6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c8943e37d71969c6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c8943e37d71969c6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c8943e37d71969c6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c8943e37d71969c6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c8943e37d71969c6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c8943e37d71969c6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c8943e37d71969c6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c8943e37d71969c6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c8943e37d71969c6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c8943e37d71969c6)]
    fn rust_c8943e37d71969c6(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c8943e37d71969c6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c8943e37d71969c6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C8943E37D71969C6,
        GROUP_NAME,
        "count_rust_zonetransfer_c8943e37d71969c6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c8943e37d71969c6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c8943e37d71969c6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c8943e37d71969c6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c8943e37d71969c6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c8943e37d71969c6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c8943e37d71969c6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c8943e37d71969c6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c8943e37d71969c6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c8943e37d71969c6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c8943e37d71969c6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c8943e37d71969c6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c8943e37d71969c6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c8943e37d71969c6)]
    fn reference_c8943e37d71969c6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c8943e37d71969c6"
        );
        std::hint::black_box(result)
    }
    fn setup_native_222357a5d66de0ae(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_222357A5D66DE0AE,
        GROUP_NAME,
        "count_dotnet_b00bs_222357a5d66de0ae"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_222357a5d66de0ae)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_222357a5d66de0ae)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_222357a5d66de0ae)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_222357a5d66de0ae)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_222357a5d66de0ae)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_222357a5d66de0ae)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_222357a5d66de0ae)]
    #[bench::zero_run(args = (7usize), setup = setup_native_222357a5d66de0ae)]
    #[bench::space_run(args = (8usize), setup = setup_native_222357a5d66de0ae)]
    #[bench::newline_run(args = (9usize), setup = setup_native_222357a5d66de0ae)]
    #[bench::alternating(args = (10usize), setup = setup_native_222357a5d66de0ae)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_222357a5d66de0ae)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_222357a5d66de0ae)]
    fn native_222357a5d66de0ae(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_222357a5d66de0ae"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_222357a5d66de0ae(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_222357A5D66DE0AE, GROUP_NAME, "count_rust_b00bs_222357a5d66de0ae")]
    #[bench::empty(args = (0usize), setup = setup_rust_222357a5d66de0ae)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_222357a5d66de0ae)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_222357a5d66de0ae)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_222357a5d66de0ae)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_222357a5d66de0ae)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_222357a5d66de0ae)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_222357a5d66de0ae)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_222357a5d66de0ae)]
    #[bench::space_run(args = (8usize), setup = setup_rust_222357a5d66de0ae)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_222357a5d66de0ae)]
    #[bench::alternating(args = (10usize), setup = setup_rust_222357a5d66de0ae)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_222357a5d66de0ae)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_222357a5d66de0ae)]
    fn rust_222357a5d66de0ae(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_222357a5d66de0ae"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_222357a5d66de0ae(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_222357A5D66DE0AE,
        GROUP_NAME,
        "count_rust_b00bs_222357a5d66de0ae"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_222357a5d66de0ae)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_222357a5d66de0ae)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_222357a5d66de0ae)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_222357a5d66de0ae)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_222357a5d66de0ae)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_222357a5d66de0ae)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_222357a5d66de0ae)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_222357a5d66de0ae)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_222357a5d66de0ae)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_222357a5d66de0ae)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_222357a5d66de0ae)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_222357a5d66de0ae)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_222357a5d66de0ae)]
    fn reference_222357a5d66de0ae(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_222357a5d66de0ae"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f9495bae40fa3a12(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F9495BAE40FA3A12,
        GROUP_NAME,
        "count_dotnet_bthe_movie_f9495bae40fa3a12"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f9495bae40fa3a12)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f9495bae40fa3a12)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f9495bae40fa3a12)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f9495bae40fa3a12)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f9495bae40fa3a12)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f9495bae40fa3a12)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f9495bae40fa3a12)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f9495bae40fa3a12)]
    #[bench::space_run(args = (8usize), setup = setup_native_f9495bae40fa3a12)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f9495bae40fa3a12)]
    #[bench::alternating(args = (10usize), setup = setup_native_f9495bae40fa3a12)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f9495bae40fa3a12)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f9495bae40fa3a12)]
    fn native_f9495bae40fa3a12(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f9495bae40fa3a12"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f9495bae40fa3a12(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F9495BAE40FA3A12,
        GROUP_NAME,
        "count_rust_bthe_movie_f9495bae40fa3a12"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f9495bae40fa3a12)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f9495bae40fa3a12)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f9495bae40fa3a12)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f9495bae40fa3a12)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f9495bae40fa3a12)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f9495bae40fa3a12)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f9495bae40fa3a12)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f9495bae40fa3a12)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f9495bae40fa3a12)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f9495bae40fa3a12)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f9495bae40fa3a12)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f9495bae40fa3a12)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f9495bae40fa3a12)]
    fn rust_f9495bae40fa3a12(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f9495bae40fa3a12"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f9495bae40fa3a12(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F9495BAE40FA3A12,
        GROUP_NAME,
        "count_rust_bthe_movie_f9495bae40fa3a12"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f9495bae40fa3a12)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f9495bae40fa3a12)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f9495bae40fa3a12)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f9495bae40fa3a12)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f9495bae40fa3a12)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f9495bae40fa3a12)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f9495bae40fa3a12)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f9495bae40fa3a12)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f9495bae40fa3a12)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f9495bae40fa3a12)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f9495bae40fa3a12)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f9495bae40fa3a12)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f9495bae40fa3a12)]
    fn reference_f9495bae40fa3a12(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f9495bae40fa3a12"
        );
        std::hint::black_box(result)
    }
    fn setup_native_00854f065873c92e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_00854F065873C92E,
        GROUP_NAME,
        "count_dotnet_bdcolon_b_00854f065873c92e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_00854f065873c92e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_00854f065873c92e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_00854f065873c92e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_00854f065873c92e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_00854f065873c92e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_00854f065873c92e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_00854f065873c92e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_00854f065873c92e)]
    #[bench::space_run(args = (8usize), setup = setup_native_00854f065873c92e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_00854f065873c92e)]
    #[bench::alternating(args = (10usize), setup = setup_native_00854f065873c92e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_00854f065873c92e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_00854f065873c92e)]
    fn native_00854f065873c92e(input: support::Input) -> usize {
        let result = native_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_00854f065873c92e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_00854f065873c92e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_00854F065873C92E,
        GROUP_NAME,
        "count_rust_bdcolon_b_00854f065873c92e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_00854f065873c92e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_00854f065873c92e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_00854f065873c92e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_00854f065873c92e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_00854f065873c92e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_00854f065873c92e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_00854f065873c92e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_00854f065873c92e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_00854f065873c92e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_00854f065873c92e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_00854f065873c92e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_00854f065873c92e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_00854f065873c92e)]
    fn rust_00854f065873c92e(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_00854f065873c92e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_00854f065873c92e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_00854F065873C92E,
        GROUP_NAME,
        "count_rust_bdcolon_b_00854f065873c92e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_00854f065873c92e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_00854f065873c92e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_00854f065873c92e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_00854f065873c92e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_00854f065873c92e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_00854f065873c92e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_00854f065873c92e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_00854f065873c92e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_00854f065873c92e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_00854f065873c92e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_00854f065873c92e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_00854f065873c92e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_00854f065873c92e)]
    fn reference_00854f065873c92e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_00854f065873c92e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_2d5d12f39d66ea35(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_2D5D12F39D66EA35,
        GROUP_NAME,
        "count_dotnet_bwebdl_b_2d5d12f39d66ea35"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_2d5d12f39d66ea35)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_2d5d12f39d66ea35)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_2d5d12f39d66ea35)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_2d5d12f39d66ea35)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_2d5d12f39d66ea35)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_2d5d12f39d66ea35)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_2d5d12f39d66ea35)]
    #[bench::zero_run(args = (7usize), setup = setup_native_2d5d12f39d66ea35)]
    #[bench::space_run(args = (8usize), setup = setup_native_2d5d12f39d66ea35)]
    #[bench::newline_run(args = (9usize), setup = setup_native_2d5d12f39d66ea35)]
    #[bench::alternating(args = (10usize), setup = setup_native_2d5d12f39d66ea35)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_2d5d12f39d66ea35)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_2d5d12f39d66ea35)]
    fn native_2d5d12f39d66ea35(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_2d5d12f39d66ea35"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2d5d12f39d66ea35(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2D5D12F39D66EA35,
        GROUP_NAME,
        "count_rust_bwebdl_b_2d5d12f39d66ea35"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2d5d12f39d66ea35)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2d5d12f39d66ea35)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2d5d12f39d66ea35)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2d5d12f39d66ea35)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2d5d12f39d66ea35)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2d5d12f39d66ea35)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2d5d12f39d66ea35)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2d5d12f39d66ea35)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2d5d12f39d66ea35)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2d5d12f39d66ea35)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2d5d12f39d66ea35)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2d5d12f39d66ea35)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2d5d12f39d66ea35)]
    fn rust_2d5d12f39d66ea35(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2d5d12f39d66ea35"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2d5d12f39d66ea35(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2D5D12F39D66EA35,
        GROUP_NAME,
        "count_rust_bwebdl_b_2d5d12f39d66ea35"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2d5d12f39d66ea35)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2d5d12f39d66ea35)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2d5d12f39d66ea35)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2d5d12f39d66ea35)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2d5d12f39d66ea35)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2d5d12f39d66ea35)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2d5d12f39d66ea35)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2d5d12f39d66ea35)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2d5d12f39d66ea35)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2d5d12f39d66ea35)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2d5d12f39d66ea35)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2d5d12f39d66ea35)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2d5d12f39d66ea35)]
    fn reference_2d5d12f39d66ea35(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2d5d12f39d66ea35"
        );
        std::hint::black_box(result)
    }
    fn setup_native_376d0b268faf59f8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_376D0B268FAF59F8,
        GROUP_NAME,
        "count_dotnet_bwebdlrip_b_376d0b268faf59f8"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_376d0b268faf59f8)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_376d0b268faf59f8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_376d0b268faf59f8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_376d0b268faf59f8)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_376d0b268faf59f8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_376d0b268faf59f8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_376d0b268faf59f8)]
    #[bench::zero_run(args = (7usize), setup = setup_native_376d0b268faf59f8)]
    #[bench::space_run(args = (8usize), setup = setup_native_376d0b268faf59f8)]
    #[bench::newline_run(args = (9usize), setup = setup_native_376d0b268faf59f8)]
    #[bench::alternating(args = (10usize), setup = setup_native_376d0b268faf59f8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_376d0b268faf59f8)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_376d0b268faf59f8)]
    fn native_376d0b268faf59f8(input: support::Input) -> usize {
        let result = native_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_376d0b268faf59f8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_376d0b268faf59f8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_376D0B268FAF59F8,
        GROUP_NAME,
        "count_rust_bwebdlrip_b_376d0b268faf59f8"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_376d0b268faf59f8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_376d0b268faf59f8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_376d0b268faf59f8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_376d0b268faf59f8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_376d0b268faf59f8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_376d0b268faf59f8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_376d0b268faf59f8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_376d0b268faf59f8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_376d0b268faf59f8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_376d0b268faf59f8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_376d0b268faf59f8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_376d0b268faf59f8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_376d0b268faf59f8)]
    fn rust_376d0b268faf59f8(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_376d0b268faf59f8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_376d0b268faf59f8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_376D0B268FAF59F8,
        GROUP_NAME,
        "count_rust_bwebdlrip_b_376d0b268faf59f8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_376d0b268faf59f8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_376d0b268faf59f8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_376d0b268faf59f8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_376d0b268faf59f8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_376d0b268faf59f8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_376d0b268faf59f8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_376d0b268faf59f8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_376d0b268faf59f8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_376d0b268faf59f8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_376d0b268faf59f8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_376d0b268faf59f8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_376d0b268faf59f8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_376d0b268faf59f8)]
    fn reference_376d0b268faf59f8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_376d0b268faf59f8"
        );
        std::hint::black_box(result)
    }
    fn setup_native_39e49a5c85b93a2f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_39E49A5C85B93A2F,
        GROUP_NAME,
        "count_dotnet_b_rip_b_39e49a5c85b93a2f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_39e49a5c85b93a2f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_39e49a5c85b93a2f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_39e49a5c85b93a2f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_39e49a5c85b93a2f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_39e49a5c85b93a2f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_39e49a5c85b93a2f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_39e49a5c85b93a2f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_39e49a5c85b93a2f)]
    #[bench::space_run(args = (8usize), setup = setup_native_39e49a5c85b93a2f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_39e49a5c85b93a2f)]
    #[bench::alternating(args = (10usize), setup = setup_native_39e49a5c85b93a2f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_39e49a5c85b93a2f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_39e49a5c85b93a2f)]
    fn native_39e49a5c85b93a2f(input: support::Input) -> usize {
        let result = native_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_39e49a5c85b93a2f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_39e49a5c85b93a2f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_39E49A5C85B93A2F,
        GROUP_NAME,
        "count_rust_b_rip_b_39e49a5c85b93a2f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_39e49a5c85b93a2f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_39e49a5c85b93a2f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_39e49a5c85b93a2f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_39e49a5c85b93a2f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_39e49a5c85b93a2f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_39e49a5c85b93a2f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_39e49a5c85b93a2f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_39e49a5c85b93a2f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_39e49a5c85b93a2f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_39e49a5c85b93a2f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_39e49a5c85b93a2f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_39e49a5c85b93a2f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_39e49a5c85b93a2f)]
    fn rust_39e49a5c85b93a2f(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_39e49a5c85b93a2f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_39e49a5c85b93a2f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_39E49A5C85B93A2F,
        GROUP_NAME,
        "count_rust_b_rip_b_39e49a5c85b93a2f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_39e49a5c85b93a2f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_39e49a5c85b93a2f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_39e49a5c85b93a2f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_39e49a5c85b93a2f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_39e49a5c85b93a2f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_39e49a5c85b93a2f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_39e49a5c85b93a2f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_39e49a5c85b93a2f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_39e49a5c85b93a2f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_39e49a5c85b93a2f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_39e49a5c85b93a2f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_39e49a5c85b93a2f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_39e49a5c85b93a2f)]
    fn reference_39e49a5c85b93a2f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_39e49a5c85b93a2f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_4c9211a3037db933(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_4C9211A3037DB933,
        GROUP_NAME,
        "count_dotnet_belement_b_4c9211a3037db933"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_4c9211a3037db933)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_4c9211a3037db933)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_4c9211a3037db933)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_4c9211a3037db933)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_4c9211a3037db933)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_4c9211a3037db933)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_4c9211a3037db933)]
    #[bench::zero_run(args = (7usize), setup = setup_native_4c9211a3037db933)]
    #[bench::space_run(args = (8usize), setup = setup_native_4c9211a3037db933)]
    #[bench::newline_run(args = (9usize), setup = setup_native_4c9211a3037db933)]
    #[bench::alternating(args = (10usize), setup = setup_native_4c9211a3037db933)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_4c9211a3037db933)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_4c9211a3037db933)]
    fn native_4c9211a3037db933(input: support::Input) -> usize {
        let result = native_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_4c9211a3037db933"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4c9211a3037db933(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4C9211A3037DB933,
        GROUP_NAME,
        "count_rust_belement_b_4c9211a3037db933"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4c9211a3037db933)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4c9211a3037db933)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4c9211a3037db933)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4c9211a3037db933)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4c9211a3037db933)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4c9211a3037db933)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4c9211a3037db933)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4c9211a3037db933)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4c9211a3037db933)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4c9211a3037db933)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4c9211a3037db933)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4c9211a3037db933)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4c9211a3037db933)]
    fn rust_4c9211a3037db933(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4c9211a3037db933"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4c9211a3037db933(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4C9211A3037DB933,
        GROUP_NAME,
        "count_rust_belement_b_4c9211a3037db933"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4c9211a3037db933)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4c9211a3037db933)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4c9211a3037db933)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4c9211a3037db933)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4c9211a3037db933)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4c9211a3037db933)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4c9211a3037db933)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4c9211a3037db933)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4c9211a3037db933)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4c9211a3037db933)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4c9211a3037db933)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4c9211a3037db933)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4c9211a3037db933)]
    fn reference_4c9211a3037db933(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4c9211a3037db933"
        );
        std::hint::black_box(result)
    }
    fn setup_native_873c3a39624809a2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_873C3A39624809A2,
        GROUP_NAME,
        "count_dotnet_bellipsis_b_873c3a39624809a2"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_873c3a39624809a2)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_873c3a39624809a2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_873c3a39624809a2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_873c3a39624809a2)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_873c3a39624809a2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_873c3a39624809a2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_873c3a39624809a2)]
    #[bench::zero_run(args = (7usize), setup = setup_native_873c3a39624809a2)]
    #[bench::space_run(args = (8usize), setup = setup_native_873c3a39624809a2)]
    #[bench::newline_run(args = (9usize), setup = setup_native_873c3a39624809a2)]
    #[bench::alternating(args = (10usize), setup = setup_native_873c3a39624809a2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_873c3a39624809a2)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_873c3a39624809a2)]
    fn native_873c3a39624809a2(input: support::Input) -> usize {
        let result = native_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_873c3a39624809a2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_873c3a39624809a2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_873C3A39624809A2,
        GROUP_NAME,
        "count_rust_bellipsis_b_873c3a39624809a2"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_873c3a39624809a2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_873c3a39624809a2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_873c3a39624809a2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_873c3a39624809a2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_873c3a39624809a2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_873c3a39624809a2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_873c3a39624809a2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_873c3a39624809a2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_873c3a39624809a2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_873c3a39624809a2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_873c3a39624809a2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_873c3a39624809a2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_873c3a39624809a2)]
    fn rust_873c3a39624809a2(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_873c3a39624809a2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_873c3a39624809a2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_873C3A39624809A2,
        GROUP_NAME,
        "count_rust_bellipsis_b_873c3a39624809a2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_873c3a39624809a2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_873c3a39624809a2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_873c3a39624809a2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_873c3a39624809a2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_873c3a39624809a2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_873c3a39624809a2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_873c3a39624809a2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_873c3a39624809a2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_873c3a39624809a2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_873c3a39624809a2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_873c3a39624809a2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_873c3a39624809a2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_873c3a39624809a2)]
    fn reference_873c3a39624809a2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_873c3a39624809a2"
        );
        std::hint::black_box(result)
    }
    fn setup_native_914b4d53fd650c5f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_914B4D53FD650C5F,
        GROUP_NAME,
        "count_dotnet_bweb_dlrip_b_914b4d53fd650c5f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_914b4d53fd650c5f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_914b4d53fd650c5f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_914b4d53fd650c5f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_914b4d53fd650c5f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_914b4d53fd650c5f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_914b4d53fd650c5f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_914b4d53fd650c5f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_914b4d53fd650c5f)]
    #[bench::space_run(args = (8usize), setup = setup_native_914b4d53fd650c5f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_914b4d53fd650c5f)]
    #[bench::alternating(args = (10usize), setup = setup_native_914b4d53fd650c5f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_914b4d53fd650c5f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_914b4d53fd650c5f)]
    fn native_914b4d53fd650c5f(input: support::Input) -> usize {
        let result = native_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_914b4d53fd650c5f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_914b4d53fd650c5f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_914B4D53FD650C5F,
        GROUP_NAME,
        "count_rust_bweb_dlrip_b_914b4d53fd650c5f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_914b4d53fd650c5f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_914b4d53fd650c5f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_914b4d53fd650c5f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_914b4d53fd650c5f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_914b4d53fd650c5f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_914b4d53fd650c5f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_914b4d53fd650c5f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_914b4d53fd650c5f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_914b4d53fd650c5f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_914b4d53fd650c5f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_914b4d53fd650c5f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_914b4d53fd650c5f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_914b4d53fd650c5f)]
    fn rust_914b4d53fd650c5f(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_914b4d53fd650c5f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_914b4d53fd650c5f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_914B4D53FD650C5F,
        GROUP_NAME,
        "count_rust_bweb_dlrip_b_914b4d53fd650c5f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_914b4d53fd650c5f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_914b4d53fd650c5f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_914b4d53fd650c5f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_914b4d53fd650c5f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_914b4d53fd650c5f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_914b4d53fd650c5f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_914b4d53fd650c5f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_914b4d53fd650c5f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_914b4d53fd650c5f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_914b4d53fd650c5f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_914b4d53fd650c5f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_914b4d53fd650c5f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_914b4d53fd650c5f)]
    fn reference_914b4d53fd650c5f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_914b4d53fd650c5f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a2f154ef2d10161e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A2F154EF2D10161E,
        GROUP_NAME,
        "count_dotnet_bhdtvrip_b_a2f154ef2d10161e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a2f154ef2d10161e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a2f154ef2d10161e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a2f154ef2d10161e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a2f154ef2d10161e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a2f154ef2d10161e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a2f154ef2d10161e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a2f154ef2d10161e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a2f154ef2d10161e)]
    #[bench::space_run(args = (8usize), setup = setup_native_a2f154ef2d10161e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a2f154ef2d10161e)]
    #[bench::alternating(args = (10usize), setup = setup_native_a2f154ef2d10161e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a2f154ef2d10161e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a2f154ef2d10161e)]
    fn native_a2f154ef2d10161e(input: support::Input) -> usize {
        let result = native_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a2f154ef2d10161e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a2f154ef2d10161e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A2F154EF2D10161E,
        GROUP_NAME,
        "count_rust_bhdtvrip_b_a2f154ef2d10161e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a2f154ef2d10161e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a2f154ef2d10161e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a2f154ef2d10161e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a2f154ef2d10161e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a2f154ef2d10161e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a2f154ef2d10161e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a2f154ef2d10161e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a2f154ef2d10161e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a2f154ef2d10161e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a2f154ef2d10161e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a2f154ef2d10161e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a2f154ef2d10161e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a2f154ef2d10161e)]
    fn rust_a2f154ef2d10161e(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a2f154ef2d10161e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a2f154ef2d10161e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A2F154EF2D10161E,
        GROUP_NAME,
        "count_rust_bhdtvrip_b_a2f154ef2d10161e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a2f154ef2d10161e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a2f154ef2d10161e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a2f154ef2d10161e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a2f154ef2d10161e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a2f154ef2d10161e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a2f154ef2d10161e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a2f154ef2d10161e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a2f154ef2d10161e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a2f154ef2d10161e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a2f154ef2d10161e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a2f154ef2d10161e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a2f154ef2d10161e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a2f154ef2d10161e)]
    fn reference_a2f154ef2d10161e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a2f154ef2d10161e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_aac180273b4ffeea(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_AAC180273B4FFEEA,
        GROUP_NAME,
        "count_dotnet_bserver_b_aac180273b4ffeea"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_aac180273b4ffeea)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_aac180273b4ffeea)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_aac180273b4ffeea)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_aac180273b4ffeea)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_aac180273b4ffeea)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_aac180273b4ffeea)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_aac180273b4ffeea)]
    #[bench::zero_run(args = (7usize), setup = setup_native_aac180273b4ffeea)]
    #[bench::space_run(args = (8usize), setup = setup_native_aac180273b4ffeea)]
    #[bench::newline_run(args = (9usize), setup = setup_native_aac180273b4ffeea)]
    #[bench::alternating(args = (10usize), setup = setup_native_aac180273b4ffeea)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_aac180273b4ffeea)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_aac180273b4ffeea)]
    fn native_aac180273b4ffeea(input: support::Input) -> usize {
        let result = native_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_aac180273b4ffeea"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_aac180273b4ffeea(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_AAC180273B4FFEEA,
        GROUP_NAME,
        "count_rust_bserver_b_aac180273b4ffeea"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_aac180273b4ffeea)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_aac180273b4ffeea)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_aac180273b4ffeea)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_aac180273b4ffeea)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_aac180273b4ffeea)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_aac180273b4ffeea)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_aac180273b4ffeea)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_aac180273b4ffeea)]
    #[bench::space_run(args = (8usize), setup = setup_rust_aac180273b4ffeea)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_aac180273b4ffeea)]
    #[bench::alternating(args = (10usize), setup = setup_rust_aac180273b4ffeea)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_aac180273b4ffeea)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_aac180273b4ffeea)]
    fn rust_aac180273b4ffeea(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_aac180273b4ffeea"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_aac180273b4ffeea(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_AAC180273B4FFEEA,
        GROUP_NAME,
        "count_rust_bserver_b_aac180273b4ffeea"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_aac180273b4ffeea)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_aac180273b4ffeea)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_aac180273b4ffeea)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_aac180273b4ffeea)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_aac180273b4ffeea)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_aac180273b4ffeea)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_aac180273b4ffeea)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_aac180273b4ffeea)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_aac180273b4ffeea)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_aac180273b4ffeea)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_aac180273b4ffeea)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_aac180273b4ffeea)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_aac180273b4ffeea)]
    fn reference_aac180273b4ffeea(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_aac180273b4ffeea"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ac044d4b8f770c4f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_AC044D4B8F770C4F,
        GROUP_NAME,
        "count_dotnet_bsample_b_ac044d4b8f770c4f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ac044d4b8f770c4f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ac044d4b8f770c4f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ac044d4b8f770c4f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ac044d4b8f770c4f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ac044d4b8f770c4f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ac044d4b8f770c4f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ac044d4b8f770c4f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ac044d4b8f770c4f)]
    #[bench::space_run(args = (8usize), setup = setup_native_ac044d4b8f770c4f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ac044d4b8f770c4f)]
    #[bench::alternating(args = (10usize), setup = setup_native_ac044d4b8f770c4f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ac044d4b8f770c4f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ac044d4b8f770c4f)]
    fn native_ac044d4b8f770c4f(input: support::Input) -> usize {
        let result = native_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ac044d4b8f770c4f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ac044d4b8f770c4f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_AC044D4B8F770C4F,
        GROUP_NAME,
        "count_rust_bsample_b_ac044d4b8f770c4f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ac044d4b8f770c4f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ac044d4b8f770c4f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ac044d4b8f770c4f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ac044d4b8f770c4f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ac044d4b8f770c4f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ac044d4b8f770c4f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ac044d4b8f770c4f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ac044d4b8f770c4f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ac044d4b8f770c4f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ac044d4b8f770c4f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ac044d4b8f770c4f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ac044d4b8f770c4f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ac044d4b8f770c4f)]
    fn rust_ac044d4b8f770c4f(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ac044d4b8f770c4f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ac044d4b8f770c4f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_AC044D4B8F770C4F,
        GROUP_NAME,
        "count_rust_bsample_b_ac044d4b8f770c4f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ac044d4b8f770c4f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ac044d4b8f770c4f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ac044d4b8f770c4f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ac044d4b8f770c4f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ac044d4b8f770c4f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ac044d4b8f770c4f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ac044d4b8f770c4f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ac044d4b8f770c4f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ac044d4b8f770c4f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ac044d4b8f770c4f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ac044d4b8f770c4f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ac044d4b8f770c4f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ac044d4b8f770c4f)]
    fn reference_ac044d4b8f770c4f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ac044d4b8f770c4f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_acf64e75d6e28f80(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_ACF64E75D6E28F80,
        GROUP_NAME,
        "count_dotnet_bblu_ray_disc_b_acf64e75d6e28f80"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_acf64e75d6e28f80)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_acf64e75d6e28f80)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_acf64e75d6e28f80)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_acf64e75d6e28f80)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_acf64e75d6e28f80)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_acf64e75d6e28f80)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_acf64e75d6e28f80)]
    #[bench::zero_run(args = (7usize), setup = setup_native_acf64e75d6e28f80)]
    #[bench::space_run(args = (8usize), setup = setup_native_acf64e75d6e28f80)]
    #[bench::newline_run(args = (9usize), setup = setup_native_acf64e75d6e28f80)]
    #[bench::alternating(args = (10usize), setup = setup_native_acf64e75d6e28f80)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_acf64e75d6e28f80)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_acf64e75d6e28f80)]
    fn native_acf64e75d6e28f80(input: support::Input) -> usize {
        let result = native_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_acf64e75d6e28f80"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_acf64e75d6e28f80(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_ACF64E75D6E28F80,
        GROUP_NAME,
        "count_rust_bblu_ray_disc_b_acf64e75d6e28f80"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_acf64e75d6e28f80)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_acf64e75d6e28f80)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_acf64e75d6e28f80)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_acf64e75d6e28f80)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_acf64e75d6e28f80)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_acf64e75d6e28f80)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_acf64e75d6e28f80)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_acf64e75d6e28f80)]
    #[bench::space_run(args = (8usize), setup = setup_rust_acf64e75d6e28f80)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_acf64e75d6e28f80)]
    #[bench::alternating(args = (10usize), setup = setup_rust_acf64e75d6e28f80)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_acf64e75d6e28f80)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_acf64e75d6e28f80)]
    fn rust_acf64e75d6e28f80(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_acf64e75d6e28f80"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_acf64e75d6e28f80(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_ACF64E75D6E28F80,
        GROUP_NAME,
        "count_rust_bblu_ray_disc_b_acf64e75d6e28f80"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_acf64e75d6e28f80)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_acf64e75d6e28f80)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_acf64e75d6e28f80)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_acf64e75d6e28f80)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_acf64e75d6e28f80)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_acf64e75d6e28f80)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_acf64e75d6e28f80)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_acf64e75d6e28f80)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_acf64e75d6e28f80)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_acf64e75d6e28f80)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_acf64e75d6e28f80)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_acf64e75d6e28f80)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_acf64e75d6e28f80)]
    fn reference_acf64e75d6e28f80(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_acf64e75d6e28f80"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ddfdd9126cdc5568(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_DDFDD9126CDC5568,
        GROUP_NAME,
        "count_dotnet_bbdmv_b_ddfdd9126cdc5568"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ddfdd9126cdc5568)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ddfdd9126cdc5568)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ddfdd9126cdc5568)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ddfdd9126cdc5568)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ddfdd9126cdc5568)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ddfdd9126cdc5568)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ddfdd9126cdc5568)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ddfdd9126cdc5568)]
    #[bench::space_run(args = (8usize), setup = setup_native_ddfdd9126cdc5568)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ddfdd9126cdc5568)]
    #[bench::alternating(args = (10usize), setup = setup_native_ddfdd9126cdc5568)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ddfdd9126cdc5568)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ddfdd9126cdc5568)]
    fn native_ddfdd9126cdc5568(input: support::Input) -> usize {
        let result = native_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ddfdd9126cdc5568"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ddfdd9126cdc5568(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_DDFDD9126CDC5568,
        GROUP_NAME,
        "count_rust_bbdmv_b_ddfdd9126cdc5568"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ddfdd9126cdc5568)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ddfdd9126cdc5568)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ddfdd9126cdc5568)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ddfdd9126cdc5568)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ddfdd9126cdc5568)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ddfdd9126cdc5568)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ddfdd9126cdc5568)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ddfdd9126cdc5568)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ddfdd9126cdc5568)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ddfdd9126cdc5568)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ddfdd9126cdc5568)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ddfdd9126cdc5568)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ddfdd9126cdc5568)]
    fn rust_ddfdd9126cdc5568(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ddfdd9126cdc5568"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ddfdd9126cdc5568(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DDFDD9126CDC5568,
        GROUP_NAME,
        "count_rust_bbdmv_b_ddfdd9126cdc5568"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ddfdd9126cdc5568)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ddfdd9126cdc5568)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ddfdd9126cdc5568)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ddfdd9126cdc5568)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ddfdd9126cdc5568)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ddfdd9126cdc5568)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ddfdd9126cdc5568)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ddfdd9126cdc5568)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ddfdd9126cdc5568)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ddfdd9126cdc5568)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ddfdd9126cdc5568)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ddfdd9126cdc5568)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ddfdd9126cdc5568)]
    fn reference_ddfdd9126cdc5568(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ddfdd9126cdc5568"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f1f385824c81a195(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F1F385824C81A195,
        GROUP_NAME,
        "count_dotnet_brus_b_f1f385824c81a195"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f1f385824c81a195)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f1f385824c81a195)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f1f385824c81a195)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f1f385824c81a195)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f1f385824c81a195)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f1f385824c81a195)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f1f385824c81a195)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f1f385824c81a195)]
    #[bench::space_run(args = (8usize), setup = setup_native_f1f385824c81a195)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f1f385824c81a195)]
    #[bench::alternating(args = (10usize), setup = setup_native_f1f385824c81a195)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f1f385824c81a195)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f1f385824c81a195)]
    fn native_f1f385824c81a195(input: support::Input) -> usize {
        let result = native_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f1f385824c81a195"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f1f385824c81a195(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F1F385824C81A195,
        GROUP_NAME,
        "count_rust_brus_b_f1f385824c81a195"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f1f385824c81a195)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f1f385824c81a195)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f1f385824c81a195)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f1f385824c81a195)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f1f385824c81a195)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f1f385824c81a195)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f1f385824c81a195)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f1f385824c81a195)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f1f385824c81a195)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f1f385824c81a195)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f1f385824c81a195)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f1f385824c81a195)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f1f385824c81a195)]
    fn rust_f1f385824c81a195(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f1f385824c81a195"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f1f385824c81a195(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F1F385824C81A195,
        GROUP_NAME,
        "count_rust_brus_b_f1f385824c81a195"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f1f385824c81a195)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f1f385824c81a195)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f1f385824c81a195)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f1f385824c81a195)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f1f385824c81a195)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f1f385824c81a195)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f1f385824c81a195)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f1f385824c81a195)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f1f385824c81a195)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f1f385824c81a195)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f1f385824c81a195)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f1f385824c81a195)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f1f385824c81a195)]
    fn reference_f1f385824c81a195(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f1f385824c81a195"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f97d4ac041c3f30e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F97D4AC041C3F30E,
        GROUP_NAME,
        "count_dotnet_bsd_b_f97d4ac041c3f30e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f97d4ac041c3f30e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f97d4ac041c3f30e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f97d4ac041c3f30e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f97d4ac041c3f30e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f97d4ac041c3f30e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f97d4ac041c3f30e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f97d4ac041c3f30e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f97d4ac041c3f30e)]
    #[bench::space_run(args = (8usize), setup = setup_native_f97d4ac041c3f30e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f97d4ac041c3f30e)]
    #[bench::alternating(args = (10usize), setup = setup_native_f97d4ac041c3f30e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f97d4ac041c3f30e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f97d4ac041c3f30e)]
    fn native_f97d4ac041c3f30e(input: support::Input) -> usize {
        let result = native_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f97d4ac041c3f30e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f97d4ac041c3f30e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_F97D4AC041C3F30E, GROUP_NAME, "count_rust_bsd_b_f97d4ac041c3f30e")]
    #[bench::empty(args = (0usize), setup = setup_rust_f97d4ac041c3f30e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f97d4ac041c3f30e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f97d4ac041c3f30e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f97d4ac041c3f30e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f97d4ac041c3f30e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f97d4ac041c3f30e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f97d4ac041c3f30e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f97d4ac041c3f30e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f97d4ac041c3f30e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f97d4ac041c3f30e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f97d4ac041c3f30e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f97d4ac041c3f30e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f97d4ac041c3f30e)]
    fn rust_f97d4ac041c3f30e(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f97d4ac041c3f30e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f97d4ac041c3f30e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F97D4AC041C3F30E,
        GROUP_NAME,
        "count_rust_bsd_b_f97d4ac041c3f30e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f97d4ac041c3f30e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f97d4ac041c3f30e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f97d4ac041c3f30e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f97d4ac041c3f30e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f97d4ac041c3f30e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f97d4ac041c3f30e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f97d4ac041c3f30e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f97d4ac041c3f30e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f97d4ac041c3f30e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f97d4ac041c3f30e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f97d4ac041c3f30e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f97d4ac041c3f30e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f97d4ac041c3f30e)]
    fn reference_f97d4ac041c3f30e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f97d4ac041c3f30e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_12646755db4f5a47(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_12646755DB4F5A47, GROUP_NAME, "count_dotnet_r_12646755db4f5a47")]
    #[bench::empty(args = (0usize), setup = setup_native_12646755db4f5a47)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_12646755db4f5a47)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_12646755db4f5a47)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_12646755db4f5a47)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_12646755db4f5a47)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_12646755db4f5a47)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_12646755db4f5a47)]
    #[bench::zero_run(args = (7usize), setup = setup_native_12646755db4f5a47)]
    #[bench::space_run(args = (8usize), setup = setup_native_12646755db4f5a47)]
    #[bench::newline_run(args = (9usize), setup = setup_native_12646755db4f5a47)]
    #[bench::alternating(args = (10usize), setup = setup_native_12646755db4f5a47)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_12646755db4f5a47)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_12646755db4f5a47)]
    fn native_12646755db4f5a47(input: support::Input) -> usize {
        let result = native_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_12646755db4f5a47"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_12646755db4f5a47(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_12646755DB4F5A47, GROUP_NAME, "count_rust_r_12646755db4f5a47")]
    #[bench::empty(args = (0usize), setup = setup_rust_12646755db4f5a47)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_12646755db4f5a47)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_12646755db4f5a47)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_12646755db4f5a47)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_12646755db4f5a47)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_12646755db4f5a47)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_12646755db4f5a47)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_12646755db4f5a47)]
    #[bench::space_run(args = (8usize), setup = setup_rust_12646755db4f5a47)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_12646755db4f5a47)]
    #[bench::alternating(args = (10usize), setup = setup_rust_12646755db4f5a47)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_12646755db4f5a47)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_12646755db4f5a47)]
    fn rust_12646755db4f5a47(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_12646755db4f5a47"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_12646755db4f5a47(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_12646755DB4F5A47,
        GROUP_NAME,
        "count_rust_r_12646755db4f5a47"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_12646755db4f5a47)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_12646755db4f5a47)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_12646755db4f5a47)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_12646755db4f5a47)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_12646755db4f5a47)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_12646755db4f5a47)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_12646755db4f5a47)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_12646755db4f5a47)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_12646755db4f5a47)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_12646755db4f5a47)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_12646755db4f5a47)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_12646755db4f5a47)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_12646755db4f5a47)]
    fn reference_12646755db4f5a47(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_12646755db4f5a47"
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
                criterion::BenchmarkId::new(NATIVE_5D2BF967444A5F1F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_5d2bf967444a5f1f(regime);
                    bencher.iter(|| native_5d2bf967444a5f1f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5D2BF967444A5F1F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5d2bf967444a5f1f(regime);
                    bencher.iter(|| rust_5d2bf967444a5f1f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5D2BF967444A5F1F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5d2bf967444a5f1f(regime);
                    bencher.iter(|| reference_5d2bf967444a5f1f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9D2159F33E2B3023.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9d2159f33e2b3023(regime);
                    bencher.iter(|| rust_9d2159f33e2b3023(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9D2159F33E2B3023.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9d2159f33e2b3023(regime);
                    bencher.iter(|| reference_9d2159f33e2b3023(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C8943E37D71969C6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c8943e37d71969c6(regime);
                    bencher.iter(|| rust_c8943e37d71969c6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C8943E37D71969C6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c8943e37d71969c6(regime);
                    bencher.iter(|| reference_c8943e37d71969c6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_222357A5D66DE0AE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_222357a5d66de0ae(regime);
                    bencher.iter(|| native_222357a5d66de0ae(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_222357A5D66DE0AE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_222357a5d66de0ae(regime);
                    bencher.iter(|| rust_222357a5d66de0ae(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_222357A5D66DE0AE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_222357a5d66de0ae(regime);
                    bencher.iter(|| reference_222357a5d66de0ae(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F9495BAE40FA3A12.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f9495bae40fa3a12(regime);
                    bencher.iter(|| native_f9495bae40fa3a12(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F9495BAE40FA3A12.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f9495bae40fa3a12(regime);
                    bencher.iter(|| rust_f9495bae40fa3a12(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F9495BAE40FA3A12.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f9495bae40fa3a12(regime);
                    bencher.iter(|| reference_f9495bae40fa3a12(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_00854F065873C92E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_00854f065873c92e(regime);
                    bencher.iter(|| native_00854f065873c92e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_00854F065873C92E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_00854f065873c92e(regime);
                    bencher.iter(|| rust_00854f065873c92e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_00854F065873C92E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_00854f065873c92e(regime);
                    bencher.iter(|| reference_00854f065873c92e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_2D5D12F39D66EA35.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_2d5d12f39d66ea35(regime);
                    bencher.iter(|| native_2d5d12f39d66ea35(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2D5D12F39D66EA35.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2d5d12f39d66ea35(regime);
                    bencher.iter(|| rust_2d5d12f39d66ea35(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2D5D12F39D66EA35.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2d5d12f39d66ea35(regime);
                    bencher.iter(|| reference_2d5d12f39d66ea35(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_376D0B268FAF59F8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_376d0b268faf59f8(regime);
                    bencher.iter(|| native_376d0b268faf59f8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_376D0B268FAF59F8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_376d0b268faf59f8(regime);
                    bencher.iter(|| rust_376d0b268faf59f8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_376D0B268FAF59F8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_376d0b268faf59f8(regime);
                    bencher.iter(|| reference_376d0b268faf59f8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_39E49A5C85B93A2F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_39e49a5c85b93a2f(regime);
                    bencher.iter(|| native_39e49a5c85b93a2f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_39E49A5C85B93A2F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_39e49a5c85b93a2f(regime);
                    bencher.iter(|| rust_39e49a5c85b93a2f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_39E49A5C85B93A2F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_39e49a5c85b93a2f(regime);
                    bencher.iter(|| reference_39e49a5c85b93a2f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_4C9211A3037DB933.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_4c9211a3037db933(regime);
                    bencher.iter(|| native_4c9211a3037db933(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4C9211A3037DB933.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4c9211a3037db933(regime);
                    bencher.iter(|| rust_4c9211a3037db933(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4C9211A3037DB933.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4c9211a3037db933(regime);
                    bencher.iter(|| reference_4c9211a3037db933(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_873C3A39624809A2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_873c3a39624809a2(regime);
                    bencher.iter(|| native_873c3a39624809a2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_873C3A39624809A2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_873c3a39624809a2(regime);
                    bencher.iter(|| rust_873c3a39624809a2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_873C3A39624809A2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_873c3a39624809a2(regime);
                    bencher.iter(|| reference_873c3a39624809a2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_914B4D53FD650C5F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_914b4d53fd650c5f(regime);
                    bencher.iter(|| native_914b4d53fd650c5f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_914B4D53FD650C5F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_914b4d53fd650c5f(regime);
                    bencher.iter(|| rust_914b4d53fd650c5f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_914B4D53FD650C5F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_914b4d53fd650c5f(regime);
                    bencher.iter(|| reference_914b4d53fd650c5f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A2F154EF2D10161E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a2f154ef2d10161e(regime);
                    bencher.iter(|| native_a2f154ef2d10161e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A2F154EF2D10161E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a2f154ef2d10161e(regime);
                    bencher.iter(|| rust_a2f154ef2d10161e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A2F154EF2D10161E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a2f154ef2d10161e(regime);
                    bencher.iter(|| reference_a2f154ef2d10161e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_AAC180273B4FFEEA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_aac180273b4ffeea(regime);
                    bencher.iter(|| native_aac180273b4ffeea(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_AAC180273B4FFEEA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_aac180273b4ffeea(regime);
                    bencher.iter(|| rust_aac180273b4ffeea(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_AAC180273B4FFEEA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_aac180273b4ffeea(regime);
                    bencher.iter(|| reference_aac180273b4ffeea(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_AC044D4B8F770C4F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ac044d4b8f770c4f(regime);
                    bencher.iter(|| native_ac044d4b8f770c4f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_AC044D4B8F770C4F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ac044d4b8f770c4f(regime);
                    bencher.iter(|| rust_ac044d4b8f770c4f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_AC044D4B8F770C4F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ac044d4b8f770c4f(regime);
                    bencher.iter(|| reference_ac044d4b8f770c4f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_ACF64E75D6E28F80.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_acf64e75d6e28f80(regime);
                    bencher.iter(|| native_acf64e75d6e28f80(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_ACF64E75D6E28F80.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_acf64e75d6e28f80(regime);
                    bencher.iter(|| rust_acf64e75d6e28f80(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_ACF64E75D6E28F80.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_acf64e75d6e28f80(regime);
                    bencher.iter(|| reference_acf64e75d6e28f80(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_DDFDD9126CDC5568.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ddfdd9126cdc5568(regime);
                    bencher.iter(|| native_ddfdd9126cdc5568(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DDFDD9126CDC5568.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ddfdd9126cdc5568(regime);
                    bencher.iter(|| rust_ddfdd9126cdc5568(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DDFDD9126CDC5568.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ddfdd9126cdc5568(regime);
                    bencher.iter(|| reference_ddfdd9126cdc5568(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F1F385824C81A195.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f1f385824c81a195(regime);
                    bencher.iter(|| native_f1f385824c81a195(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F1F385824C81A195.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f1f385824c81a195(regime);
                    bencher.iter(|| rust_f1f385824c81a195(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F1F385824C81A195.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f1f385824c81a195(regime);
                    bencher.iter(|| reference_f1f385824c81a195(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F97D4AC041C3F30E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f97d4ac041c3f30e(regime);
                    bencher.iter(|| native_f97d4ac041c3f30e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F97D4AC041C3F30E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f97d4ac041c3f30e(regime);
                    bencher.iter(|| rust_f97d4ac041c3f30e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F97D4AC041C3F30E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f97d4ac041c3f30e(regime);
                    bencher.iter(|| reference_f97d4ac041c3f30e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_12646755DB4F5A47.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_12646755db4f5a47(regime);
                    bencher.iter(|| native_12646755db4f5a47(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_12646755DB4F5A47.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_12646755db4f5a47(regime);
                    bencher.iter(|| rust_12646755db4f5a47(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_12646755DB4F5A47.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_12646755db4f5a47(regime);
                    bencher.iter(|| reference_12646755db4f5a47(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_5D2BF967444A5F1F , RUST_5D2BF967444A5F1F , REFERENCE_5D2BF967444A5F1F , RUST_9D2159F33E2B3023 , REFERENCE_9D2159F33E2B3023 , RUST_C8943E37D71969C6 , REFERENCE_C8943E37D71969C6 , NATIVE_222357A5D66DE0AE , RUST_222357A5D66DE0AE , REFERENCE_222357A5D66DE0AE , NATIVE_F9495BAE40FA3A12 , RUST_F9495BAE40FA3A12 , REFERENCE_F9495BAE40FA3A12 , NATIVE_00854F065873C92E , RUST_00854F065873C92E , REFERENCE_00854F065873C92E , NATIVE_2D5D12F39D66EA35 , RUST_2D5D12F39D66EA35 , REFERENCE_2D5D12F39D66EA35 , NATIVE_376D0B268FAF59F8 , RUST_376D0B268FAF59F8 , REFERENCE_376D0B268FAF59F8 , NATIVE_39E49A5C85B93A2F , RUST_39E49A5C85B93A2F , REFERENCE_39E49A5C85B93A2F , NATIVE_4C9211A3037DB933 , RUST_4C9211A3037DB933 , REFERENCE_4C9211A3037DB933 , NATIVE_873C3A39624809A2 , RUST_873C3A39624809A2 , REFERENCE_873C3A39624809A2 , NATIVE_914B4D53FD650C5F , RUST_914B4D53FD650C5F , REFERENCE_914B4D53FD650C5F , NATIVE_A2F154EF2D10161E , RUST_A2F154EF2D10161E , REFERENCE_A2F154EF2D10161E , NATIVE_AAC180273B4FFEEA , RUST_AAC180273B4FFEEA , REFERENCE_AAC180273B4FFEEA , NATIVE_AC044D4B8F770C4F , RUST_AC044D4B8F770C4F , REFERENCE_AC044D4B8F770C4F , NATIVE_ACF64E75D6E28F80 , RUST_ACF64E75D6E28F80 , REFERENCE_ACF64E75D6E28F80 , NATIVE_DDFDD9126CDC5568 , RUST_DDFDD9126CDC5568 , REFERENCE_DDFDD9126CDC5568 , NATIVE_F1F385824C81A195 , RUST_F1F385824C81A195 , REFERENCE_F1F385824C81A195 , NATIVE_F97D4AC041C3F30E , RUST_F97D4AC041C3F30E , REFERENCE_F97D4AC041C3F30E , NATIVE_12646755DB4F5A47 , RUST_12646755DB4F5A47 , REFERENCE_12646755DB4F5A47] , } , } ,);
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
