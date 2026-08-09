//! Count workloads for related dotnet expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_dotnet_repeat_unicode_anchored_003";
regexity::regex!(Native0, "^Merged PR (\\d+):", dialect = DotNet);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "^Merged PR (\\d+):", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(
    Native1,
    "^\\[(?<timestamp>.*?)\\] \\[(?<severity>.*?)\\] (?<message>.*)",
    dialect = DotNet
);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(
    Rust1,
    "^\\[(?<timestamp>.*?)\\] \\[(?<severity>.*?)\\] (?<message>.*)",
    dialect = Rust
);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(Native2, "^git version ([d.]*).*$", dialect = DotNet);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, "^git version ([d.]*).*$", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(Native3, "^\\[([^]]*)\\]", dialect = DotNet);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Rust3, "^\\[([^]]*)\\]", dialect = Rust);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(
    Native4,
    "^Project\\(\"(?<PROJECTTYPEGUID>.*)\"\\)\\s*=\\s*\"(?<PROJECTNAME>.*)\"\\s*,\\s*\"(?<RELATIVEPATH>.*)\"\\s*,\\s*\"(?<PROJECTGUID>.*)\"$",
    dialect = DotNet
);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(
    Rust4,
    "^Project\\(\"(?<PROJECTTYPEGUID>.*)\"\\)\\s*=\\s*\"(?<PROJECTNAME>.*)\"\\s*,\\s*\"(?<RELATIVEPATH>.*)\"\\s*,\\s*\"(?<PROJECTGUID>.*)\"$",
    dialect = Rust
);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(Native5, "^\\[.+?\\]", dialect = DotNet);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Rust5, "^\\[.+?\\]", dialect = Rust);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(
    Native6,
    "^\\[[a-z0-9 ._-]+\\][-._ ](?<title>.*-[a-z0-9]+)$",
    dialect = DotNet
);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(
    Rust6,
    "^\\[[a-z0-9 ._-]+\\][-._ ](?<title>.*-[a-z0-9]+)$",
    dialect = Rust
);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(Native7, "^ft\\d+$", dialect = DotNet);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Rust7, "^ft\\d+$", dialect = Rust);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(
    Native8,
    "^Merge pull request #\\d+ from dotnet/merges/",
    dialect = DotNet
);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(
    Rust8,
    "^Merge pull request #\\d+ from dotnet/merges/",
    dialect = Rust
);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(Native9, "^net\\d+\\.", dialect = DotNet);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Rust9, "^net\\d+\\.", dialect = Rust);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(Native10, "^I\\d+MV4$", dialect = DotNet);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Rust10, "^I\\d+MV4$", dialect = Rust);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(Native11, "^/[^/]+/[^/]+", dialect = DotNet);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Rust11, "^/[^/]+/[^/]+", dialect = Rust);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(Native12, "^Backup_\\d{5,}S\\d{2}-\\d{2}$", dialect = DotNet);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Rust12, "^Backup_\\d{5,}S\\d{2}-\\d{2}$", dialect = Rust);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(
    Native13,
    "^Merged PR \\d+: Merging .* to ",
    dialect = DotNet
);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(Rust13, "^Merged PR \\d+: Merging .* to ", dialect = Rust);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(Native14, "^/\\w+:\".*\"$", dialect = DotNet);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(Rust14, "^/\\w+:\".*\"$", dialect = Rust);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(Native15, "^\\\\\\\\.*?\\\\", dialect = DotNet);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Rust15, "^\\\\\\\\.*?\\\\", dialect = Rust);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(Native16, "^Az\\s*(\\d+\\.\\d+\\.\\d+)$", dialect = DotNet);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(Rust16, "^Az\\s*(\\d+\\.\\d+\\.\\d+)$", dialect = Rust);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(Native17, "^\\{\\s*\\w+\\.\\w+", dialect = DotNet);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(Rust17, "^\\{\\s*\\w+\\.\\w+", dialect = Rust);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(
    Native18,
    "^<\\s*(/)?\\s*(\\w+)[^>]*?(\\/)?\\s*>$",
    dialect = DotNet
);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(
    Rust18,
    "^<\\s*(/)?\\s*(\\w+)[^>]*?(\\/)?\\s*>$",
    dialect = Rust
);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(
    Native19,
    "^Project\\s*\\(\\\"[^\"]*?\\\"\\)\\s*=\\s*\"[^\"]*?\"\\s*,\\s*\\\"(?<RELATIVEPATH>[^\"]*?)\\\"\\s*,\\s*\\\"(?<PROJECTGUID>[^\"]*?)\\\"\\s*$",
    dialect = DotNet
);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(
    Rust19,
    "^Project\\s*\\(\\\"[^\"]*?\\\"\\)\\s*=\\s*\"[^\"]*?\"\\s*,\\s*\\\"(?<RELATIVEPATH>[^\"]*?)\\\"\\s*,\\s*\\\"(?<PROJECTGUID>[^\"]*?)\\\"\\s*$",
    dialect = Rust
);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(Native20, "^ZoneId\\s*=\\s*(.*)", dialect = DotNet);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(Rust20, "^ZoneId\\s*=\\s*(.*)", dialect = Rust);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(Native21, "^ums[\\+-]?\\d+$", dialect = DotNet);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(Rust21, "^ums[\\+-]?\\d+$", dialect = Rust);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(Native22, "^u[\\+-]?\\d+$", dialect = DotNet);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(Rust22, "^u[\\+-]?\\d+$", dialect = Rust);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(Native23, "^exc[+-]?\\d+[,.0-9]*$", dialect = DotNet);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(Rust23, "^exc[+-]?\\d+[,.0-9]*$", dialect = Rust);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(Native24, "^exf[+-]?\\d+[,.0-9]*$", dialect = DotNet);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(Rust24, "^exf[+-]?\\d+[,.0-9]*$", dialect = Rust);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(Native25, "^oa[+-]?\\d+[,.0-9]*$", dialect = DotNet);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(Rust25, "^oa[+-]?\\d+[,.0-9]*$", dialect = Rust);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(Native26, "\\<[^\\[\\]]*\\>$", dialect = DotNet);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(Rust26, "\\<[^\\[\\]]*\\>$", dialect = Rust);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(Native27, "\\<br[\\s]{0,1}[\\/]{0,1}\\>", dialect = DotNet);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(Rust27, "\\<br[\\s]{0,1}[\\/]{0,1}\\>", dialect = Rust);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(Native28, "\\b[S|E]\\d+\\b", dialect = DotNet);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(Rust28, "\\b[S|E]\\d+\\b", dialect = Rust);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(Native29, "\\b\\d{4}\\b$", dialect = DotNet);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(Rust29, "\\b\\d{4}\\b$", dialect = Rust);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(
    Native30,
    "\\b\\d{4}[-\\s]?\\d{4}[-\\s]?\\d{4}[-\\s]?\\d{4}\\b",
    dialect = DotNet
);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(
    Rust30,
    "\\b\\d{4}[-\\s]?\\d{4}[-\\s]?\\d{4}[-\\s]?\\d{4}\\b",
    dialect = Rust
);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(Native31, "\\b\\d{3}-\\d{2}-\\d{4}\\b", dialect = DotNet);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(Rust31, "\\b\\d{3}-\\d{2}-\\d{4}\\b", dialect = Rust);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 10802usize,
        id: "f9a4be19bd70cbc1",
        pattern: "^Merged PR (\\d+):",
        engine: ".NET Regex",
        url: "https://github.com/dotnet/roslyn/blob/db9d3ac1849fe38e93508992e76309063da6ed4c/src/Tools/dotnet-roslyn-tools/Tool/PRFinder/Hosts/Azure.cs",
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
        index: 11893usize,
        id: "637da229ad8bd325",
        pattern: "^\\[(?<timestamp>.*?)\\] \\[(?<severity>.*?)\\] (?<message>.*)",
        engine: ".NET Regex",
        url: "https://github.com/microsoft/PowerToys/blob/885459a2f4d63bc9548e3b015490c6e16876ad9a/src/modules/cmdpal/Microsoft.CmdPal.UI/ViewModels/DevRibbonViewModel.cs",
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
        index: 12532usize,
        id: "804fa41d0adc72f8",
        pattern: "^git version ([d.]*).*$",
        engine: ".NET Regex",
        url: "https://github.com/fsprojects/FAKE/blob/e8e1cae79e3573167d7421c622b51adc8c536004/src/app/Fake.Tools.Git/Information.fs",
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
        index: 11900usize,
        id: "3e2251bfd2403269",
        pattern: "^\\[([^]]*)\\]",
        engine: ".NET Regex",
        url: "https://github.com/jellyfin/jellyfin/blob/904699ba21be3479f6133f3903f87f8adfe81c53/Emby.Naming/Video/VideoListResolver.cs",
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
        index: 10832usize,
        id: "963dfb8c4bd1eaeb",
        pattern: "^Project\\(\"(?<PROJECTTYPEGUID>.*)\"\\)\\s*=\\s*\"(?<PROJECTNAME>.*)\"\\s*,\\s*\"(?<RELATIVEPATH>.*)\"\\s*,\\s*\"(?<PROJECTGUID>.*)\"$",
        engine: ".NET Regex",
        url: "https://github.com/dotnet/msbuild/blob/b75ae9ed59e4e35f38950070c886d20019fe7afd/src/Build/Construction/Solution/SolutionFile.cs",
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
        index: 11909usize,
        id: "824484e89b0101ab",
        pattern: "^\\[.+?\\]",
        engine: ".NET Regex",
        url: "https://github.com/Jackett/Jackett/blob/6fe4926bc50d78b2f09ec4c1b2d6436f82cb65a9/src/Jackett.Common/Indexers/Definitions/EraiRaws.cs",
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
        index: 11919usize,
        id: "edd8a9737d485ed6",
        pattern: "^\\[[a-z0-9 ._-]+\\][-._ ](?<title>.*-[a-z0-9]+)$",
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
        index: 12522usize,
        id: "1b1d65c0f072d8cc",
        pattern: "^ft\\d+$",
        engine: ".NET Regex",
        url: "https://github.com/microsoft/PowerToys/blob/885459a2f4d63bc9548e3b015490c6e16876ad9a/src/modules/cmdpal/ext/Microsoft.CmdPal.Ext.TimeDate/Helpers/TimeAndDateHelper.cs",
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
        index: 10801usize,
        id: "7d59c91a6d81da08",
        pattern: "^Merge pull request #\\d+ from dotnet/merges/",
        engine: ".NET Regex",
        url: "https://github.com/dotnet/roslyn/blob/db9d3ac1849fe38e93508992e76309063da6ed4c/src/Tools/dotnet-roslyn-tools/Tool/PRFinder/Hosts/GitHub.cs",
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
        index: 12731usize,
        id: "c0935f50d481eb37",
        pattern: "^net\\d+\\.",
        engine: ".NET Regex",
        url: "https://github.com/dotnet/roslyn/blob/db9d3ac1849fe38e93508992e76309063da6ed4c/src/Tools/RunTests/Program.cs",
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
        index: 10780usize,
        id: "ebf1f16909d9043e",
        pattern: "^I\\d+MV4$",
        engine: ".NET Regex",
        url: "https://github.com/Azure/azure-powershell/blob/5545850085d33463c88c22c10b10d92aa20a320a/src/Websites/Websites/Utilities/CmdletHelpers.cs",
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
        index: 10453usize,
        id: "d856f5be060548e9",
        pattern: "^/[^/]+/[^/]+",
        engine: ".NET Regex",
        url: "https://github.com/dotnet/docfx/blob/99467658e2303a46aa238e330e8172c341d586de/src/Docfx.Common/Git/GitUtility.cs",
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
        index: 10676usize,
        id: "832a6295bad3588f",
        pattern: "^Backup_\\d{5,}S\\d{2}-\\d{2}$",
        engine: ".NET Regex",
        url: "https://github.com/Radarr/Radarr/blob/94ef97b1f1187aeeca20d658a747620df8980238/src/NzbDrone.Core/Parser/Parser.cs",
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
        index: 10803usize,
        id: "3ec3170664035414",
        pattern: "^Merged PR \\d+: Merging .* to ",
        engine: ".NET Regex",
        url: "https://github.com/dotnet/roslyn/blob/db9d3ac1849fe38e93508992e76309063da6ed4c/src/Tools/dotnet-roslyn-tools/Tool/PRFinder/Hosts/Azure.cs",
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
        index: 10460usize,
        id: "095a027f93683486",
        pattern: "^/\\w+:\".*\"$",
        engine: ".NET Regex",
        url: "https://github.com/dotnet/sdk/blob/dc0c776d17d3d00a98381d32c2ed3b7f8c749823/src/Cli/Microsoft.DotNet.FileBasedPrograms/FileLevelDirectiveHelpers.cs",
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
        index: 11942usize,
        id: "e87c960231d3e8ee",
        pattern: "^\\\\\\\\.*?\\\\",
        engine: ".NET Regex",
        url: "https://github.com/duplicati/duplicati/blob/19b7cbe239ab1e054d6701b63d6da318bc4f9c36/Duplicati/Library/Main/Database/Local/LocalListDatabase.cs",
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
        index: 10674usize,
        id: "21f2cce46751cba9",
        pattern: "^Az\\s*(\\d+\\.\\d+\\.\\d+)$",
        engine: ".NET Regex",
        url: "https://github.com/Azure/azure-powershell/blob/5545850085d33463c88c22c10b10d92aa20a320a/src/Accounts/Accounts/Utilities/CommandNotFoundHelper.cs",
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
        index: 12330usize,
        id: "9cd4599f53926677",
        pattern: "^\\{\\s*\\w+\\.\\w+",
        engine: ".NET Regex",
        url: "https://github.com/dotnet/maui/blob/90afade36f072e82f5918ebaf91427fb42310caa/src/Controls/src/SourceGen/CSharpExpressionHelpers.cs",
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
        index: 10589usize,
        id: "2c311c02bf2cbf6c",
        pattern: "^<\\s*(/)?\\s*(\\w+)[^>]*?(\\/)?\\s*>$",
        engine: ".NET Regex",
        url: "https://github.com/MudBlazor/MudBlazor/blob/e311c3edf9110b2c5391c1b68f25af1952b5b119/src/MudBlazor/Components/Highlighter/Splitter.cs",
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
        index: 10833usize,
        id: "8bda5c47417b84f9",
        pattern: "^Project\\s*\\(\\\"[^\"]*?\\\"\\)\\s*=\\s*\"[^\"]*?\"\\s*,\\s*\\\"(?<RELATIVEPATH>[^\"]*?)\\\"\\s*,\\s*\\\"(?<PROJECTGUID>[^\"]*?)\\\"\\s*$",
        engine: ".NET Regex",
        url: "https://github.com/dotnet/sdk/blob/dc0c776d17d3d00a98381d32c2ed3b7f8c749823/src/WebSdk/Publish/Tasks/WebConfigTelemetry.cs",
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
    support::Entry {
        local: 20usize,
        index: 10903usize,
        id: "8c0249d6bb58dbe8",
        pattern: "^ZoneId\\s*=\\s*(.*)",
        engine: ".NET Regex",
        url: "https://github.com/PowerShell/PowerShell/blob/5e7d60bac8b5cfe798e92188882a774d19cf1642/src/System.Management.Automation/utils/ClrFacade.cs",
        dialect: "dotnet",
        native: Some(native_count_20),
        rust: Some(rust_count_20),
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
        index: 12889usize,
        id: "58f73f251b126d38",
        pattern: "^ums[\\+-]?\\d+$",
        engine: ".NET Regex",
        url: "https://github.com/microsoft/PowerToys/blob/885459a2f4d63bc9548e3b015490c6e16876ad9a/src/modules/cmdpal/ext/Microsoft.CmdPal.Ext.TimeDate/Helpers/TimeAndDateHelper.cs",
        dialect: "dotnet",
        native: Some(native_count_21),
        rust: Some(rust_count_21),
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
        index: 12886usize,
        id: "b5e418d8f5aa4ccc",
        pattern: "^u[\\+-]?\\d+$",
        engine: ".NET Regex",
        url: "https://github.com/microsoft/PowerToys/blob/885459a2f4d63bc9548e3b015490c6e16876ad9a/src/modules/cmdpal/ext/Microsoft.CmdPal.Ext.TimeDate/Helpers/TimeAndDateHelper.cs",
        dialect: "dotnet",
        native: Some(native_count_22),
        rust: Some(rust_count_22),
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
        local: 23usize,
        index: 12500usize,
        id: "202919e987ed51b9",
        pattern: "^exc[+-]?\\d+[,.0-9]*$",
        engine: ".NET Regex",
        url: "https://github.com/microsoft/PowerToys/blob/885459a2f4d63bc9548e3b015490c6e16876ad9a/src/modules/cmdpal/ext/Microsoft.CmdPal.Ext.TimeDate/Helpers/TimeAndDateHelper.cs",
        dialect: "dotnet",
        native: Some(native_count_23),
        rust: Some(rust_count_23),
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
        local: 24usize,
        index: 12502usize,
        id: "ba4d7e9dee3c9e8c",
        pattern: "^exf[+-]?\\d+[,.0-9]*$",
        engine: ".NET Regex",
        url: "https://github.com/microsoft/PowerToys/blob/885459a2f4d63bc9548e3b015490c6e16876ad9a/src/modules/cmdpal/ext/Microsoft.CmdPal.Ext.TimeDate/Helpers/TimeAndDateHelper.cs",
        dialect: "dotnet",
        native: Some(native_count_24),
        rust: Some(rust_count_24),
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
        local: 25usize,
        index: 12747usize,
        id: "f9430da6c01515e5",
        pattern: "^oa[+-]?\\d+[,.0-9]*$",
        engine: ".NET Regex",
        url: "https://github.com/microsoft/PowerToys/blob/885459a2f4d63bc9548e3b015490c6e16876ad9a/src/modules/cmdpal/ext/Microsoft.CmdPal.Ext.TimeDate/Helpers/TimeAndDateHelper.cs",
        dialect: "dotnet",
        native: Some(native_count_25),
        rust: Some(rust_count_25),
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
        local: 26usize,
        index: 6919usize,
        id: "d5efe34187ba4d05",
        pattern: "\\<[^\\[\\]]*\\>$",
        engine: ".NET Regex",
        url: "https://github.com/mono/mono/blob/0f53e9e151d92944cacab3e24ac359410c606df6/mcs/tools/mono-symbolicate/StackFrameData.cs",
        dialect: "dotnet",
        native: Some(native_count_26),
        rust: Some(rust_count_26),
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
        local: 27usize,
        index: 6922usize,
        id: "dade2f72cee9935b",
        pattern: "\\<br[\\s]{0,1}[\\/]{0,1}\\>",
        engine: ".NET Regex",
        url: "https://github.com/Jackett/Jackett/blob/6fe4926bc50d78b2f09ec4c1b2d6436f82cb65a9/src/Jackett.Common/Indexers/Definitions/PreToMe.cs",
        dialect: "dotnet",
        native: Some(native_count_27),
        rust: Some(rust_count_27),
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
        local: 28usize,
        index: 7829usize,
        id: "57058d78a3bbf34c",
        pattern: "\\b[S|E]\\d+\\b",
        engine: ".NET Regex",
        url: "https://github.com/Jackett/Jackett/blob/6fe4926bc50d78b2f09ec4c1b2d6436f82cb65a9/src/Jackett.Common/Indexers/Definitions/Shazbat.cs",
        dialect: "dotnet",
        native: Some(native_count_28),
        rust: Some(rust_count_28),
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
        local: 29usize,
        index: 7857usize,
        id: "9b5973a9a11c7d73",
        pattern: "\\b\\d{4}\\b$",
        engine: ".NET Regex",
        url: "https://github.com/Jackett/Jackett/blob/6fe4926bc50d78b2f09ec4c1b2d6436f82cb65a9/src/Jackett.Common/Indexers/Definitions/Anilibria.cs",
        dialect: "dotnet",
        native: Some(native_count_29),
        rust: Some(rust_count_29),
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
        local: 30usize,
        index: 7856usize,
        id: "f2c0371ddd5cbc30",
        pattern: "\\b\\d{4}[-\\s]?\\d{4}[-\\s]?\\d{4}[-\\s]?\\d{4}\\b",
        engine: ".NET Regex",
        url: "https://github.com/microsoft/PowerToys/blob/885459a2f4d63bc9548e3b015490c6e16876ad9a/src/modules/cmdpal/Microsoft.CmdPal.Common/Services/Sanitizer/PiiRuleProvider.cs",
        dialect: "dotnet",
        native: Some(native_count_30),
        rust: Some(rust_count_30),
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
        local: 31usize,
        index: 7855usize,
        id: "e0f8cfe262480b10",
        pattern: "\\b\\d{3}-\\d{2}-\\d{4}\\b",
        engine: ".NET Regex",
        url: "https://github.com/microsoft/PowerToys/blob/885459a2f4d63bc9548e3b015490c6e16876ad9a/src/modules/cmdpal/Microsoft.CmdPal.Common/Services/Sanitizer/PiiRuleProvider.cs",
        dialect: "dotnet",
        native: Some(native_count_31),
        rust: Some(rust_count_31),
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
    fn setup_native_f9a4be19bd70cbc1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F9A4BE19BD70CBC1,
        GROUP_NAME,
        "count_dotnet_merged_pr_d_f9a4be19bd70cbc1"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f9a4be19bd70cbc1)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f9a4be19bd70cbc1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f9a4be19bd70cbc1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f9a4be19bd70cbc1)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f9a4be19bd70cbc1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f9a4be19bd70cbc1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f9a4be19bd70cbc1)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f9a4be19bd70cbc1)]
    #[bench::space_run(args = (8usize), setup = setup_native_f9a4be19bd70cbc1)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f9a4be19bd70cbc1)]
    #[bench::alternating(args = (10usize), setup = setup_native_f9a4be19bd70cbc1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f9a4be19bd70cbc1)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f9a4be19bd70cbc1)]
    fn native_f9a4be19bd70cbc1(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f9a4be19bd70cbc1"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f9a4be19bd70cbc1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F9A4BE19BD70CBC1,
        GROUP_NAME,
        "count_rust_merged_pr_d_f9a4be19bd70cbc1"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f9a4be19bd70cbc1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f9a4be19bd70cbc1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f9a4be19bd70cbc1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f9a4be19bd70cbc1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f9a4be19bd70cbc1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f9a4be19bd70cbc1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f9a4be19bd70cbc1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f9a4be19bd70cbc1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f9a4be19bd70cbc1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f9a4be19bd70cbc1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f9a4be19bd70cbc1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f9a4be19bd70cbc1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f9a4be19bd70cbc1)]
    fn rust_f9a4be19bd70cbc1(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f9a4be19bd70cbc1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f9a4be19bd70cbc1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F9A4BE19BD70CBC1,
        GROUP_NAME,
        "count_rust_merged_pr_d_f9a4be19bd70cbc1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f9a4be19bd70cbc1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f9a4be19bd70cbc1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f9a4be19bd70cbc1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f9a4be19bd70cbc1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f9a4be19bd70cbc1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f9a4be19bd70cbc1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f9a4be19bd70cbc1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f9a4be19bd70cbc1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f9a4be19bd70cbc1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f9a4be19bd70cbc1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f9a4be19bd70cbc1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f9a4be19bd70cbc1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f9a4be19bd70cbc1)]
    fn reference_f9a4be19bd70cbc1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f9a4be19bd70cbc1"
        );
        std::hint::black_box(result)
    }
    fn setup_native_637da229ad8bd325(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_637DA229AD8BD325,
        GROUP_NAME,
        "count_dotnet_timestamp_severity_message_637da229ad8bd325"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_637da229ad8bd325)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_637da229ad8bd325)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_637da229ad8bd325)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_637da229ad8bd325)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_637da229ad8bd325)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_637da229ad8bd325)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_637da229ad8bd325)]
    #[bench::zero_run(args = (7usize), setup = setup_native_637da229ad8bd325)]
    #[bench::space_run(args = (8usize), setup = setup_native_637da229ad8bd325)]
    #[bench::newline_run(args = (9usize), setup = setup_native_637da229ad8bd325)]
    #[bench::alternating(args = (10usize), setup = setup_native_637da229ad8bd325)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_637da229ad8bd325)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_637da229ad8bd325)]
    fn native_637da229ad8bd325(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_637da229ad8bd325"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_637da229ad8bd325(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_637DA229AD8BD325,
        GROUP_NAME,
        "count_rust_timestamp_severity_message_637da229ad8bd325"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_637da229ad8bd325)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_637da229ad8bd325)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_637da229ad8bd325)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_637da229ad8bd325)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_637da229ad8bd325)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_637da229ad8bd325)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_637da229ad8bd325)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_637da229ad8bd325)]
    #[bench::space_run(args = (8usize), setup = setup_rust_637da229ad8bd325)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_637da229ad8bd325)]
    #[bench::alternating(args = (10usize), setup = setup_rust_637da229ad8bd325)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_637da229ad8bd325)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_637da229ad8bd325)]
    fn rust_637da229ad8bd325(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_637da229ad8bd325"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_637da229ad8bd325(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_637DA229AD8BD325,
        GROUP_NAME,
        "count_rust_timestamp_severity_message_637da229ad8bd325"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_637da229ad8bd325)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_637da229ad8bd325)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_637da229ad8bd325)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_637da229ad8bd325)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_637da229ad8bd325)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_637da229ad8bd325)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_637da229ad8bd325)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_637da229ad8bd325)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_637da229ad8bd325)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_637da229ad8bd325)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_637da229ad8bd325)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_637da229ad8bd325)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_637da229ad8bd325)]
    fn reference_637da229ad8bd325(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_637da229ad8bd325"
        );
        std::hint::black_box(result)
    }
    fn setup_native_804fa41d0adc72f8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_804FA41D0ADC72F8,
        GROUP_NAME,
        "count_dotnet_git_version_d_804fa41d0adc72f8"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_804fa41d0adc72f8)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_804fa41d0adc72f8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_804fa41d0adc72f8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_804fa41d0adc72f8)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_804fa41d0adc72f8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_804fa41d0adc72f8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_804fa41d0adc72f8)]
    #[bench::zero_run(args = (7usize), setup = setup_native_804fa41d0adc72f8)]
    #[bench::space_run(args = (8usize), setup = setup_native_804fa41d0adc72f8)]
    #[bench::newline_run(args = (9usize), setup = setup_native_804fa41d0adc72f8)]
    #[bench::alternating(args = (10usize), setup = setup_native_804fa41d0adc72f8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_804fa41d0adc72f8)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_804fa41d0adc72f8)]
    fn native_804fa41d0adc72f8(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_804fa41d0adc72f8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_804fa41d0adc72f8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_804FA41D0ADC72F8,
        GROUP_NAME,
        "count_rust_git_version_d_804fa41d0adc72f8"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_804fa41d0adc72f8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_804fa41d0adc72f8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_804fa41d0adc72f8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_804fa41d0adc72f8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_804fa41d0adc72f8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_804fa41d0adc72f8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_804fa41d0adc72f8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_804fa41d0adc72f8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_804fa41d0adc72f8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_804fa41d0adc72f8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_804fa41d0adc72f8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_804fa41d0adc72f8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_804fa41d0adc72f8)]
    fn rust_804fa41d0adc72f8(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_804fa41d0adc72f8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_804fa41d0adc72f8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_804FA41D0ADC72F8,
        GROUP_NAME,
        "count_rust_git_version_d_804fa41d0adc72f8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_804fa41d0adc72f8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_804fa41d0adc72f8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_804fa41d0adc72f8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_804fa41d0adc72f8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_804fa41d0adc72f8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_804fa41d0adc72f8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_804fa41d0adc72f8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_804fa41d0adc72f8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_804fa41d0adc72f8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_804fa41d0adc72f8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_804fa41d0adc72f8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_804fa41d0adc72f8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_804fa41d0adc72f8)]
    fn reference_804fa41d0adc72f8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_804fa41d0adc72f8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3e2251bfd2403269(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3E2251BFD2403269,
        GROUP_NAME,
        "count_rust_pattern_3e2251bfd2403269"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3e2251bfd2403269)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3e2251bfd2403269)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3e2251bfd2403269)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3e2251bfd2403269)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3e2251bfd2403269)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3e2251bfd2403269)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3e2251bfd2403269)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3e2251bfd2403269)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3e2251bfd2403269)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3e2251bfd2403269)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3e2251bfd2403269)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3e2251bfd2403269)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3e2251bfd2403269)]
    fn rust_3e2251bfd2403269(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3e2251bfd2403269"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3e2251bfd2403269(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3E2251BFD2403269,
        GROUP_NAME,
        "count_rust_pattern_3e2251bfd2403269"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3e2251bfd2403269)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3e2251bfd2403269)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3e2251bfd2403269)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3e2251bfd2403269)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3e2251bfd2403269)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3e2251bfd2403269)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3e2251bfd2403269)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3e2251bfd2403269)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3e2251bfd2403269)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3e2251bfd2403269)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3e2251bfd2403269)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3e2251bfd2403269)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3e2251bfd2403269)]
    fn reference_3e2251bfd2403269(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3e2251bfd2403269"
        );
        std::hint::black_box(result)
    }
    fn setup_native_963dfb8c4bd1eaeb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_963DFB8C4BD1EAEB,
        GROUP_NAME,
        "count_dotnet_project_projecttypeguid_s_s_963dfb8c4bd1eaeb"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_963dfb8c4bd1eaeb)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_963dfb8c4bd1eaeb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_963dfb8c4bd1eaeb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_963dfb8c4bd1eaeb)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_963dfb8c4bd1eaeb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_963dfb8c4bd1eaeb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_963dfb8c4bd1eaeb)]
    #[bench::zero_run(args = (7usize), setup = setup_native_963dfb8c4bd1eaeb)]
    #[bench::space_run(args = (8usize), setup = setup_native_963dfb8c4bd1eaeb)]
    #[bench::newline_run(args = (9usize), setup = setup_native_963dfb8c4bd1eaeb)]
    #[bench::alternating(args = (10usize), setup = setup_native_963dfb8c4bd1eaeb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_963dfb8c4bd1eaeb)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_963dfb8c4bd1eaeb)]
    fn native_963dfb8c4bd1eaeb(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_963dfb8c4bd1eaeb"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_963dfb8c4bd1eaeb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_963DFB8C4BD1EAEB,
        GROUP_NAME,
        "count_rust_project_projecttypeguid_s_s_963dfb8c4bd1eaeb"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_963dfb8c4bd1eaeb)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_963dfb8c4bd1eaeb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_963dfb8c4bd1eaeb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_963dfb8c4bd1eaeb)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_963dfb8c4bd1eaeb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_963dfb8c4bd1eaeb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_963dfb8c4bd1eaeb)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_963dfb8c4bd1eaeb)]
    #[bench::space_run(args = (8usize), setup = setup_rust_963dfb8c4bd1eaeb)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_963dfb8c4bd1eaeb)]
    #[bench::alternating(args = (10usize), setup = setup_rust_963dfb8c4bd1eaeb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_963dfb8c4bd1eaeb)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_963dfb8c4bd1eaeb)]
    fn rust_963dfb8c4bd1eaeb(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_963dfb8c4bd1eaeb"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_963dfb8c4bd1eaeb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_963DFB8C4BD1EAEB,
        GROUP_NAME,
        "count_rust_project_projecttypeguid_s_s_963dfb8c4bd1eaeb"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_963dfb8c4bd1eaeb)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_963dfb8c4bd1eaeb)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_963dfb8c4bd1eaeb)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_963dfb8c4bd1eaeb)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_963dfb8c4bd1eaeb)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_963dfb8c4bd1eaeb)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_963dfb8c4bd1eaeb)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_963dfb8c4bd1eaeb)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_963dfb8c4bd1eaeb)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_963dfb8c4bd1eaeb)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_963dfb8c4bd1eaeb)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_963dfb8c4bd1eaeb)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_963dfb8c4bd1eaeb)]
    fn reference_963dfb8c4bd1eaeb(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_963dfb8c4bd1eaeb"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_824484e89b0101ab(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_824484E89B0101AB,
        GROUP_NAME,
        "count_rust_pattern_824484e89b0101ab"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_824484e89b0101ab)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_824484e89b0101ab)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_824484e89b0101ab)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_824484e89b0101ab)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_824484e89b0101ab)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_824484e89b0101ab)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_824484e89b0101ab)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_824484e89b0101ab)]
    #[bench::space_run(args = (8usize), setup = setup_rust_824484e89b0101ab)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_824484e89b0101ab)]
    #[bench::alternating(args = (10usize), setup = setup_rust_824484e89b0101ab)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_824484e89b0101ab)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_824484e89b0101ab)]
    fn rust_824484e89b0101ab(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_824484e89b0101ab"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_824484e89b0101ab(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_824484E89B0101AB,
        GROUP_NAME,
        "count_rust_pattern_824484e89b0101ab"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_824484e89b0101ab)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_824484e89b0101ab)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_824484e89b0101ab)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_824484e89b0101ab)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_824484e89b0101ab)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_824484e89b0101ab)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_824484e89b0101ab)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_824484e89b0101ab)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_824484e89b0101ab)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_824484e89b0101ab)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_824484e89b0101ab)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_824484e89b0101ab)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_824484e89b0101ab)]
    fn reference_824484e89b0101ab(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_824484e89b0101ab"
        );
        std::hint::black_box(result)
    }
    fn setup_native_edd8a9737d485ed6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_EDD8A9737D485ED6,
        GROUP_NAME,
        "count_dotnet_a_z0_9_title_edd8a9737d485ed6"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_edd8a9737d485ed6)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_edd8a9737d485ed6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_edd8a9737d485ed6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_edd8a9737d485ed6)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_edd8a9737d485ed6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_edd8a9737d485ed6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_edd8a9737d485ed6)]
    #[bench::zero_run(args = (7usize), setup = setup_native_edd8a9737d485ed6)]
    #[bench::space_run(args = (8usize), setup = setup_native_edd8a9737d485ed6)]
    #[bench::newline_run(args = (9usize), setup = setup_native_edd8a9737d485ed6)]
    #[bench::alternating(args = (10usize), setup = setup_native_edd8a9737d485ed6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_edd8a9737d485ed6)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_edd8a9737d485ed6)]
    fn native_edd8a9737d485ed6(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_edd8a9737d485ed6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_edd8a9737d485ed6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_EDD8A9737D485ED6,
        GROUP_NAME,
        "count_rust_a_z0_9_title_edd8a9737d485ed6"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_edd8a9737d485ed6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_edd8a9737d485ed6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_edd8a9737d485ed6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_edd8a9737d485ed6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_edd8a9737d485ed6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_edd8a9737d485ed6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_edd8a9737d485ed6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_edd8a9737d485ed6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_edd8a9737d485ed6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_edd8a9737d485ed6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_edd8a9737d485ed6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_edd8a9737d485ed6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_edd8a9737d485ed6)]
    fn rust_edd8a9737d485ed6(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_edd8a9737d485ed6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_edd8a9737d485ed6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_EDD8A9737D485ED6,
        GROUP_NAME,
        "count_rust_a_z0_9_title_edd8a9737d485ed6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_edd8a9737d485ed6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_edd8a9737d485ed6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_edd8a9737d485ed6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_edd8a9737d485ed6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_edd8a9737d485ed6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_edd8a9737d485ed6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_edd8a9737d485ed6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_edd8a9737d485ed6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_edd8a9737d485ed6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_edd8a9737d485ed6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_edd8a9737d485ed6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_edd8a9737d485ed6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_edd8a9737d485ed6)]
    fn reference_edd8a9737d485ed6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_edd8a9737d485ed6"
        );
        std::hint::black_box(result)
    }
    fn setup_native_1b1d65c0f072d8cc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_1B1D65C0F072D8CC,
        GROUP_NAME,
        "count_dotnet_ft_d_1b1d65c0f072d8cc"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_1b1d65c0f072d8cc)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_1b1d65c0f072d8cc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_1b1d65c0f072d8cc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_1b1d65c0f072d8cc)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_1b1d65c0f072d8cc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_1b1d65c0f072d8cc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_1b1d65c0f072d8cc)]
    #[bench::zero_run(args = (7usize), setup = setup_native_1b1d65c0f072d8cc)]
    #[bench::space_run(args = (8usize), setup = setup_native_1b1d65c0f072d8cc)]
    #[bench::newline_run(args = (9usize), setup = setup_native_1b1d65c0f072d8cc)]
    #[bench::alternating(args = (10usize), setup = setup_native_1b1d65c0f072d8cc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_1b1d65c0f072d8cc)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_1b1d65c0f072d8cc)]
    fn native_1b1d65c0f072d8cc(input: support::Input) -> usize {
        let result = native_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_1b1d65c0f072d8cc"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1b1d65c0f072d8cc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_1B1D65C0F072D8CC, GROUP_NAME, "count_rust_ft_d_1b1d65c0f072d8cc")]
    #[bench::empty(args = (0usize), setup = setup_rust_1b1d65c0f072d8cc)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1b1d65c0f072d8cc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1b1d65c0f072d8cc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1b1d65c0f072d8cc)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1b1d65c0f072d8cc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1b1d65c0f072d8cc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1b1d65c0f072d8cc)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1b1d65c0f072d8cc)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1b1d65c0f072d8cc)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1b1d65c0f072d8cc)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1b1d65c0f072d8cc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1b1d65c0f072d8cc)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1b1d65c0f072d8cc)]
    fn rust_1b1d65c0f072d8cc(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1b1d65c0f072d8cc"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1b1d65c0f072d8cc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1B1D65C0F072D8CC,
        GROUP_NAME,
        "count_rust_ft_d_1b1d65c0f072d8cc"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1b1d65c0f072d8cc)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1b1d65c0f072d8cc)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1b1d65c0f072d8cc)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1b1d65c0f072d8cc)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1b1d65c0f072d8cc)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1b1d65c0f072d8cc)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1b1d65c0f072d8cc)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1b1d65c0f072d8cc)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1b1d65c0f072d8cc)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1b1d65c0f072d8cc)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1b1d65c0f072d8cc)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1b1d65c0f072d8cc)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1b1d65c0f072d8cc)]
    fn reference_1b1d65c0f072d8cc(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1b1d65c0f072d8cc"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7d59c91a6d81da08(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7D59C91A6D81DA08,
        GROUP_NAME,
        "count_rust_merge_pull_request_d_7d59c91a6d81da08"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7d59c91a6d81da08)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7d59c91a6d81da08)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7d59c91a6d81da08)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7d59c91a6d81da08)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7d59c91a6d81da08)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7d59c91a6d81da08)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7d59c91a6d81da08)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7d59c91a6d81da08)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7d59c91a6d81da08)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7d59c91a6d81da08)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7d59c91a6d81da08)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7d59c91a6d81da08)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7d59c91a6d81da08)]
    fn rust_7d59c91a6d81da08(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7d59c91a6d81da08"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7d59c91a6d81da08(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7D59C91A6D81DA08,
        GROUP_NAME,
        "count_rust_merge_pull_request_d_7d59c91a6d81da08"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7d59c91a6d81da08)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7d59c91a6d81da08)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7d59c91a6d81da08)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7d59c91a6d81da08)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7d59c91a6d81da08)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7d59c91a6d81da08)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7d59c91a6d81da08)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7d59c91a6d81da08)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7d59c91a6d81da08)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7d59c91a6d81da08)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7d59c91a6d81da08)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7d59c91a6d81da08)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7d59c91a6d81da08)]
    fn reference_7d59c91a6d81da08(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7d59c91a6d81da08"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c0935f50d481eb37(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_C0935F50D481EB37, GROUP_NAME, "count_rust_net_d_c0935f50d481eb37")]
    #[bench::empty(args = (0usize), setup = setup_rust_c0935f50d481eb37)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c0935f50d481eb37)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c0935f50d481eb37)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c0935f50d481eb37)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c0935f50d481eb37)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c0935f50d481eb37)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c0935f50d481eb37)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c0935f50d481eb37)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c0935f50d481eb37)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c0935f50d481eb37)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c0935f50d481eb37)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c0935f50d481eb37)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c0935f50d481eb37)]
    fn rust_c0935f50d481eb37(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c0935f50d481eb37"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c0935f50d481eb37(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C0935F50D481EB37,
        GROUP_NAME,
        "count_rust_net_d_c0935f50d481eb37"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c0935f50d481eb37)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c0935f50d481eb37)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c0935f50d481eb37)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c0935f50d481eb37)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c0935f50d481eb37)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c0935f50d481eb37)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c0935f50d481eb37)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c0935f50d481eb37)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c0935f50d481eb37)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c0935f50d481eb37)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c0935f50d481eb37)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c0935f50d481eb37)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c0935f50d481eb37)]
    fn reference_c0935f50d481eb37(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c0935f50d481eb37"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ebf1f16909d9043e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_EBF1F16909D9043E,
        GROUP_NAME,
        "count_dotnet_i_d_mv4_ebf1f16909d9043e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ebf1f16909d9043e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ebf1f16909d9043e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ebf1f16909d9043e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ebf1f16909d9043e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ebf1f16909d9043e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ebf1f16909d9043e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ebf1f16909d9043e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ebf1f16909d9043e)]
    #[bench::space_run(args = (8usize), setup = setup_native_ebf1f16909d9043e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ebf1f16909d9043e)]
    #[bench::alternating(args = (10usize), setup = setup_native_ebf1f16909d9043e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ebf1f16909d9043e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ebf1f16909d9043e)]
    fn native_ebf1f16909d9043e(input: support::Input) -> usize {
        let result = native_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ebf1f16909d9043e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ebf1f16909d9043e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_EBF1F16909D9043E,
        GROUP_NAME,
        "count_rust_i_d_mv4_ebf1f16909d9043e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ebf1f16909d9043e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ebf1f16909d9043e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ebf1f16909d9043e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ebf1f16909d9043e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ebf1f16909d9043e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ebf1f16909d9043e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ebf1f16909d9043e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ebf1f16909d9043e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ebf1f16909d9043e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ebf1f16909d9043e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ebf1f16909d9043e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ebf1f16909d9043e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ebf1f16909d9043e)]
    fn rust_ebf1f16909d9043e(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ebf1f16909d9043e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ebf1f16909d9043e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_EBF1F16909D9043E,
        GROUP_NAME,
        "count_rust_i_d_mv4_ebf1f16909d9043e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ebf1f16909d9043e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ebf1f16909d9043e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ebf1f16909d9043e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ebf1f16909d9043e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ebf1f16909d9043e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ebf1f16909d9043e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ebf1f16909d9043e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ebf1f16909d9043e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ebf1f16909d9043e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ebf1f16909d9043e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ebf1f16909d9043e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ebf1f16909d9043e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ebf1f16909d9043e)]
    fn reference_ebf1f16909d9043e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ebf1f16909d9043e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d856f5be060548e9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D856F5BE060548E9,
        GROUP_NAME,
        "count_rust_pattern_d856f5be060548e9"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d856f5be060548e9)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d856f5be060548e9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d856f5be060548e9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d856f5be060548e9)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d856f5be060548e9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d856f5be060548e9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d856f5be060548e9)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d856f5be060548e9)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d856f5be060548e9)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d856f5be060548e9)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d856f5be060548e9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d856f5be060548e9)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d856f5be060548e9)]
    fn rust_d856f5be060548e9(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d856f5be060548e9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d856f5be060548e9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D856F5BE060548E9,
        GROUP_NAME,
        "count_rust_pattern_d856f5be060548e9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d856f5be060548e9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d856f5be060548e9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d856f5be060548e9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d856f5be060548e9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d856f5be060548e9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d856f5be060548e9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d856f5be060548e9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d856f5be060548e9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d856f5be060548e9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d856f5be060548e9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d856f5be060548e9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d856f5be060548e9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d856f5be060548e9)]
    fn reference_d856f5be060548e9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d856f5be060548e9"
        );
        std::hint::black_box(result)
    }
    fn setup_native_832a6295bad3588f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_832A6295BAD3588F,
        GROUP_NAME,
        "count_dotnet_backup_d_5_s_832a6295bad3588f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_832a6295bad3588f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_832a6295bad3588f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_832a6295bad3588f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_832a6295bad3588f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_832a6295bad3588f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_832a6295bad3588f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_832a6295bad3588f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_832a6295bad3588f)]
    #[bench::space_run(args = (8usize), setup = setup_native_832a6295bad3588f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_832a6295bad3588f)]
    #[bench::alternating(args = (10usize), setup = setup_native_832a6295bad3588f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_832a6295bad3588f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_832a6295bad3588f)]
    fn native_832a6295bad3588f(input: support::Input) -> usize {
        let result = native_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_832a6295bad3588f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_832a6295bad3588f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_832A6295BAD3588F,
        GROUP_NAME,
        "count_rust_backup_d_5_s_832a6295bad3588f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_832a6295bad3588f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_832a6295bad3588f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_832a6295bad3588f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_832a6295bad3588f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_832a6295bad3588f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_832a6295bad3588f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_832a6295bad3588f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_832a6295bad3588f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_832a6295bad3588f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_832a6295bad3588f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_832a6295bad3588f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_832a6295bad3588f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_832a6295bad3588f)]
    fn rust_832a6295bad3588f(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_832a6295bad3588f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_832a6295bad3588f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_832A6295BAD3588F,
        GROUP_NAME,
        "count_rust_backup_d_5_s_832a6295bad3588f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_832a6295bad3588f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_832a6295bad3588f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_832a6295bad3588f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_832a6295bad3588f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_832a6295bad3588f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_832a6295bad3588f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_832a6295bad3588f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_832a6295bad3588f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_832a6295bad3588f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_832a6295bad3588f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_832a6295bad3588f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_832a6295bad3588f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_832a6295bad3588f)]
    fn reference_832a6295bad3588f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_832a6295bad3588f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3ec3170664035414(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3EC3170664035414,
        GROUP_NAME,
        "count_rust_merged_pr_d_merging_3ec3170664035414"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3ec3170664035414)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3ec3170664035414)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3ec3170664035414)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3ec3170664035414)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3ec3170664035414)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3ec3170664035414)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3ec3170664035414)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3ec3170664035414)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3ec3170664035414)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3ec3170664035414)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3ec3170664035414)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3ec3170664035414)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3ec3170664035414)]
    fn rust_3ec3170664035414(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3ec3170664035414"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3ec3170664035414(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3EC3170664035414,
        GROUP_NAME,
        "count_rust_merged_pr_d_merging_3ec3170664035414"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3ec3170664035414)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3ec3170664035414)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3ec3170664035414)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3ec3170664035414)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3ec3170664035414)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3ec3170664035414)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3ec3170664035414)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3ec3170664035414)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3ec3170664035414)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3ec3170664035414)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3ec3170664035414)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3ec3170664035414)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3ec3170664035414)]
    fn reference_3ec3170664035414(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3ec3170664035414"
        );
        std::hint::black_box(result)
    }
    fn setup_native_095a027f93683486(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_095A027F93683486, GROUP_NAME, "count_dotnet_w_095a027f93683486")]
    #[bench::empty(args = (0usize), setup = setup_native_095a027f93683486)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_095a027f93683486)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_095a027f93683486)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_095a027f93683486)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_095a027f93683486)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_095a027f93683486)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_095a027f93683486)]
    #[bench::zero_run(args = (7usize), setup = setup_native_095a027f93683486)]
    #[bench::space_run(args = (8usize), setup = setup_native_095a027f93683486)]
    #[bench::newline_run(args = (9usize), setup = setup_native_095a027f93683486)]
    #[bench::alternating(args = (10usize), setup = setup_native_095a027f93683486)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_095a027f93683486)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_095a027f93683486)]
    fn native_095a027f93683486(input: support::Input) -> usize {
        let result = native_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_095a027f93683486"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_095a027f93683486(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_095A027F93683486, GROUP_NAME, "count_rust_w_095a027f93683486")]
    #[bench::empty(args = (0usize), setup = setup_rust_095a027f93683486)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_095a027f93683486)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_095a027f93683486)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_095a027f93683486)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_095a027f93683486)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_095a027f93683486)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_095a027f93683486)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_095a027f93683486)]
    #[bench::space_run(args = (8usize), setup = setup_rust_095a027f93683486)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_095a027f93683486)]
    #[bench::alternating(args = (10usize), setup = setup_rust_095a027f93683486)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_095a027f93683486)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_095a027f93683486)]
    fn rust_095a027f93683486(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_095a027f93683486"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_095a027f93683486(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_095A027F93683486,
        GROUP_NAME,
        "count_rust_w_095a027f93683486"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_095a027f93683486)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_095a027f93683486)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_095a027f93683486)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_095a027f93683486)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_095a027f93683486)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_095a027f93683486)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_095a027f93683486)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_095a027f93683486)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_095a027f93683486)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_095a027f93683486)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_095a027f93683486)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_095a027f93683486)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_095a027f93683486)]
    fn reference_095a027f93683486(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_095a027f93683486"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e87c960231d3e8ee(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E87C960231D3E8EE,
        GROUP_NAME,
        "count_rust_pattern_e87c960231d3e8ee"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e87c960231d3e8ee)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e87c960231d3e8ee)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e87c960231d3e8ee)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e87c960231d3e8ee)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e87c960231d3e8ee)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e87c960231d3e8ee)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e87c960231d3e8ee)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e87c960231d3e8ee)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e87c960231d3e8ee)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e87c960231d3e8ee)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e87c960231d3e8ee)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e87c960231d3e8ee)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e87c960231d3e8ee)]
    fn rust_e87c960231d3e8ee(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e87c960231d3e8ee"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e87c960231d3e8ee(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E87C960231D3E8EE,
        GROUP_NAME,
        "count_rust_pattern_e87c960231d3e8ee"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e87c960231d3e8ee)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e87c960231d3e8ee)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e87c960231d3e8ee)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e87c960231d3e8ee)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e87c960231d3e8ee)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e87c960231d3e8ee)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e87c960231d3e8ee)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e87c960231d3e8ee)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e87c960231d3e8ee)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e87c960231d3e8ee)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e87c960231d3e8ee)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e87c960231d3e8ee)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e87c960231d3e8ee)]
    fn reference_e87c960231d3e8ee(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e87c960231d3e8ee"
        );
        std::hint::black_box(result)
    }
    fn setup_native_21f2cce46751cba9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_21F2CCE46751CBA9,
        GROUP_NAME,
        "count_dotnet_az_s_d_d_21f2cce46751cba9"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_21f2cce46751cba9)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_21f2cce46751cba9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_21f2cce46751cba9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_21f2cce46751cba9)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_21f2cce46751cba9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_21f2cce46751cba9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_21f2cce46751cba9)]
    #[bench::zero_run(args = (7usize), setup = setup_native_21f2cce46751cba9)]
    #[bench::space_run(args = (8usize), setup = setup_native_21f2cce46751cba9)]
    #[bench::newline_run(args = (9usize), setup = setup_native_21f2cce46751cba9)]
    #[bench::alternating(args = (10usize), setup = setup_native_21f2cce46751cba9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_21f2cce46751cba9)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_21f2cce46751cba9)]
    fn native_21f2cce46751cba9(input: support::Input) -> usize {
        let result = native_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_21f2cce46751cba9"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_21f2cce46751cba9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_21F2CCE46751CBA9,
        GROUP_NAME,
        "count_rust_az_s_d_d_21f2cce46751cba9"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_21f2cce46751cba9)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_21f2cce46751cba9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_21f2cce46751cba9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_21f2cce46751cba9)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_21f2cce46751cba9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_21f2cce46751cba9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_21f2cce46751cba9)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_21f2cce46751cba9)]
    #[bench::space_run(args = (8usize), setup = setup_rust_21f2cce46751cba9)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_21f2cce46751cba9)]
    #[bench::alternating(args = (10usize), setup = setup_rust_21f2cce46751cba9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_21f2cce46751cba9)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_21f2cce46751cba9)]
    fn rust_21f2cce46751cba9(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_21f2cce46751cba9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_21f2cce46751cba9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_21F2CCE46751CBA9,
        GROUP_NAME,
        "count_rust_az_s_d_d_21f2cce46751cba9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_21f2cce46751cba9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_21f2cce46751cba9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_21f2cce46751cba9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_21f2cce46751cba9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_21f2cce46751cba9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_21f2cce46751cba9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_21f2cce46751cba9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_21f2cce46751cba9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_21f2cce46751cba9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_21f2cce46751cba9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_21f2cce46751cba9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_21f2cce46751cba9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_21f2cce46751cba9)]
    fn reference_21f2cce46751cba9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_21f2cce46751cba9"
        );
        std::hint::black_box(result)
    }
    fn setup_native_9cd4599f53926677(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_9CD4599F53926677,
        GROUP_NAME,
        "count_dotnet_s_w_w_9cd4599f53926677"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_9cd4599f53926677)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_9cd4599f53926677)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_9cd4599f53926677)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_9cd4599f53926677)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_9cd4599f53926677)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_9cd4599f53926677)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_9cd4599f53926677)]
    #[bench::zero_run(args = (7usize), setup = setup_native_9cd4599f53926677)]
    #[bench::space_run(args = (8usize), setup = setup_native_9cd4599f53926677)]
    #[bench::newline_run(args = (9usize), setup = setup_native_9cd4599f53926677)]
    #[bench::alternating(args = (10usize), setup = setup_native_9cd4599f53926677)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_9cd4599f53926677)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_9cd4599f53926677)]
    fn native_9cd4599f53926677(input: support::Input) -> usize {
        let result = native_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_9cd4599f53926677"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9cd4599f53926677(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_9CD4599F53926677, GROUP_NAME, "count_rust_s_w_w_9cd4599f53926677")]
    #[bench::empty(args = (0usize), setup = setup_rust_9cd4599f53926677)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9cd4599f53926677)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9cd4599f53926677)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9cd4599f53926677)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9cd4599f53926677)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9cd4599f53926677)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9cd4599f53926677)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9cd4599f53926677)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9cd4599f53926677)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9cd4599f53926677)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9cd4599f53926677)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9cd4599f53926677)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9cd4599f53926677)]
    fn rust_9cd4599f53926677(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9cd4599f53926677"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9cd4599f53926677(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9CD4599F53926677,
        GROUP_NAME,
        "count_rust_s_w_w_9cd4599f53926677"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9cd4599f53926677)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9cd4599f53926677)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9cd4599f53926677)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9cd4599f53926677)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9cd4599f53926677)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9cd4599f53926677)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9cd4599f53926677)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9cd4599f53926677)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9cd4599f53926677)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9cd4599f53926677)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9cd4599f53926677)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9cd4599f53926677)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9cd4599f53926677)]
    fn reference_9cd4599f53926677(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9cd4599f53926677"
        );
        std::hint::black_box(result)
    }
    fn setup_native_2c311c02bf2cbf6c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_2C311C02BF2CBF6C,
        GROUP_NAME,
        "count_dotnet_s_s_w_s_2c311c02bf2cbf6c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_2c311c02bf2cbf6c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_2c311c02bf2cbf6c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_2c311c02bf2cbf6c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_2c311c02bf2cbf6c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_2c311c02bf2cbf6c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_2c311c02bf2cbf6c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_2c311c02bf2cbf6c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_2c311c02bf2cbf6c)]
    #[bench::space_run(args = (8usize), setup = setup_native_2c311c02bf2cbf6c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_2c311c02bf2cbf6c)]
    #[bench::alternating(args = (10usize), setup = setup_native_2c311c02bf2cbf6c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_2c311c02bf2cbf6c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_2c311c02bf2cbf6c)]
    fn native_2c311c02bf2cbf6c(input: support::Input) -> usize {
        let result = native_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_2c311c02bf2cbf6c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2c311c02bf2cbf6c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2C311C02BF2CBF6C,
        GROUP_NAME,
        "count_rust_s_s_w_s_2c311c02bf2cbf6c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2c311c02bf2cbf6c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2c311c02bf2cbf6c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2c311c02bf2cbf6c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2c311c02bf2cbf6c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2c311c02bf2cbf6c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2c311c02bf2cbf6c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2c311c02bf2cbf6c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2c311c02bf2cbf6c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2c311c02bf2cbf6c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2c311c02bf2cbf6c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2c311c02bf2cbf6c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2c311c02bf2cbf6c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2c311c02bf2cbf6c)]
    fn rust_2c311c02bf2cbf6c(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2c311c02bf2cbf6c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2c311c02bf2cbf6c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2C311C02BF2CBF6C,
        GROUP_NAME,
        "count_rust_s_s_w_s_2c311c02bf2cbf6c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2c311c02bf2cbf6c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2c311c02bf2cbf6c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2c311c02bf2cbf6c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2c311c02bf2cbf6c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2c311c02bf2cbf6c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2c311c02bf2cbf6c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2c311c02bf2cbf6c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2c311c02bf2cbf6c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2c311c02bf2cbf6c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2c311c02bf2cbf6c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2c311c02bf2cbf6c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2c311c02bf2cbf6c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2c311c02bf2cbf6c)]
    fn reference_2c311c02bf2cbf6c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2c311c02bf2cbf6c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_8bda5c47417b84f9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_8BDA5C47417B84F9,
        GROUP_NAME,
        "count_dotnet_project_s_s_s_8bda5c47417b84f9"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_8bda5c47417b84f9)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_8bda5c47417b84f9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_8bda5c47417b84f9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_8bda5c47417b84f9)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_8bda5c47417b84f9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_8bda5c47417b84f9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_8bda5c47417b84f9)]
    #[bench::zero_run(args = (7usize), setup = setup_native_8bda5c47417b84f9)]
    #[bench::space_run(args = (8usize), setup = setup_native_8bda5c47417b84f9)]
    #[bench::newline_run(args = (9usize), setup = setup_native_8bda5c47417b84f9)]
    #[bench::alternating(args = (10usize), setup = setup_native_8bda5c47417b84f9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_8bda5c47417b84f9)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_8bda5c47417b84f9)]
    fn native_8bda5c47417b84f9(input: support::Input) -> usize {
        let result = native_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_8bda5c47417b84f9"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8bda5c47417b84f9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8BDA5C47417B84F9,
        GROUP_NAME,
        "count_rust_project_s_s_s_8bda5c47417b84f9"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8bda5c47417b84f9)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8bda5c47417b84f9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8bda5c47417b84f9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8bda5c47417b84f9)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8bda5c47417b84f9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8bda5c47417b84f9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8bda5c47417b84f9)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8bda5c47417b84f9)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8bda5c47417b84f9)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8bda5c47417b84f9)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8bda5c47417b84f9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8bda5c47417b84f9)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8bda5c47417b84f9)]
    fn rust_8bda5c47417b84f9(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8bda5c47417b84f9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8bda5c47417b84f9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8BDA5C47417B84F9,
        GROUP_NAME,
        "count_rust_project_s_s_s_8bda5c47417b84f9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8bda5c47417b84f9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8bda5c47417b84f9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8bda5c47417b84f9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8bda5c47417b84f9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8bda5c47417b84f9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8bda5c47417b84f9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8bda5c47417b84f9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8bda5c47417b84f9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8bda5c47417b84f9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8bda5c47417b84f9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8bda5c47417b84f9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8bda5c47417b84f9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8bda5c47417b84f9)]
    fn reference_8bda5c47417b84f9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8bda5c47417b84f9"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8c0249d6bb58dbe8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8C0249D6BB58DBE8,
        GROUP_NAME,
        "count_rust_zoneid_s_s_8c0249d6bb58dbe8"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8c0249d6bb58dbe8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8c0249d6bb58dbe8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8c0249d6bb58dbe8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8c0249d6bb58dbe8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8c0249d6bb58dbe8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8c0249d6bb58dbe8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8c0249d6bb58dbe8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8c0249d6bb58dbe8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8c0249d6bb58dbe8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8c0249d6bb58dbe8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8c0249d6bb58dbe8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8c0249d6bb58dbe8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8c0249d6bb58dbe8)]
    fn rust_8c0249d6bb58dbe8(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8c0249d6bb58dbe8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8c0249d6bb58dbe8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8C0249D6BB58DBE8,
        GROUP_NAME,
        "count_rust_zoneid_s_s_8c0249d6bb58dbe8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8c0249d6bb58dbe8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8c0249d6bb58dbe8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8c0249d6bb58dbe8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8c0249d6bb58dbe8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8c0249d6bb58dbe8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8c0249d6bb58dbe8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8c0249d6bb58dbe8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8c0249d6bb58dbe8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8c0249d6bb58dbe8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8c0249d6bb58dbe8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8c0249d6bb58dbe8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8c0249d6bb58dbe8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8c0249d6bb58dbe8)]
    fn reference_8c0249d6bb58dbe8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8c0249d6bb58dbe8"
        );
        std::hint::black_box(result)
    }
    fn setup_native_58f73f251b126d38(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_58F73F251B126D38,
        GROUP_NAME,
        "count_dotnet_ums_d_58f73f251b126d38"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_58f73f251b126d38)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_58f73f251b126d38)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_58f73f251b126d38)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_58f73f251b126d38)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_58f73f251b126d38)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_58f73f251b126d38)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_58f73f251b126d38)]
    #[bench::zero_run(args = (7usize), setup = setup_native_58f73f251b126d38)]
    #[bench::space_run(args = (8usize), setup = setup_native_58f73f251b126d38)]
    #[bench::newline_run(args = (9usize), setup = setup_native_58f73f251b126d38)]
    #[bench::alternating(args = (10usize), setup = setup_native_58f73f251b126d38)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_58f73f251b126d38)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_58f73f251b126d38)]
    fn native_58f73f251b126d38(input: support::Input) -> usize {
        let result = native_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_58f73f251b126d38"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_58f73f251b126d38(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_58F73F251B126D38, GROUP_NAME, "count_rust_ums_d_58f73f251b126d38")]
    #[bench::empty(args = (0usize), setup = setup_rust_58f73f251b126d38)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_58f73f251b126d38)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_58f73f251b126d38)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_58f73f251b126d38)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_58f73f251b126d38)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_58f73f251b126d38)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_58f73f251b126d38)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_58f73f251b126d38)]
    #[bench::space_run(args = (8usize), setup = setup_rust_58f73f251b126d38)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_58f73f251b126d38)]
    #[bench::alternating(args = (10usize), setup = setup_rust_58f73f251b126d38)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_58f73f251b126d38)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_58f73f251b126d38)]
    fn rust_58f73f251b126d38(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_58f73f251b126d38"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_58f73f251b126d38(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_58F73F251B126D38,
        GROUP_NAME,
        "count_rust_ums_d_58f73f251b126d38"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_58f73f251b126d38)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_58f73f251b126d38)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_58f73f251b126d38)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_58f73f251b126d38)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_58f73f251b126d38)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_58f73f251b126d38)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_58f73f251b126d38)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_58f73f251b126d38)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_58f73f251b126d38)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_58f73f251b126d38)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_58f73f251b126d38)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_58f73f251b126d38)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_58f73f251b126d38)]
    fn reference_58f73f251b126d38(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_58f73f251b126d38"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b5e418d8f5aa4ccc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B5E418D8F5AA4CCC,
        GROUP_NAME,
        "count_dotnet_u_d_b5e418d8f5aa4ccc"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b5e418d8f5aa4ccc)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b5e418d8f5aa4ccc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b5e418d8f5aa4ccc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b5e418d8f5aa4ccc)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b5e418d8f5aa4ccc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b5e418d8f5aa4ccc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b5e418d8f5aa4ccc)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b5e418d8f5aa4ccc)]
    #[bench::space_run(args = (8usize), setup = setup_native_b5e418d8f5aa4ccc)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b5e418d8f5aa4ccc)]
    #[bench::alternating(args = (10usize), setup = setup_native_b5e418d8f5aa4ccc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b5e418d8f5aa4ccc)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b5e418d8f5aa4ccc)]
    fn native_b5e418d8f5aa4ccc(input: support::Input) -> usize {
        let result = native_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b5e418d8f5aa4ccc"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b5e418d8f5aa4ccc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_B5E418D8F5AA4CCC, GROUP_NAME, "count_rust_u_d_b5e418d8f5aa4ccc")]
    #[bench::empty(args = (0usize), setup = setup_rust_b5e418d8f5aa4ccc)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b5e418d8f5aa4ccc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b5e418d8f5aa4ccc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b5e418d8f5aa4ccc)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b5e418d8f5aa4ccc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b5e418d8f5aa4ccc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b5e418d8f5aa4ccc)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b5e418d8f5aa4ccc)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b5e418d8f5aa4ccc)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b5e418d8f5aa4ccc)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b5e418d8f5aa4ccc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b5e418d8f5aa4ccc)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b5e418d8f5aa4ccc)]
    fn rust_b5e418d8f5aa4ccc(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b5e418d8f5aa4ccc"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b5e418d8f5aa4ccc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B5E418D8F5AA4CCC,
        GROUP_NAME,
        "count_rust_u_d_b5e418d8f5aa4ccc"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b5e418d8f5aa4ccc)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b5e418d8f5aa4ccc)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b5e418d8f5aa4ccc)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b5e418d8f5aa4ccc)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b5e418d8f5aa4ccc)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b5e418d8f5aa4ccc)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b5e418d8f5aa4ccc)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b5e418d8f5aa4ccc)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b5e418d8f5aa4ccc)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b5e418d8f5aa4ccc)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b5e418d8f5aa4ccc)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b5e418d8f5aa4ccc)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b5e418d8f5aa4ccc)]
    fn reference_b5e418d8f5aa4ccc(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b5e418d8f5aa4ccc"
        );
        std::hint::black_box(result)
    }
    fn setup_native_202919e987ed51b9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_202919E987ED51B9,
        GROUP_NAME,
        "count_dotnet_exc_d_0_9_202919e987ed51b9"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_202919e987ed51b9)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_202919e987ed51b9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_202919e987ed51b9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_202919e987ed51b9)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_202919e987ed51b9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_202919e987ed51b9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_202919e987ed51b9)]
    #[bench::zero_run(args = (7usize), setup = setup_native_202919e987ed51b9)]
    #[bench::space_run(args = (8usize), setup = setup_native_202919e987ed51b9)]
    #[bench::newline_run(args = (9usize), setup = setup_native_202919e987ed51b9)]
    #[bench::alternating(args = (10usize), setup = setup_native_202919e987ed51b9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_202919e987ed51b9)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_202919e987ed51b9)]
    fn native_202919e987ed51b9(input: support::Input) -> usize {
        let result = native_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_202919e987ed51b9"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_202919e987ed51b9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_202919E987ED51B9,
        GROUP_NAME,
        "count_rust_exc_d_0_9_202919e987ed51b9"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_202919e987ed51b9)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_202919e987ed51b9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_202919e987ed51b9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_202919e987ed51b9)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_202919e987ed51b9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_202919e987ed51b9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_202919e987ed51b9)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_202919e987ed51b9)]
    #[bench::space_run(args = (8usize), setup = setup_rust_202919e987ed51b9)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_202919e987ed51b9)]
    #[bench::alternating(args = (10usize), setup = setup_rust_202919e987ed51b9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_202919e987ed51b9)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_202919e987ed51b9)]
    fn rust_202919e987ed51b9(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_202919e987ed51b9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_202919e987ed51b9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_202919E987ED51B9,
        GROUP_NAME,
        "count_rust_exc_d_0_9_202919e987ed51b9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_202919e987ed51b9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_202919e987ed51b9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_202919e987ed51b9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_202919e987ed51b9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_202919e987ed51b9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_202919e987ed51b9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_202919e987ed51b9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_202919e987ed51b9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_202919e987ed51b9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_202919e987ed51b9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_202919e987ed51b9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_202919e987ed51b9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_202919e987ed51b9)]
    fn reference_202919e987ed51b9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_202919e987ed51b9"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ba4d7e9dee3c9e8c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_BA4D7E9DEE3C9E8C,
        GROUP_NAME,
        "count_dotnet_exf_d_0_9_ba4d7e9dee3c9e8c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ba4d7e9dee3c9e8c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ba4d7e9dee3c9e8c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ba4d7e9dee3c9e8c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ba4d7e9dee3c9e8c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ba4d7e9dee3c9e8c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ba4d7e9dee3c9e8c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ba4d7e9dee3c9e8c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ba4d7e9dee3c9e8c)]
    #[bench::space_run(args = (8usize), setup = setup_native_ba4d7e9dee3c9e8c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ba4d7e9dee3c9e8c)]
    #[bench::alternating(args = (10usize), setup = setup_native_ba4d7e9dee3c9e8c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ba4d7e9dee3c9e8c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ba4d7e9dee3c9e8c)]
    fn native_ba4d7e9dee3c9e8c(input: support::Input) -> usize {
        let result = native_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ba4d7e9dee3c9e8c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ba4d7e9dee3c9e8c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_BA4D7E9DEE3C9E8C,
        GROUP_NAME,
        "count_rust_exf_d_0_9_ba4d7e9dee3c9e8c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ba4d7e9dee3c9e8c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ba4d7e9dee3c9e8c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ba4d7e9dee3c9e8c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ba4d7e9dee3c9e8c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ba4d7e9dee3c9e8c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ba4d7e9dee3c9e8c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ba4d7e9dee3c9e8c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ba4d7e9dee3c9e8c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ba4d7e9dee3c9e8c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ba4d7e9dee3c9e8c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ba4d7e9dee3c9e8c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ba4d7e9dee3c9e8c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ba4d7e9dee3c9e8c)]
    fn rust_ba4d7e9dee3c9e8c(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ba4d7e9dee3c9e8c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ba4d7e9dee3c9e8c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BA4D7E9DEE3C9E8C,
        GROUP_NAME,
        "count_rust_exf_d_0_9_ba4d7e9dee3c9e8c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ba4d7e9dee3c9e8c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ba4d7e9dee3c9e8c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ba4d7e9dee3c9e8c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ba4d7e9dee3c9e8c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ba4d7e9dee3c9e8c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ba4d7e9dee3c9e8c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ba4d7e9dee3c9e8c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ba4d7e9dee3c9e8c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ba4d7e9dee3c9e8c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ba4d7e9dee3c9e8c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ba4d7e9dee3c9e8c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ba4d7e9dee3c9e8c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ba4d7e9dee3c9e8c)]
    fn reference_ba4d7e9dee3c9e8c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ba4d7e9dee3c9e8c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f9430da6c01515e5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F9430DA6C01515E5,
        GROUP_NAME,
        "count_dotnet_oa_d_0_9_f9430da6c01515e5"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f9430da6c01515e5)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f9430da6c01515e5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f9430da6c01515e5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f9430da6c01515e5)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f9430da6c01515e5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f9430da6c01515e5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f9430da6c01515e5)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f9430da6c01515e5)]
    #[bench::space_run(args = (8usize), setup = setup_native_f9430da6c01515e5)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f9430da6c01515e5)]
    #[bench::alternating(args = (10usize), setup = setup_native_f9430da6c01515e5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f9430da6c01515e5)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f9430da6c01515e5)]
    fn native_f9430da6c01515e5(input: support::Input) -> usize {
        let result = native_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f9430da6c01515e5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f9430da6c01515e5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F9430DA6C01515E5,
        GROUP_NAME,
        "count_rust_oa_d_0_9_f9430da6c01515e5"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f9430da6c01515e5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f9430da6c01515e5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f9430da6c01515e5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f9430da6c01515e5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f9430da6c01515e5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f9430da6c01515e5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f9430da6c01515e5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f9430da6c01515e5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f9430da6c01515e5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f9430da6c01515e5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f9430da6c01515e5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f9430da6c01515e5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f9430da6c01515e5)]
    fn rust_f9430da6c01515e5(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f9430da6c01515e5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f9430da6c01515e5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F9430DA6C01515E5,
        GROUP_NAME,
        "count_rust_oa_d_0_9_f9430da6c01515e5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f9430da6c01515e5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f9430da6c01515e5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f9430da6c01515e5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f9430da6c01515e5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f9430da6c01515e5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f9430da6c01515e5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f9430da6c01515e5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f9430da6c01515e5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f9430da6c01515e5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f9430da6c01515e5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f9430da6c01515e5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f9430da6c01515e5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f9430da6c01515e5)]
    fn reference_f9430da6c01515e5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f9430da6c01515e5"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d5efe34187ba4d05(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D5EFE34187BA4D05,
        GROUP_NAME,
        "count_dotnet_pattern_d5efe34187ba4d05"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d5efe34187ba4d05)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d5efe34187ba4d05)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d5efe34187ba4d05)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d5efe34187ba4d05)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d5efe34187ba4d05)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d5efe34187ba4d05)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d5efe34187ba4d05)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d5efe34187ba4d05)]
    #[bench::space_run(args = (8usize), setup = setup_native_d5efe34187ba4d05)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d5efe34187ba4d05)]
    #[bench::alternating(args = (10usize), setup = setup_native_d5efe34187ba4d05)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d5efe34187ba4d05)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d5efe34187ba4d05)]
    fn native_d5efe34187ba4d05(input: support::Input) -> usize {
        let result = native_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d5efe34187ba4d05"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d5efe34187ba4d05(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D5EFE34187BA4D05,
        GROUP_NAME,
        "count_rust_pattern_d5efe34187ba4d05"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d5efe34187ba4d05)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d5efe34187ba4d05)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d5efe34187ba4d05)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d5efe34187ba4d05)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d5efe34187ba4d05)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d5efe34187ba4d05)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d5efe34187ba4d05)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d5efe34187ba4d05)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d5efe34187ba4d05)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d5efe34187ba4d05)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d5efe34187ba4d05)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d5efe34187ba4d05)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d5efe34187ba4d05)]
    fn rust_d5efe34187ba4d05(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d5efe34187ba4d05"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d5efe34187ba4d05(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D5EFE34187BA4D05,
        GROUP_NAME,
        "count_rust_pattern_d5efe34187ba4d05"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d5efe34187ba4d05)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d5efe34187ba4d05)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d5efe34187ba4d05)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d5efe34187ba4d05)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d5efe34187ba4d05)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d5efe34187ba4d05)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d5efe34187ba4d05)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d5efe34187ba4d05)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d5efe34187ba4d05)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d5efe34187ba4d05)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d5efe34187ba4d05)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d5efe34187ba4d05)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d5efe34187ba4d05)]
    fn reference_d5efe34187ba4d05(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d5efe34187ba4d05"
        );
        std::hint::black_box(result)
    }
    fn setup_native_dade2f72cee9935b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_DADE2F72CEE9935B,
        GROUP_NAME,
        "count_dotnet_br_s_0_1_dade2f72cee9935b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_dade2f72cee9935b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_dade2f72cee9935b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_dade2f72cee9935b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_dade2f72cee9935b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_dade2f72cee9935b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_dade2f72cee9935b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_dade2f72cee9935b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_dade2f72cee9935b)]
    #[bench::space_run(args = (8usize), setup = setup_native_dade2f72cee9935b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_dade2f72cee9935b)]
    #[bench::alternating(args = (10usize), setup = setup_native_dade2f72cee9935b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_dade2f72cee9935b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_dade2f72cee9935b)]
    fn native_dade2f72cee9935b(input: support::Input) -> usize {
        let result = native_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_dade2f72cee9935b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_dade2f72cee9935b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_DADE2F72CEE9935B,
        GROUP_NAME,
        "count_rust_br_s_0_1_dade2f72cee9935b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_dade2f72cee9935b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_dade2f72cee9935b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_dade2f72cee9935b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_dade2f72cee9935b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_dade2f72cee9935b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_dade2f72cee9935b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_dade2f72cee9935b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_dade2f72cee9935b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_dade2f72cee9935b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_dade2f72cee9935b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_dade2f72cee9935b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_dade2f72cee9935b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_dade2f72cee9935b)]
    fn rust_dade2f72cee9935b(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_dade2f72cee9935b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_dade2f72cee9935b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DADE2F72CEE9935B,
        GROUP_NAME,
        "count_rust_br_s_0_1_dade2f72cee9935b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_dade2f72cee9935b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_dade2f72cee9935b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_dade2f72cee9935b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_dade2f72cee9935b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_dade2f72cee9935b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_dade2f72cee9935b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_dade2f72cee9935b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_dade2f72cee9935b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_dade2f72cee9935b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_dade2f72cee9935b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_dade2f72cee9935b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_dade2f72cee9935b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_dade2f72cee9935b)]
    fn reference_dade2f72cee9935b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_dade2f72cee9935b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_57058d78a3bbf34c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_57058D78A3BBF34C,
        GROUP_NAME,
        "count_dotnet_b_s_e_d_57058d78a3bbf34c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_57058d78a3bbf34c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_57058d78a3bbf34c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_57058d78a3bbf34c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_57058d78a3bbf34c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_57058d78a3bbf34c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_57058d78a3bbf34c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_57058d78a3bbf34c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_57058d78a3bbf34c)]
    #[bench::space_run(args = (8usize), setup = setup_native_57058d78a3bbf34c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_57058d78a3bbf34c)]
    #[bench::alternating(args = (10usize), setup = setup_native_57058d78a3bbf34c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_57058d78a3bbf34c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_57058d78a3bbf34c)]
    fn native_57058d78a3bbf34c(input: support::Input) -> usize {
        let result = native_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_57058d78a3bbf34c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_57058d78a3bbf34c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_57058D78A3BBF34C,
        GROUP_NAME,
        "count_rust_b_s_e_d_57058d78a3bbf34c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_57058d78a3bbf34c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_57058d78a3bbf34c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_57058d78a3bbf34c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_57058d78a3bbf34c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_57058d78a3bbf34c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_57058d78a3bbf34c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_57058d78a3bbf34c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_57058d78a3bbf34c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_57058d78a3bbf34c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_57058d78a3bbf34c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_57058d78a3bbf34c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_57058d78a3bbf34c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_57058d78a3bbf34c)]
    fn rust_57058d78a3bbf34c(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_57058d78a3bbf34c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_57058d78a3bbf34c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_57058D78A3BBF34C,
        GROUP_NAME,
        "count_rust_b_s_e_d_57058d78a3bbf34c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_57058d78a3bbf34c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_57058d78a3bbf34c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_57058d78a3bbf34c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_57058d78a3bbf34c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_57058d78a3bbf34c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_57058d78a3bbf34c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_57058d78a3bbf34c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_57058d78a3bbf34c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_57058d78a3bbf34c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_57058d78a3bbf34c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_57058d78a3bbf34c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_57058d78a3bbf34c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_57058d78a3bbf34c)]
    fn reference_57058d78a3bbf34c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_57058d78a3bbf34c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_9b5973a9a11c7d73(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_9B5973A9A11C7D73,
        GROUP_NAME,
        "count_dotnet_b_d_4_b_9b5973a9a11c7d73"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_9b5973a9a11c7d73)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_9b5973a9a11c7d73)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_9b5973a9a11c7d73)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_9b5973a9a11c7d73)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_9b5973a9a11c7d73)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_9b5973a9a11c7d73)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_9b5973a9a11c7d73)]
    #[bench::zero_run(args = (7usize), setup = setup_native_9b5973a9a11c7d73)]
    #[bench::space_run(args = (8usize), setup = setup_native_9b5973a9a11c7d73)]
    #[bench::newline_run(args = (9usize), setup = setup_native_9b5973a9a11c7d73)]
    #[bench::alternating(args = (10usize), setup = setup_native_9b5973a9a11c7d73)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_9b5973a9a11c7d73)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_9b5973a9a11c7d73)]
    fn native_9b5973a9a11c7d73(input: support::Input) -> usize {
        let result = native_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_9b5973a9a11c7d73"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9b5973a9a11c7d73(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9B5973A9A11C7D73,
        GROUP_NAME,
        "count_rust_b_d_4_b_9b5973a9a11c7d73"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9b5973a9a11c7d73)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9b5973a9a11c7d73)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9b5973a9a11c7d73)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9b5973a9a11c7d73)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9b5973a9a11c7d73)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9b5973a9a11c7d73)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9b5973a9a11c7d73)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9b5973a9a11c7d73)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9b5973a9a11c7d73)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9b5973a9a11c7d73)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9b5973a9a11c7d73)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9b5973a9a11c7d73)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9b5973a9a11c7d73)]
    fn rust_9b5973a9a11c7d73(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9b5973a9a11c7d73"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9b5973a9a11c7d73(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9B5973A9A11C7D73,
        GROUP_NAME,
        "count_rust_b_d_4_b_9b5973a9a11c7d73"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9b5973a9a11c7d73)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9b5973a9a11c7d73)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9b5973a9a11c7d73)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9b5973a9a11c7d73)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9b5973a9a11c7d73)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9b5973a9a11c7d73)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9b5973a9a11c7d73)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9b5973a9a11c7d73)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9b5973a9a11c7d73)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9b5973a9a11c7d73)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9b5973a9a11c7d73)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9b5973a9a11c7d73)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9b5973a9a11c7d73)]
    fn reference_9b5973a9a11c7d73(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9b5973a9a11c7d73"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f2c0371ddd5cbc30(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F2C0371DDD5CBC30,
        GROUP_NAME,
        "count_dotnet_b_d_4_s_f2c0371ddd5cbc30"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f2c0371ddd5cbc30)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f2c0371ddd5cbc30)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f2c0371ddd5cbc30)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f2c0371ddd5cbc30)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f2c0371ddd5cbc30)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f2c0371ddd5cbc30)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f2c0371ddd5cbc30)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f2c0371ddd5cbc30)]
    #[bench::space_run(args = (8usize), setup = setup_native_f2c0371ddd5cbc30)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f2c0371ddd5cbc30)]
    #[bench::alternating(args = (10usize), setup = setup_native_f2c0371ddd5cbc30)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f2c0371ddd5cbc30)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f2c0371ddd5cbc30)]
    fn native_f2c0371ddd5cbc30(input: support::Input) -> usize {
        let result = native_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f2c0371ddd5cbc30"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f2c0371ddd5cbc30(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F2C0371DDD5CBC30,
        GROUP_NAME,
        "count_rust_b_d_4_s_f2c0371ddd5cbc30"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f2c0371ddd5cbc30)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f2c0371ddd5cbc30)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f2c0371ddd5cbc30)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f2c0371ddd5cbc30)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f2c0371ddd5cbc30)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f2c0371ddd5cbc30)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f2c0371ddd5cbc30)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f2c0371ddd5cbc30)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f2c0371ddd5cbc30)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f2c0371ddd5cbc30)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f2c0371ddd5cbc30)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f2c0371ddd5cbc30)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f2c0371ddd5cbc30)]
    fn rust_f2c0371ddd5cbc30(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f2c0371ddd5cbc30"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f2c0371ddd5cbc30(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F2C0371DDD5CBC30,
        GROUP_NAME,
        "count_rust_b_d_4_s_f2c0371ddd5cbc30"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f2c0371ddd5cbc30)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f2c0371ddd5cbc30)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f2c0371ddd5cbc30)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f2c0371ddd5cbc30)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f2c0371ddd5cbc30)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f2c0371ddd5cbc30)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f2c0371ddd5cbc30)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f2c0371ddd5cbc30)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f2c0371ddd5cbc30)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f2c0371ddd5cbc30)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f2c0371ddd5cbc30)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f2c0371ddd5cbc30)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f2c0371ddd5cbc30)]
    fn reference_f2c0371ddd5cbc30(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f2c0371ddd5cbc30"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e0f8cfe262480b10(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E0F8CFE262480B10,
        GROUP_NAME,
        "count_dotnet_b_d_3_d_e0f8cfe262480b10"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e0f8cfe262480b10)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e0f8cfe262480b10)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e0f8cfe262480b10)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e0f8cfe262480b10)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e0f8cfe262480b10)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e0f8cfe262480b10)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e0f8cfe262480b10)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e0f8cfe262480b10)]
    #[bench::space_run(args = (8usize), setup = setup_native_e0f8cfe262480b10)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e0f8cfe262480b10)]
    #[bench::alternating(args = (10usize), setup = setup_native_e0f8cfe262480b10)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e0f8cfe262480b10)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e0f8cfe262480b10)]
    fn native_e0f8cfe262480b10(input: support::Input) -> usize {
        let result = native_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e0f8cfe262480b10"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e0f8cfe262480b10(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E0F8CFE262480B10,
        GROUP_NAME,
        "count_rust_b_d_3_d_e0f8cfe262480b10"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e0f8cfe262480b10)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e0f8cfe262480b10)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e0f8cfe262480b10)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e0f8cfe262480b10)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e0f8cfe262480b10)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e0f8cfe262480b10)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e0f8cfe262480b10)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e0f8cfe262480b10)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e0f8cfe262480b10)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e0f8cfe262480b10)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e0f8cfe262480b10)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e0f8cfe262480b10)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e0f8cfe262480b10)]
    fn rust_e0f8cfe262480b10(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e0f8cfe262480b10"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e0f8cfe262480b10(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E0F8CFE262480B10,
        GROUP_NAME,
        "count_rust_b_d_3_d_e0f8cfe262480b10"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e0f8cfe262480b10)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e0f8cfe262480b10)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e0f8cfe262480b10)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e0f8cfe262480b10)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e0f8cfe262480b10)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e0f8cfe262480b10)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e0f8cfe262480b10)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e0f8cfe262480b10)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e0f8cfe262480b10)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e0f8cfe262480b10)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e0f8cfe262480b10)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e0f8cfe262480b10)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e0f8cfe262480b10)]
    fn reference_e0f8cfe262480b10(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e0f8cfe262480b10"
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
                criterion::BenchmarkId::new(NATIVE_F9A4BE19BD70CBC1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f9a4be19bd70cbc1(regime);
                    bencher.iter(|| native_f9a4be19bd70cbc1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F9A4BE19BD70CBC1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f9a4be19bd70cbc1(regime);
                    bencher.iter(|| rust_f9a4be19bd70cbc1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F9A4BE19BD70CBC1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f9a4be19bd70cbc1(regime);
                    bencher.iter(|| reference_f9a4be19bd70cbc1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_637DA229AD8BD325.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_637da229ad8bd325(regime);
                    bencher.iter(|| native_637da229ad8bd325(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_637DA229AD8BD325.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_637da229ad8bd325(regime);
                    bencher.iter(|| rust_637da229ad8bd325(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_637DA229AD8BD325.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_637da229ad8bd325(regime);
                    bencher.iter(|| reference_637da229ad8bd325(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_804FA41D0ADC72F8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_804fa41d0adc72f8(regime);
                    bencher.iter(|| native_804fa41d0adc72f8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_804FA41D0ADC72F8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_804fa41d0adc72f8(regime);
                    bencher.iter(|| rust_804fa41d0adc72f8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_804FA41D0ADC72F8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_804fa41d0adc72f8(regime);
                    bencher.iter(|| reference_804fa41d0adc72f8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3E2251BFD2403269.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3e2251bfd2403269(regime);
                    bencher.iter(|| rust_3e2251bfd2403269(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3E2251BFD2403269.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3e2251bfd2403269(regime);
                    bencher.iter(|| reference_3e2251bfd2403269(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_963DFB8C4BD1EAEB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_963dfb8c4bd1eaeb(regime);
                    bencher.iter(|| native_963dfb8c4bd1eaeb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_963DFB8C4BD1EAEB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_963dfb8c4bd1eaeb(regime);
                    bencher.iter(|| rust_963dfb8c4bd1eaeb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_963DFB8C4BD1EAEB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_963dfb8c4bd1eaeb(regime);
                    bencher.iter(|| reference_963dfb8c4bd1eaeb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_824484E89B0101AB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_824484e89b0101ab(regime);
                    bencher.iter(|| rust_824484e89b0101ab(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_824484E89B0101AB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_824484e89b0101ab(regime);
                    bencher.iter(|| reference_824484e89b0101ab(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_EDD8A9737D485ED6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_edd8a9737d485ed6(regime);
                    bencher.iter(|| native_edd8a9737d485ed6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_EDD8A9737D485ED6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_edd8a9737d485ed6(regime);
                    bencher.iter(|| rust_edd8a9737d485ed6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_EDD8A9737D485ED6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_edd8a9737d485ed6(regime);
                    bencher.iter(|| reference_edd8a9737d485ed6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_1B1D65C0F072D8CC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_1b1d65c0f072d8cc(regime);
                    bencher.iter(|| native_1b1d65c0f072d8cc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1B1D65C0F072D8CC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1b1d65c0f072d8cc(regime);
                    bencher.iter(|| rust_1b1d65c0f072d8cc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1B1D65C0F072D8CC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1b1d65c0f072d8cc(regime);
                    bencher.iter(|| reference_1b1d65c0f072d8cc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7D59C91A6D81DA08.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7d59c91a6d81da08(regime);
                    bencher.iter(|| rust_7d59c91a6d81da08(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7D59C91A6D81DA08.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7d59c91a6d81da08(regime);
                    bencher.iter(|| reference_7d59c91a6d81da08(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C0935F50D481EB37.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c0935f50d481eb37(regime);
                    bencher.iter(|| rust_c0935f50d481eb37(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C0935F50D481EB37.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c0935f50d481eb37(regime);
                    bencher.iter(|| reference_c0935f50d481eb37(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_EBF1F16909D9043E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ebf1f16909d9043e(regime);
                    bencher.iter(|| native_ebf1f16909d9043e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_EBF1F16909D9043E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ebf1f16909d9043e(regime);
                    bencher.iter(|| rust_ebf1f16909d9043e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_EBF1F16909D9043E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ebf1f16909d9043e(regime);
                    bencher.iter(|| reference_ebf1f16909d9043e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D856F5BE060548E9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d856f5be060548e9(regime);
                    bencher.iter(|| rust_d856f5be060548e9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D856F5BE060548E9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d856f5be060548e9(regime);
                    bencher.iter(|| reference_d856f5be060548e9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_832A6295BAD3588F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_832a6295bad3588f(regime);
                    bencher.iter(|| native_832a6295bad3588f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_832A6295BAD3588F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_832a6295bad3588f(regime);
                    bencher.iter(|| rust_832a6295bad3588f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_832A6295BAD3588F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_832a6295bad3588f(regime);
                    bencher.iter(|| reference_832a6295bad3588f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3EC3170664035414.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3ec3170664035414(regime);
                    bencher.iter(|| rust_3ec3170664035414(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3EC3170664035414.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3ec3170664035414(regime);
                    bencher.iter(|| reference_3ec3170664035414(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_095A027F93683486.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_095a027f93683486(regime);
                    bencher.iter(|| native_095a027f93683486(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_095A027F93683486.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_095a027f93683486(regime);
                    bencher.iter(|| rust_095a027f93683486(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_095A027F93683486.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_095a027f93683486(regime);
                    bencher.iter(|| reference_095a027f93683486(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E87C960231D3E8EE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e87c960231d3e8ee(regime);
                    bencher.iter(|| rust_e87c960231d3e8ee(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E87C960231D3E8EE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e87c960231d3e8ee(regime);
                    bencher.iter(|| reference_e87c960231d3e8ee(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_21F2CCE46751CBA9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_21f2cce46751cba9(regime);
                    bencher.iter(|| native_21f2cce46751cba9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_21F2CCE46751CBA9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_21f2cce46751cba9(regime);
                    bencher.iter(|| rust_21f2cce46751cba9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_21F2CCE46751CBA9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_21f2cce46751cba9(regime);
                    bencher.iter(|| reference_21f2cce46751cba9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_9CD4599F53926677.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_9cd4599f53926677(regime);
                    bencher.iter(|| native_9cd4599f53926677(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9CD4599F53926677.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9cd4599f53926677(regime);
                    bencher.iter(|| rust_9cd4599f53926677(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9CD4599F53926677.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9cd4599f53926677(regime);
                    bencher.iter(|| reference_9cd4599f53926677(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_2C311C02BF2CBF6C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_2c311c02bf2cbf6c(regime);
                    bencher.iter(|| native_2c311c02bf2cbf6c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2C311C02BF2CBF6C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2c311c02bf2cbf6c(regime);
                    bencher.iter(|| rust_2c311c02bf2cbf6c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2C311C02BF2CBF6C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2c311c02bf2cbf6c(regime);
                    bencher.iter(|| reference_2c311c02bf2cbf6c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_8BDA5C47417B84F9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_8bda5c47417b84f9(regime);
                    bencher.iter(|| native_8bda5c47417b84f9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8BDA5C47417B84F9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8bda5c47417b84f9(regime);
                    bencher.iter(|| rust_8bda5c47417b84f9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8BDA5C47417B84F9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8bda5c47417b84f9(regime);
                    bencher.iter(|| reference_8bda5c47417b84f9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8C0249D6BB58DBE8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8c0249d6bb58dbe8(regime);
                    bencher.iter(|| rust_8c0249d6bb58dbe8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8C0249D6BB58DBE8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8c0249d6bb58dbe8(regime);
                    bencher.iter(|| reference_8c0249d6bb58dbe8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_58F73F251B126D38.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_58f73f251b126d38(regime);
                    bencher.iter(|| native_58f73f251b126d38(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_58F73F251B126D38.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_58f73f251b126d38(regime);
                    bencher.iter(|| rust_58f73f251b126d38(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_58F73F251B126D38.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_58f73f251b126d38(regime);
                    bencher.iter(|| reference_58f73f251b126d38(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B5E418D8F5AA4CCC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b5e418d8f5aa4ccc(regime);
                    bencher.iter(|| native_b5e418d8f5aa4ccc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B5E418D8F5AA4CCC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b5e418d8f5aa4ccc(regime);
                    bencher.iter(|| rust_b5e418d8f5aa4ccc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B5E418D8F5AA4CCC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b5e418d8f5aa4ccc(regime);
                    bencher.iter(|| reference_b5e418d8f5aa4ccc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_202919E987ED51B9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_202919e987ed51b9(regime);
                    bencher.iter(|| native_202919e987ed51b9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_202919E987ED51B9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_202919e987ed51b9(regime);
                    bencher.iter(|| rust_202919e987ed51b9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_202919E987ED51B9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_202919e987ed51b9(regime);
                    bencher.iter(|| reference_202919e987ed51b9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_BA4D7E9DEE3C9E8C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ba4d7e9dee3c9e8c(regime);
                    bencher.iter(|| native_ba4d7e9dee3c9e8c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BA4D7E9DEE3C9E8C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ba4d7e9dee3c9e8c(regime);
                    bencher.iter(|| rust_ba4d7e9dee3c9e8c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BA4D7E9DEE3C9E8C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ba4d7e9dee3c9e8c(regime);
                    bencher.iter(|| reference_ba4d7e9dee3c9e8c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F9430DA6C01515E5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f9430da6c01515e5(regime);
                    bencher.iter(|| native_f9430da6c01515e5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F9430DA6C01515E5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f9430da6c01515e5(regime);
                    bencher.iter(|| rust_f9430da6c01515e5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F9430DA6C01515E5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f9430da6c01515e5(regime);
                    bencher.iter(|| reference_f9430da6c01515e5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D5EFE34187BA4D05.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d5efe34187ba4d05(regime);
                    bencher.iter(|| native_d5efe34187ba4d05(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D5EFE34187BA4D05.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d5efe34187ba4d05(regime);
                    bencher.iter(|| rust_d5efe34187ba4d05(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D5EFE34187BA4D05.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d5efe34187ba4d05(regime);
                    bencher.iter(|| reference_d5efe34187ba4d05(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_DADE2F72CEE9935B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_dade2f72cee9935b(regime);
                    bencher.iter(|| native_dade2f72cee9935b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DADE2F72CEE9935B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_dade2f72cee9935b(regime);
                    bencher.iter(|| rust_dade2f72cee9935b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DADE2F72CEE9935B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_dade2f72cee9935b(regime);
                    bencher.iter(|| reference_dade2f72cee9935b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_57058D78A3BBF34C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_57058d78a3bbf34c(regime);
                    bencher.iter(|| native_57058d78a3bbf34c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_57058D78A3BBF34C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_57058d78a3bbf34c(regime);
                    bencher.iter(|| rust_57058d78a3bbf34c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_57058D78A3BBF34C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_57058d78a3bbf34c(regime);
                    bencher.iter(|| reference_57058d78a3bbf34c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_9B5973A9A11C7D73.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_9b5973a9a11c7d73(regime);
                    bencher.iter(|| native_9b5973a9a11c7d73(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9B5973A9A11C7D73.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9b5973a9a11c7d73(regime);
                    bencher.iter(|| rust_9b5973a9a11c7d73(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9B5973A9A11C7D73.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9b5973a9a11c7d73(regime);
                    bencher.iter(|| reference_9b5973a9a11c7d73(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F2C0371DDD5CBC30.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f2c0371ddd5cbc30(regime);
                    bencher.iter(|| native_f2c0371ddd5cbc30(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F2C0371DDD5CBC30.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f2c0371ddd5cbc30(regime);
                    bencher.iter(|| rust_f2c0371ddd5cbc30(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F2C0371DDD5CBC30.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f2c0371ddd5cbc30(regime);
                    bencher.iter(|| reference_f2c0371ddd5cbc30(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E0F8CFE262480B10.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e0f8cfe262480b10(regime);
                    bencher.iter(|| native_e0f8cfe262480b10(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E0F8CFE262480B10.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e0f8cfe262480b10(regime);
                    bencher.iter(|| rust_e0f8cfe262480b10(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E0F8CFE262480B10.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e0f8cfe262480b10(regime);
                    bencher.iter(|| reference_e0f8cfe262480b10(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_F9A4BE19BD70CBC1 , RUST_F9A4BE19BD70CBC1 , REFERENCE_F9A4BE19BD70CBC1 , NATIVE_637DA229AD8BD325 , RUST_637DA229AD8BD325 , REFERENCE_637DA229AD8BD325 , NATIVE_804FA41D0ADC72F8 , RUST_804FA41D0ADC72F8 , REFERENCE_804FA41D0ADC72F8 , RUST_3E2251BFD2403269 , REFERENCE_3E2251BFD2403269 , NATIVE_963DFB8C4BD1EAEB , RUST_963DFB8C4BD1EAEB , REFERENCE_963DFB8C4BD1EAEB , RUST_824484E89B0101AB , REFERENCE_824484E89B0101AB , NATIVE_EDD8A9737D485ED6 , RUST_EDD8A9737D485ED6 , REFERENCE_EDD8A9737D485ED6 , NATIVE_1B1D65C0F072D8CC , RUST_1B1D65C0F072D8CC , REFERENCE_1B1D65C0F072D8CC , RUST_7D59C91A6D81DA08 , REFERENCE_7D59C91A6D81DA08 , RUST_C0935F50D481EB37 , REFERENCE_C0935F50D481EB37 , NATIVE_EBF1F16909D9043E , RUST_EBF1F16909D9043E , REFERENCE_EBF1F16909D9043E , RUST_D856F5BE060548E9 , REFERENCE_D856F5BE060548E9 , NATIVE_832A6295BAD3588F , RUST_832A6295BAD3588F , REFERENCE_832A6295BAD3588F , RUST_3EC3170664035414 , REFERENCE_3EC3170664035414 , NATIVE_095A027F93683486 , RUST_095A027F93683486 , REFERENCE_095A027F93683486 , RUST_E87C960231D3E8EE , REFERENCE_E87C960231D3E8EE , NATIVE_21F2CCE46751CBA9 , RUST_21F2CCE46751CBA9 , REFERENCE_21F2CCE46751CBA9 , NATIVE_9CD4599F53926677 , RUST_9CD4599F53926677 , REFERENCE_9CD4599F53926677 , NATIVE_2C311C02BF2CBF6C , RUST_2C311C02BF2CBF6C , REFERENCE_2C311C02BF2CBF6C , NATIVE_8BDA5C47417B84F9 , RUST_8BDA5C47417B84F9 , REFERENCE_8BDA5C47417B84F9 , RUST_8C0249D6BB58DBE8 , REFERENCE_8C0249D6BB58DBE8 , NATIVE_58F73F251B126D38 , RUST_58F73F251B126D38 , REFERENCE_58F73F251B126D38 , NATIVE_B5E418D8F5AA4CCC , RUST_B5E418D8F5AA4CCC , REFERENCE_B5E418D8F5AA4CCC , NATIVE_202919E987ED51B9 , RUST_202919E987ED51B9 , REFERENCE_202919E987ED51B9 , NATIVE_BA4D7E9DEE3C9E8C , RUST_BA4D7E9DEE3C9E8C , REFERENCE_BA4D7E9DEE3C9E8C , NATIVE_F9430DA6C01515E5 , RUST_F9430DA6C01515E5 , REFERENCE_F9430DA6C01515E5 , NATIVE_D5EFE34187BA4D05 , RUST_D5EFE34187BA4D05 , REFERENCE_D5EFE34187BA4D05 , NATIVE_DADE2F72CEE9935B , RUST_DADE2F72CEE9935B , REFERENCE_DADE2F72CEE9935B , NATIVE_57058D78A3BBF34C , RUST_57058D78A3BBF34C , REFERENCE_57058D78A3BBF34C , NATIVE_9B5973A9A11C7D73 , RUST_9B5973A9A11C7D73 , REFERENCE_9B5973A9A11C7D73 , NATIVE_F2C0371DDD5CBC30 , RUST_F2C0371DDD5CBC30 , REFERENCE_F2C0371DDD5CBC30 , NATIVE_E0F8CFE262480B10 , RUST_E0F8CFE262480B10 , REFERENCE_E0F8CFE262480B10] , } , } ,);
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
