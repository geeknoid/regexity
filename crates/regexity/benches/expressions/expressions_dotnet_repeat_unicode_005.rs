//! Count workloads for related dotnet expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_dotnet_repeat_unicode_005";
regexity::regex!(Native0, "MSBuild_NodeShutdown_\\d+\\.txt", dialect = DotNet);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "MSBuild_NodeShutdown_\\d+\\.txt", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(Native1, "\\%[^\\%]+\\%", dialect = DotNet);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "\\%[^\\%]+\\%", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(Native2, ",\\r\\n\\s+}", dialect = DotNet);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, ",\\r\\n\\s+}", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(Native3, "\\[[^\\[\\]]+\\]", dialect = DotNet);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Rust3, "\\[[^\\[\\]]+\\]", dialect = Rust);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(
    Native4,
    "Volume\\s+path:\\s*([A-Z]:)\\\\?\\s",
    dialect = DotNet
);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Rust4, "Volume\\s+path:\\s*([A-Z]:)\\\\?\\s", dialect = Rust);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(
    Native5,
    "<script\\s+type=\"importmap\"\\s*>\\s*</script>",
    dialect = DotNet
);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(
    Rust5,
    "<script\\s+type=\"importmap\"\\s*>\\s*</script>",
    dialect = Rust
);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(
    Native6,
    "(?:animebytes)\\.[a-z]{2,3}/torrent/[0-9]+/download/(?<secret>[^&=]+?)[\"]",
    dialect = DotNet
);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(
    Rust6,
    "(?:animebytes)\\.[a-z]{2,3}/torrent/[0-9]+/download/(?<secret>[^&=]+?)[\"]",
    dialect = Rust
);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(Native7, "\\\\\\d{3}", dialect = DotNet);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Rust7, "\\\\\\d{3}", dialect = Rust);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(Native8, "\\(\\d{4}\\)", dialect = DotNet);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Rust8, "\\(\\d{4}\\)", dialect = Rust);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(Native9, "\\(.*?\\)", dialect = DotNet);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Rust9, "\\(.*?\\)", dialect = Rust);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(
    Native10,
    "time=\\s*(\\d+:\\d+:\\d+\\.\\d+)\\s*bitrate=",
    dialect = DotNet
);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(
    Rust10,
    "time=\\s*(\\d+:\\d+:\\d+\\.\\d+)\\s*bitrate=",
    dialect = Rust
);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(
    Native11,
    "Duration:\\s*(\\d+:\\d+:\\d+\\.\\d+),\\s*start:",
    dialect = DotNet
);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(
    Rust11,
    "Duration:\\s*(\\d+:\\d+:\\d+\\.\\d+),\\s*start:",
    dialect = Rust
);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(Native12, "Cap\\.\\s*([\\d_]+)", dialect = DotNet);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Rust12, "Cap\\.\\s*([\\d_]+)", dialect = Rust);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(
    Native13,
    "Node shutting down with reason BuildComplete and exception:\\s*",
    dialect = DotNet
);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(
    Rust13,
    "Node shutting down with reason BuildComplete and exception:\\s*",
    dialect = Rust
);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(Native14, "api-version=[^&]*", dialect = DotNet);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(Rust14, "api-version=[^&]*", dialect = Rust);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(Native15, "KitsRoot\\d*", dialect = DotNet);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Rust15, "KitsRoot\\d*", dialect = Rust);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(
    Native16,
    "converting[^\n]* method ([^\n]+)\n",
    dialect = DotNet
);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(Rust16, "converting[^\n]* method ([^\n]+)\n", dialect = Rust);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(Native17, "OPENSSLDIR:\\s*\"([^\"]+)\"", dialect = DotNet);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(Rust17, "OPENSSLDIR:\\s*\"([^\"]+)\"", dialect = Rust);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(Native18, "(?ms)```\\s*yaml(.*?)```", dialect = DotNet);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(Rust18, "(?ms)```\\s*yaml(.*?)```", dialect = Rust);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(Native19, "Id=\"[^\"]*\"", dialect = DotNet);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(Rust19, "Id=\"[^\"]*\"", dialect = Rust);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(
    Native20,
    "# <Populate start>[\\s\\S\\n\\r]*# <Populate end>",
    dialect = DotNet
);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(
    Rust20,
    "# <Populate start>[\\s\\S\\n\\r]*# <Populate end>",
    dialect = Rust
);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(Native21, "portable[\\d\\.]*-", dialect = DotNet);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(Rust21, "portable[\\d\\.]*-", dialect = Rust);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(
    Native22,
    "\\%IF_WINDOWS\\%.*\\%END_IF_WINDOWS\\%",
    dialect = DotNet
);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(
    Rust22,
    "\\%IF_WINDOWS\\%.*\\%END_IF_WINDOWS\\%",
    dialect = Rust
);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(Native23, "ln\\s*\\(", dialect = DotNet);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(Rust23, "ln\\s*\\(", dialect = Rust);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(
    Native24,
    "Authorization:\\s*Bearer\\s+\\S+",
    dialect = DotNet
);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(Rust24, "Authorization:\\s*Bearer\\s+\\S+", dialect = Rust);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(
    Native25,
    "<!--\\s*TOC start.*?-->\\s*(?<toc>[\\s\\S]*?)\\s*<!--\\s*TOC end\\s*-->",
    dialect = DotNet
);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(
    Rust25,
    "<!--\\s*TOC start.*?-->\\s*(?<toc>[\\s\\S]*?)\\s*<!--\\s*TOC end\\s*-->",
    dialect = Rust
);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(Native26, "\\(\\s*\\/\\s*", dialect = DotNet);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(Rust26, "\\(\\s*\\/\\s*", dialect = Rust);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(Native27, "xmlns=\"[^\"]*\"\\s*", dialect = DotNet);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(Rust27, "xmlns=\"[^\"]*\"\\s*", dialect = Rust);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(
    Native28,
    "<p>\\s*<strong>Full Changelog</strong>\\s*:",
    dialect = DotNet
);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(
    Rust28,
    "<p>\\s*<strong>Full Changelog</strong>\\s*:",
    dialect = Rust
);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(
    Native29,
    "/\\*!\\s*bundlerFriendlyImports\\s*\\*/",
    dialect = DotNet
);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(
    Rust29,
    "/\\*!\\s*bundlerFriendlyImports\\s*\\*/",
    dialect = Rust
);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(
    Native30,
    "password[:][ ]*[\"]([^\"]*)[\"]",
    dialect = DotNet
);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(Rust30, "password[:][ ]*[\"]([^\"]*)[\"]", dialect = Rust);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(
    Native31,
    "username[:][ ]*[\"]([^\"]*)[\"]",
    dialect = DotNet
);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(Rust31, "username[:][ ]*[\"]([^\"]*)[\"]", dialect = Rust);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 4959usize,
        id: "36c334d04778ef3a",
        pattern: "MSBuild_NodeShutdown_\\d+\\.txt",
        engine: ".NET Regex",
        url: "https://github.com/dotnet/msbuild/blob/b75ae9ed59e4e35f38950070c886d20019fe7afd/src/UnitTests.Shared/TestEnvironment.cs",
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
        index: 6360usize,
        id: "57dec64bae5e3cfb",
        pattern: "\\%[^\\%]+\\%",
        engine: ".NET Regex",
        url: "https://github.com/duplicati/duplicati/blob/19b7cbe239ab1e054d6701b63d6da318bc4f9c36/Duplicati/Library/Modules/Builtin/ReportHelper.cs",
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
        index: 3278usize,
        id: "841f2989699ac426",
        pattern: ",\\r\\n\\s+}",
        engine: ".NET Regex",
        url: "https://github.com/Azure/azure-sdk-for-net/blob/7e3ea53d6440b00c236e568a6398be0ecbd9b932/common/ManagementTestShared/Redesign/ResponseNullFilterPolicy.cs",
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
        index: 7405usize,
        id: "9e5f353143b03d00",
        pattern: "\\[[^\\[\\]]+\\]",
        engine: ".NET Regex",
        url: "https://github.com/dotnet/msbuild/blob/b75ae9ed59e4e35f38950070c886d20019fe7afd/src/Tasks/XamlTaskFactory/CommandLineGenerator.cs",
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
        index: 5235usize,
        id: "044e3f105da5d2e4",
        pattern: "Volume\\s+path:\\s*([A-Z]:)\\\\?\\s",
        engine: ".NET Regex",
        url: "https://github.com/duplicati/duplicati/blob/19b7cbe239ab1e054d6701b63d6da318bc4f9c36/Duplicati/Library/WindowsModules/WmicShadowCopyManager.cs",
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
        index: 4456usize,
        id: "4dbfb6718a60010e",
        pattern: "<script\\s+type=\"importmap\"\\s*>\\s*</script>",
        engine: ".NET Regex",
        url: "https://github.com/dotnet/sdk/blob/dc0c776d17d3d00a98381d32c2ed3b7f8c749823/src/StaticWebAssetsSdk/Tasks/OverrideHtmlAssetPlaceholders.cs",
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
        index: 1081usize,
        id: "100a669938598dbd",
        pattern: "(?:animebytes)\\.[a-z]{2,3}/torrent/[0-9]+/download/(?<secret>[^&=]+?)[\"]",
        engine: ".NET Regex",
        url: "https://github.com/Jackett/Jackett/blob/6fe4926bc50d78b2f09ec4c1b2d6436f82cb65a9/src/Jackett.Common/Utils/Logging/CleanseLogMessage.cs",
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
        index: 7536usize,
        id: "0128c16ad053e19a",
        pattern: "\\\\\\d{3}",
        engine: ".NET Regex",
        url: "https://github.com/Sonarr/Sonarr/blob/022f69e14bc333588bc775b9cab98f5e8f12df0c/src/NzbDrone.Mono/Disk/ProcMountProvider.cs",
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
        index: 6532usize,
        id: "a42213d73b715382",
        pattern: "\\(\\d{4}\\)",
        engine: ".NET Regex",
        url: "https://github.com/Jackett/Jackett/blob/6fe4926bc50d78b2f09ec4c1b2d6436f82cb65a9/src/Jackett.Common/Indexers/Definitions/Anilibria.cs",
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
        index: 6414usize,
        id: "764b4be0af924845",
        pattern: "\\(.*?\\)",
        engine: ".NET Regex",
        url: "https://github.com/Sonarr/Sonarr/blob/022f69e14bc333588bc775b9cab98f5e8f12df0c/src/NzbDrone.Core/Datastore/Migration/000_database_engine_version_check.cs",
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
        index: 13809usize,
        id: "ca493d0f29b3c910",
        pattern: "time=\\s*(\\d+:\\d+:\\d+\\.\\d+)\\s*bitrate=",
        engine: ".NET Regex",
        url: "https://github.com/ShareX/ShareX/blob/20048db1370f59cf26d6aa86fa7bee4ee8ec49aa/ShareX.HelpersLib/Media/FFmpegCLIManager.cs",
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
        index: 4812usize,
        id: "2f5c01989a292f2e",
        pattern: "Duration:\\s*(\\d+:\\d+:\\d+\\.\\d+),\\s*start:",
        engine: ".NET Regex",
        url: "https://github.com/ShareX/ShareX/blob/20048db1370f59cf26d6aa86fa7bee4ee8ec49aa/ShareX.HelpersLib/Media/FFmpegCLIManager.cs",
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
        index: 4762usize,
        id: "166655c33e1c778f",
        pattern: "Cap\\.\\s*([\\d_]+)",
        engine: ".NET Regex",
        url: "https://github.com/Jackett/Jackett/blob/6fe4926bc50d78b2f09ec4c1b2d6436f82cb65a9/src/Jackett.Common/Indexers/Definitions/Wolfmax4K.cs",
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
        index: 5022usize,
        id: "1218a197b79a1f7f",
        pattern: "Node shutting down with reason BuildComplete and exception:\\s*",
        engine: ".NET Regex",
        url: "https://github.com/dotnet/msbuild/blob/b75ae9ed59e4e35f38950070c886d20019fe7afd/src/UnitTests.Shared/TestEnvironment.cs",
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
        index: 13065usize,
        id: "5251a098289c4981",
        pattern: "api-version=[^&]*",
        engine: ".NET Regex",
        url: "https://github.com/microsoft/semantic-kernel/blob/b39d95a34435f4c1d55dd00c86120ce118d847e1/dotnet/src/InternalUtilities/azure/workflow/UriExtensions.cs",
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
        index: 4923usize,
        id: "62122866adfa1232",
        pattern: "KitsRoot\\d*",
        engine: ".NET Regex",
        url: "https://github.com/mono/mono/blob/0f53e9e151d92944cacab3e24ac359410c606df6/mcs/tools/mkbundle/mkbundle.cs",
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
        index: 13167usize,
        id: "6bfba1110695a9f3",
        pattern: "converting[^\n]* method ([^\n]+)\n",
        engine: ".NET Regex",
        url: "https://github.com/mono/mono/blob/0f53e9e151d92944cacab3e24ac359410c606df6/tools/crash-bisector/Program.cs",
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
        index: 5033usize,
        id: "d42b199c6873e7f9",
        pattern: "OPENSSLDIR:\\s*\"([^\"]+)\"",
        engine: ".NET Regex",
        url: "https://github.com/dotnet/aspnetcore/blob/d013315aeca63d9ade8a0e70f7d28b64582b6346/src/Shared/CertificateGeneration/UnixCertificateManager.cs",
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
        index: 1706usize,
        id: "ae61f8a5762edb95",
        pattern: "(?ms)```\\s*yaml(.*?)```",
        engine: ".NET Regex",
        url: "https://github.com/Azure/azure-powershell/blob/5545850085d33463c88c22c10b10d92aa20a320a/tools/AzDev/src/Models/Inventory/AutoRestProject.cs",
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
        index: 4910usize,
        id: "55a50d76e11710fb",
        pattern: "Id=\"[^\"]*\"",
        engine: ".NET Regex",
        url: "https://github.com/fsprojects/FAKE/blob/e8e1cae79e3573167d7421c622b51adc8c536004/src/legacy/FakeLib/WiXHelper.fs",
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
        index: 291usize,
        id: "98b85239b6a6c5dc",
        pattern: "# <Populate start>[\\s\\S\\n\\r]*# <Populate end>",
        engine: ".NET Regex",
        url: "https://github.com/microsoft/PowerToys/blob/885459a2f4d63bc9548e3b015490c6e16876ad9a/src/modules/ShortcutGuide/ShortcutGuide.Ui/Helpers/PowerToysShortcutsPopulator.cs",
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
        index: 13653usize,
        id: "abd8093536927775",
        pattern: "portable[\\d\\.]*-",
        engine: ".NET Regex",
        url: "https://github.com/fsprojects/Paket/blob/21b88e5be90334b8cce3d364ca74965147fa6aff/src/Paket.Core/Versioning/PlatformMatching.fs",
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
        index: 6358usize,
        id: "de65bd0161976a9b",
        pattern: "\\%IF_WINDOWS\\%.*\\%END_IF_WINDOWS\\%",
        engine: ".NET Regex",
        url: "https://github.com/duplicati/duplicati/blob/19b7cbe239ab1e054d6701b63d6da318bc4f9c36/Duplicati/CommandLine/CLI/Help.cs",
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
        index: 13524usize,
        id: "eca121e216f63138",
        pattern: "ln\\s*\\(",
        engine: ".NET Regex",
        url: "https://github.com/microsoft/PowerToys/blob/885459a2f4d63bc9548e3b015490c6e16876ad9a/src/modules/cmdpal/ext/Microsoft.CmdPal.Ext.Calc/Helper/CalculateEngine.cs",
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
        index: 4649usize,
        id: "60c72023e7ec784c",
        pattern: "Authorization:\\s*Bearer\\s+\\S+",
        engine: ".NET Regex",
        url: "https://github.com/duplicati/duplicati/blob/19b7cbe239ab1e054d6701b63d6da318bc4f9c36/Duplicati/Library/Backend/OneDrive/Exceptions.cs",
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
        index: 4217usize,
        id: "f933c308968a5ee7",
        pattern: "<!--\\s*TOC start.*?-->\\s*(?<toc>[\\s\\S]*?)\\s*<!--\\s*TOC end\\s*-->",
        engine: ".NET Regex",
        url: "https://github.com/MudBlazor/MudBlazor/blob/e311c3edf9110b2c5391c1b68f25af1952b5b119/src/MudBlazor.Docs/Utilities/MarkdownToHtml.cs",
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
        index: 6537usize,
        id: "7a36e5770bf54854",
        pattern: "\\(\\s*\\/\\s*",
        engine: ".NET Regex",
        url: "https://github.com/Jackett/Jackett/blob/6fe4926bc50d78b2f09ec4c1b2d6436f82cb65a9/src/Jackett.Common/Indexers/Definitions/RuTracker.cs",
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
        index: 13925usize,
        id: "a2311f4fcb7a0beb",
        pattern: "xmlns=\"[^\"]*\"\\s*",
        engine: ".NET Regex",
        url: "https://github.com/dotnet/msbuild/blob/b75ae9ed59e4e35f38950070c886d20019fe7afd/src/Build/Utilities/Utilities.cs",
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
        index: 4437usize,
        id: "bd28a6aaf8e91827",
        pattern: "<p>\\s*<strong>Full Changelog</strong>\\s*:",
        engine: ".NET Regex",
        url: "https://github.com/MudBlazor/MudBlazor/blob/e311c3edf9110b2c5391c1b68f25af1952b5b119/src/MudBlazor.Docs/Utilities/MarkdownToHtml.cs",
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
        index: 3602usize,
        id: "ccccfa7a524bc409",
        pattern: "/\\*!\\s*bundlerFriendlyImports\\s*\\*/",
        engine: ".NET Regex",
        url: "https://github.com/dotnet/runtime/blob/cd254340926a9de135f596224d5d4daff12c2395/src/tasks/Microsoft.NET.Sdk.WebAssembly.Pack.Tasks/BootJsonBuilderHelper.cs",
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
        index: 13630usize,
        id: "0c8ac6a1f2762e67",
        pattern: "password[:][ ]*[\"]([^\"]*)[\"]",
        engine: ".NET Regex",
        url: "https://github.com/fsprojects/Paket/blob/21b88e5be90334b8cce3d364ca74965147fa6aff/src/Paket.Core/Versioning/PackageSources.fs",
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
        index: 13863usize,
        id: "49360784bc3aca96",
        pattern: "username[:][ ]*[\"]([^\"]*)[\"]",
        engine: ".NET Regex",
        url: "https://github.com/fsprojects/Paket/blob/21b88e5be90334b8cce3d364ca74965147fa6aff/src/Paket.Core/Versioning/PackageSources.fs",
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
    fn setup_rust_36c334d04778ef3a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_36C334D04778EF3A,
        GROUP_NAME,
        "count_rust_msbuild_nodeshutdown_d_txt_36c334d04778ef3a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_36c334d04778ef3a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_36c334d04778ef3a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_36c334d04778ef3a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_36c334d04778ef3a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_36c334d04778ef3a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_36c334d04778ef3a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_36c334d04778ef3a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_36c334d04778ef3a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_36c334d04778ef3a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_36c334d04778ef3a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_36c334d04778ef3a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_36c334d04778ef3a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_36c334d04778ef3a)]
    fn rust_36c334d04778ef3a(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_36c334d04778ef3a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_36c334d04778ef3a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_36C334D04778EF3A,
        GROUP_NAME,
        "count_rust_msbuild_nodeshutdown_d_txt_36c334d04778ef3a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_36c334d04778ef3a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_36c334d04778ef3a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_36c334d04778ef3a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_36c334d04778ef3a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_36c334d04778ef3a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_36c334d04778ef3a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_36c334d04778ef3a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_36c334d04778ef3a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_36c334d04778ef3a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_36c334d04778ef3a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_36c334d04778ef3a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_36c334d04778ef3a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_36c334d04778ef3a)]
    fn reference_36c334d04778ef3a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_36c334d04778ef3a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_57dec64bae5e3cfb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_57DEC64BAE5E3CFB,
        GROUP_NAME,
        "count_rust_pattern_57dec64bae5e3cfb"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_57dec64bae5e3cfb)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_57dec64bae5e3cfb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_57dec64bae5e3cfb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_57dec64bae5e3cfb)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_57dec64bae5e3cfb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_57dec64bae5e3cfb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_57dec64bae5e3cfb)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_57dec64bae5e3cfb)]
    #[bench::space_run(args = (8usize), setup = setup_rust_57dec64bae5e3cfb)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_57dec64bae5e3cfb)]
    #[bench::alternating(args = (10usize), setup = setup_rust_57dec64bae5e3cfb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_57dec64bae5e3cfb)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_57dec64bae5e3cfb)]
    fn rust_57dec64bae5e3cfb(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_57dec64bae5e3cfb"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_57dec64bae5e3cfb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_57DEC64BAE5E3CFB,
        GROUP_NAME,
        "count_rust_pattern_57dec64bae5e3cfb"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_57dec64bae5e3cfb)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_57dec64bae5e3cfb)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_57dec64bae5e3cfb)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_57dec64bae5e3cfb)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_57dec64bae5e3cfb)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_57dec64bae5e3cfb)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_57dec64bae5e3cfb)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_57dec64bae5e3cfb)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_57dec64bae5e3cfb)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_57dec64bae5e3cfb)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_57dec64bae5e3cfb)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_57dec64bae5e3cfb)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_57dec64bae5e3cfb)]
    fn reference_57dec64bae5e3cfb(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_57dec64bae5e3cfb"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_841f2989699ac426(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_841F2989699AC426, GROUP_NAME, "count_rust_r_n_s_841f2989699ac426")]
    #[bench::empty(args = (0usize), setup = setup_rust_841f2989699ac426)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_841f2989699ac426)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_841f2989699ac426)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_841f2989699ac426)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_841f2989699ac426)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_841f2989699ac426)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_841f2989699ac426)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_841f2989699ac426)]
    #[bench::space_run(args = (8usize), setup = setup_rust_841f2989699ac426)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_841f2989699ac426)]
    #[bench::alternating(args = (10usize), setup = setup_rust_841f2989699ac426)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_841f2989699ac426)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_841f2989699ac426)]
    fn rust_841f2989699ac426(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_841f2989699ac426"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_841f2989699ac426(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_841F2989699AC426,
        GROUP_NAME,
        "count_rust_r_n_s_841f2989699ac426"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_841f2989699ac426)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_841f2989699ac426)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_841f2989699ac426)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_841f2989699ac426)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_841f2989699ac426)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_841f2989699ac426)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_841f2989699ac426)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_841f2989699ac426)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_841f2989699ac426)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_841f2989699ac426)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_841f2989699ac426)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_841f2989699ac426)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_841f2989699ac426)]
    fn reference_841f2989699ac426(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_841f2989699ac426"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9e5f353143b03d00(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9E5F353143B03D00,
        GROUP_NAME,
        "count_rust_pattern_9e5f353143b03d00"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9e5f353143b03d00)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9e5f353143b03d00)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9e5f353143b03d00)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9e5f353143b03d00)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9e5f353143b03d00)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9e5f353143b03d00)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9e5f353143b03d00)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9e5f353143b03d00)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9e5f353143b03d00)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9e5f353143b03d00)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9e5f353143b03d00)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9e5f353143b03d00)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9e5f353143b03d00)]
    fn rust_9e5f353143b03d00(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9e5f353143b03d00"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9e5f353143b03d00(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9E5F353143B03D00,
        GROUP_NAME,
        "count_rust_pattern_9e5f353143b03d00"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9e5f353143b03d00)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9e5f353143b03d00)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9e5f353143b03d00)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9e5f353143b03d00)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9e5f353143b03d00)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9e5f353143b03d00)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9e5f353143b03d00)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9e5f353143b03d00)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9e5f353143b03d00)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9e5f353143b03d00)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9e5f353143b03d00)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9e5f353143b03d00)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9e5f353143b03d00)]
    fn reference_9e5f353143b03d00(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9e5f353143b03d00"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_044e3f105da5d2e4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_044E3F105DA5D2E4,
        GROUP_NAME,
        "count_rust_volume_s_path_s_044e3f105da5d2e4"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_044e3f105da5d2e4)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_044e3f105da5d2e4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_044e3f105da5d2e4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_044e3f105da5d2e4)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_044e3f105da5d2e4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_044e3f105da5d2e4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_044e3f105da5d2e4)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_044e3f105da5d2e4)]
    #[bench::space_run(args = (8usize), setup = setup_rust_044e3f105da5d2e4)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_044e3f105da5d2e4)]
    #[bench::alternating(args = (10usize), setup = setup_rust_044e3f105da5d2e4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_044e3f105da5d2e4)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_044e3f105da5d2e4)]
    fn rust_044e3f105da5d2e4(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_044e3f105da5d2e4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_044e3f105da5d2e4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_044E3F105DA5D2E4,
        GROUP_NAME,
        "count_rust_volume_s_path_s_044e3f105da5d2e4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_044e3f105da5d2e4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_044e3f105da5d2e4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_044e3f105da5d2e4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_044e3f105da5d2e4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_044e3f105da5d2e4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_044e3f105da5d2e4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_044e3f105da5d2e4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_044e3f105da5d2e4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_044e3f105da5d2e4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_044e3f105da5d2e4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_044e3f105da5d2e4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_044e3f105da5d2e4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_044e3f105da5d2e4)]
    fn reference_044e3f105da5d2e4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_044e3f105da5d2e4"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4dbfb6718a60010e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4DBFB6718A60010E,
        GROUP_NAME,
        "count_rust_script_s_type_importmap_4dbfb6718a60010e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4dbfb6718a60010e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4dbfb6718a60010e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4dbfb6718a60010e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4dbfb6718a60010e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4dbfb6718a60010e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4dbfb6718a60010e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4dbfb6718a60010e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4dbfb6718a60010e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4dbfb6718a60010e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4dbfb6718a60010e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4dbfb6718a60010e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4dbfb6718a60010e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4dbfb6718a60010e)]
    fn rust_4dbfb6718a60010e(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4dbfb6718a60010e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4dbfb6718a60010e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4DBFB6718A60010E,
        GROUP_NAME,
        "count_rust_script_s_type_importmap_4dbfb6718a60010e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4dbfb6718a60010e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4dbfb6718a60010e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4dbfb6718a60010e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4dbfb6718a60010e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4dbfb6718a60010e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4dbfb6718a60010e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4dbfb6718a60010e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4dbfb6718a60010e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4dbfb6718a60010e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4dbfb6718a60010e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4dbfb6718a60010e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4dbfb6718a60010e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4dbfb6718a60010e)]
    fn reference_4dbfb6718a60010e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4dbfb6718a60010e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_100a669938598dbd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_100A669938598DBD,
        GROUP_NAME,
        "count_rust_animebytes_a_z_2_100a669938598dbd"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_100a669938598dbd)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_100a669938598dbd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_100a669938598dbd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_100a669938598dbd)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_100a669938598dbd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_100a669938598dbd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_100a669938598dbd)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_100a669938598dbd)]
    #[bench::space_run(args = (8usize), setup = setup_rust_100a669938598dbd)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_100a669938598dbd)]
    #[bench::alternating(args = (10usize), setup = setup_rust_100a669938598dbd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_100a669938598dbd)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_100a669938598dbd)]
    fn rust_100a669938598dbd(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_100a669938598dbd"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_100a669938598dbd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_100A669938598DBD,
        GROUP_NAME,
        "count_rust_animebytes_a_z_2_100a669938598dbd"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_100a669938598dbd)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_100a669938598dbd)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_100a669938598dbd)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_100a669938598dbd)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_100a669938598dbd)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_100a669938598dbd)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_100a669938598dbd)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_100a669938598dbd)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_100a669938598dbd)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_100a669938598dbd)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_100a669938598dbd)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_100a669938598dbd)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_100a669938598dbd)]
    fn reference_100a669938598dbd(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_100a669938598dbd"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0128c16ad053e19a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_0128C16AD053E19A, GROUP_NAME, "count_rust_d_3_0128c16ad053e19a")]
    #[bench::empty(args = (0usize), setup = setup_rust_0128c16ad053e19a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0128c16ad053e19a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0128c16ad053e19a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0128c16ad053e19a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0128c16ad053e19a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0128c16ad053e19a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0128c16ad053e19a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0128c16ad053e19a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0128c16ad053e19a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0128c16ad053e19a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0128c16ad053e19a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0128c16ad053e19a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0128c16ad053e19a)]
    fn rust_0128c16ad053e19a(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0128c16ad053e19a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0128c16ad053e19a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0128C16AD053E19A,
        GROUP_NAME,
        "count_rust_d_3_0128c16ad053e19a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0128c16ad053e19a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0128c16ad053e19a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0128c16ad053e19a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0128c16ad053e19a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0128c16ad053e19a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0128c16ad053e19a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0128c16ad053e19a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0128c16ad053e19a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0128c16ad053e19a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0128c16ad053e19a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0128c16ad053e19a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0128c16ad053e19a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0128c16ad053e19a)]
    fn reference_0128c16ad053e19a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0128c16ad053e19a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a42213d73b715382(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_A42213D73B715382, GROUP_NAME, "count_rust_d_4_a42213d73b715382")]
    #[bench::empty(args = (0usize), setup = setup_rust_a42213d73b715382)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a42213d73b715382)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a42213d73b715382)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a42213d73b715382)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a42213d73b715382)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a42213d73b715382)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a42213d73b715382)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a42213d73b715382)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a42213d73b715382)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a42213d73b715382)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a42213d73b715382)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a42213d73b715382)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a42213d73b715382)]
    fn rust_a42213d73b715382(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a42213d73b715382"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a42213d73b715382(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A42213D73B715382,
        GROUP_NAME,
        "count_rust_d_4_a42213d73b715382"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a42213d73b715382)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a42213d73b715382)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a42213d73b715382)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a42213d73b715382)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a42213d73b715382)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a42213d73b715382)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a42213d73b715382)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a42213d73b715382)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a42213d73b715382)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a42213d73b715382)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a42213d73b715382)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a42213d73b715382)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a42213d73b715382)]
    fn reference_a42213d73b715382(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a42213d73b715382"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_764b4be0af924845(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_764B4BE0AF924845,
        GROUP_NAME,
        "count_rust_pattern_764b4be0af924845"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_764b4be0af924845)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_764b4be0af924845)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_764b4be0af924845)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_764b4be0af924845)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_764b4be0af924845)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_764b4be0af924845)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_764b4be0af924845)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_764b4be0af924845)]
    #[bench::space_run(args = (8usize), setup = setup_rust_764b4be0af924845)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_764b4be0af924845)]
    #[bench::alternating(args = (10usize), setup = setup_rust_764b4be0af924845)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_764b4be0af924845)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_764b4be0af924845)]
    fn rust_764b4be0af924845(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_764b4be0af924845"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_764b4be0af924845(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_764B4BE0AF924845,
        GROUP_NAME,
        "count_rust_pattern_764b4be0af924845"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_764b4be0af924845)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_764b4be0af924845)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_764b4be0af924845)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_764b4be0af924845)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_764b4be0af924845)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_764b4be0af924845)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_764b4be0af924845)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_764b4be0af924845)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_764b4be0af924845)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_764b4be0af924845)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_764b4be0af924845)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_764b4be0af924845)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_764b4be0af924845)]
    fn reference_764b4be0af924845(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_764b4be0af924845"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ca493d0f29b3c910(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_CA493D0F29B3C910,
        GROUP_NAME,
        "count_dotnet_time_s_d_d_ca493d0f29b3c910"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ca493d0f29b3c910)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ca493d0f29b3c910)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ca493d0f29b3c910)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ca493d0f29b3c910)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ca493d0f29b3c910)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ca493d0f29b3c910)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ca493d0f29b3c910)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ca493d0f29b3c910)]
    #[bench::space_run(args = (8usize), setup = setup_native_ca493d0f29b3c910)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ca493d0f29b3c910)]
    #[bench::alternating(args = (10usize), setup = setup_native_ca493d0f29b3c910)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ca493d0f29b3c910)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ca493d0f29b3c910)]
    fn native_ca493d0f29b3c910(input: support::Input) -> usize {
        let result = native_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ca493d0f29b3c910"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ca493d0f29b3c910(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_CA493D0F29B3C910,
        GROUP_NAME,
        "count_rust_time_s_d_d_ca493d0f29b3c910"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ca493d0f29b3c910)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ca493d0f29b3c910)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ca493d0f29b3c910)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ca493d0f29b3c910)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ca493d0f29b3c910)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ca493d0f29b3c910)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ca493d0f29b3c910)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ca493d0f29b3c910)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ca493d0f29b3c910)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ca493d0f29b3c910)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ca493d0f29b3c910)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ca493d0f29b3c910)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ca493d0f29b3c910)]
    fn rust_ca493d0f29b3c910(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ca493d0f29b3c910"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ca493d0f29b3c910(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CA493D0F29B3C910,
        GROUP_NAME,
        "count_rust_time_s_d_d_ca493d0f29b3c910"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ca493d0f29b3c910)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ca493d0f29b3c910)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ca493d0f29b3c910)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ca493d0f29b3c910)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ca493d0f29b3c910)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ca493d0f29b3c910)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ca493d0f29b3c910)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ca493d0f29b3c910)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ca493d0f29b3c910)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ca493d0f29b3c910)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ca493d0f29b3c910)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ca493d0f29b3c910)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ca493d0f29b3c910)]
    fn reference_ca493d0f29b3c910(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ca493d0f29b3c910"
        );
        std::hint::black_box(result)
    }
    fn setup_native_2f5c01989a292f2e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_2F5C01989A292F2E,
        GROUP_NAME,
        "count_dotnet_duration_s_d_d_2f5c01989a292f2e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_2f5c01989a292f2e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_2f5c01989a292f2e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_2f5c01989a292f2e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_2f5c01989a292f2e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_2f5c01989a292f2e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_2f5c01989a292f2e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_2f5c01989a292f2e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_2f5c01989a292f2e)]
    #[bench::space_run(args = (8usize), setup = setup_native_2f5c01989a292f2e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_2f5c01989a292f2e)]
    #[bench::alternating(args = (10usize), setup = setup_native_2f5c01989a292f2e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_2f5c01989a292f2e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_2f5c01989a292f2e)]
    fn native_2f5c01989a292f2e(input: support::Input) -> usize {
        let result = native_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_2f5c01989a292f2e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2f5c01989a292f2e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2F5C01989A292F2E,
        GROUP_NAME,
        "count_rust_duration_s_d_d_2f5c01989a292f2e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2f5c01989a292f2e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2f5c01989a292f2e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2f5c01989a292f2e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2f5c01989a292f2e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2f5c01989a292f2e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2f5c01989a292f2e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2f5c01989a292f2e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2f5c01989a292f2e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2f5c01989a292f2e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2f5c01989a292f2e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2f5c01989a292f2e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2f5c01989a292f2e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2f5c01989a292f2e)]
    fn rust_2f5c01989a292f2e(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2f5c01989a292f2e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2f5c01989a292f2e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2F5C01989A292F2E,
        GROUP_NAME,
        "count_rust_duration_s_d_d_2f5c01989a292f2e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2f5c01989a292f2e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2f5c01989a292f2e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2f5c01989a292f2e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2f5c01989a292f2e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2f5c01989a292f2e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2f5c01989a292f2e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2f5c01989a292f2e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2f5c01989a292f2e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2f5c01989a292f2e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2f5c01989a292f2e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2f5c01989a292f2e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2f5c01989a292f2e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2f5c01989a292f2e)]
    fn reference_2f5c01989a292f2e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2f5c01989a292f2e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_166655c33e1c778f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_166655C33E1C778F,
        GROUP_NAME,
        "count_dotnet_cap_s_d_166655c33e1c778f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_166655c33e1c778f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_166655c33e1c778f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_166655c33e1c778f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_166655c33e1c778f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_166655c33e1c778f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_166655c33e1c778f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_166655c33e1c778f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_166655c33e1c778f)]
    #[bench::space_run(args = (8usize), setup = setup_native_166655c33e1c778f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_166655c33e1c778f)]
    #[bench::alternating(args = (10usize), setup = setup_native_166655c33e1c778f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_166655c33e1c778f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_166655c33e1c778f)]
    fn native_166655c33e1c778f(input: support::Input) -> usize {
        let result = native_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_166655c33e1c778f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_166655c33e1c778f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_166655C33E1C778F,
        GROUP_NAME,
        "count_rust_cap_s_d_166655c33e1c778f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_166655c33e1c778f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_166655c33e1c778f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_166655c33e1c778f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_166655c33e1c778f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_166655c33e1c778f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_166655c33e1c778f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_166655c33e1c778f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_166655c33e1c778f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_166655c33e1c778f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_166655c33e1c778f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_166655c33e1c778f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_166655c33e1c778f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_166655c33e1c778f)]
    fn rust_166655c33e1c778f(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_166655c33e1c778f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_166655c33e1c778f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_166655C33E1C778F,
        GROUP_NAME,
        "count_rust_cap_s_d_166655c33e1c778f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_166655c33e1c778f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_166655c33e1c778f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_166655c33e1c778f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_166655c33e1c778f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_166655c33e1c778f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_166655c33e1c778f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_166655c33e1c778f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_166655c33e1c778f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_166655c33e1c778f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_166655c33e1c778f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_166655c33e1c778f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_166655c33e1c778f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_166655c33e1c778f)]
    fn reference_166655c33e1c778f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_166655c33e1c778f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1218a197b79a1f7f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1218A197B79A1F7F,
        GROUP_NAME,
        "count_rust_node_shutting_down_with_1218a197b79a1f7f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1218a197b79a1f7f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1218a197b79a1f7f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1218a197b79a1f7f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1218a197b79a1f7f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1218a197b79a1f7f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1218a197b79a1f7f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1218a197b79a1f7f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1218a197b79a1f7f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1218a197b79a1f7f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1218a197b79a1f7f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1218a197b79a1f7f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1218a197b79a1f7f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1218a197b79a1f7f)]
    fn rust_1218a197b79a1f7f(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1218a197b79a1f7f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1218a197b79a1f7f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1218A197B79A1F7F,
        GROUP_NAME,
        "count_rust_node_shutting_down_with_1218a197b79a1f7f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1218a197b79a1f7f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1218a197b79a1f7f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1218a197b79a1f7f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1218a197b79a1f7f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1218a197b79a1f7f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1218a197b79a1f7f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1218a197b79a1f7f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1218a197b79a1f7f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1218a197b79a1f7f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1218a197b79a1f7f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1218a197b79a1f7f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1218a197b79a1f7f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1218a197b79a1f7f)]
    fn reference_1218a197b79a1f7f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1218a197b79a1f7f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5251a098289c4981(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5251A098289C4981,
        GROUP_NAME,
        "count_rust_api_version_5251a098289c4981"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5251a098289c4981)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5251a098289c4981)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5251a098289c4981)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5251a098289c4981)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5251a098289c4981)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5251a098289c4981)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5251a098289c4981)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5251a098289c4981)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5251a098289c4981)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5251a098289c4981)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5251a098289c4981)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5251a098289c4981)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5251a098289c4981)]
    fn rust_5251a098289c4981(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5251a098289c4981"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5251a098289c4981(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5251A098289C4981,
        GROUP_NAME,
        "count_rust_api_version_5251a098289c4981"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5251a098289c4981)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5251a098289c4981)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5251a098289c4981)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5251a098289c4981)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5251a098289c4981)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5251a098289c4981)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5251a098289c4981)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5251a098289c4981)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5251a098289c4981)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5251a098289c4981)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5251a098289c4981)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5251a098289c4981)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5251a098289c4981)]
    fn reference_5251a098289c4981(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5251a098289c4981"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_62122866adfa1232(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_62122866ADFA1232,
        GROUP_NAME,
        "count_rust_kitsroot_d_62122866adfa1232"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_62122866adfa1232)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_62122866adfa1232)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_62122866adfa1232)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_62122866adfa1232)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_62122866adfa1232)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_62122866adfa1232)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_62122866adfa1232)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_62122866adfa1232)]
    #[bench::space_run(args = (8usize), setup = setup_rust_62122866adfa1232)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_62122866adfa1232)]
    #[bench::alternating(args = (10usize), setup = setup_rust_62122866adfa1232)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_62122866adfa1232)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_62122866adfa1232)]
    fn rust_62122866adfa1232(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_62122866adfa1232"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_62122866adfa1232(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_62122866ADFA1232,
        GROUP_NAME,
        "count_rust_kitsroot_d_62122866adfa1232"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_62122866adfa1232)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_62122866adfa1232)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_62122866adfa1232)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_62122866adfa1232)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_62122866adfa1232)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_62122866adfa1232)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_62122866adfa1232)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_62122866adfa1232)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_62122866adfa1232)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_62122866adfa1232)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_62122866adfa1232)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_62122866adfa1232)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_62122866adfa1232)]
    fn reference_62122866adfa1232(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_62122866adfa1232"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6bfba1110695a9f3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6BFBA1110695A9F3,
        GROUP_NAME,
        "count_rust_converting_method_6bfba1110695a9f3"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6bfba1110695a9f3)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6bfba1110695a9f3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6bfba1110695a9f3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6bfba1110695a9f3)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6bfba1110695a9f3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6bfba1110695a9f3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6bfba1110695a9f3)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6bfba1110695a9f3)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6bfba1110695a9f3)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6bfba1110695a9f3)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6bfba1110695a9f3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6bfba1110695a9f3)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6bfba1110695a9f3)]
    fn rust_6bfba1110695a9f3(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6bfba1110695a9f3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6bfba1110695a9f3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6BFBA1110695A9F3,
        GROUP_NAME,
        "count_rust_converting_method_6bfba1110695a9f3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6bfba1110695a9f3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6bfba1110695a9f3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6bfba1110695a9f3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6bfba1110695a9f3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6bfba1110695a9f3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6bfba1110695a9f3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6bfba1110695a9f3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6bfba1110695a9f3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6bfba1110695a9f3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6bfba1110695a9f3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6bfba1110695a9f3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6bfba1110695a9f3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6bfba1110695a9f3)]
    fn reference_6bfba1110695a9f3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6bfba1110695a9f3"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d42b199c6873e7f9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D42B199C6873E7F9,
        GROUP_NAME,
        "count_rust_openssldir_s_d42b199c6873e7f9"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d42b199c6873e7f9)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d42b199c6873e7f9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d42b199c6873e7f9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d42b199c6873e7f9)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d42b199c6873e7f9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d42b199c6873e7f9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d42b199c6873e7f9)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d42b199c6873e7f9)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d42b199c6873e7f9)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d42b199c6873e7f9)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d42b199c6873e7f9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d42b199c6873e7f9)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d42b199c6873e7f9)]
    fn rust_d42b199c6873e7f9(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d42b199c6873e7f9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d42b199c6873e7f9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D42B199C6873E7F9,
        GROUP_NAME,
        "count_rust_openssldir_s_d42b199c6873e7f9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d42b199c6873e7f9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d42b199c6873e7f9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d42b199c6873e7f9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d42b199c6873e7f9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d42b199c6873e7f9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d42b199c6873e7f9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d42b199c6873e7f9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d42b199c6873e7f9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d42b199c6873e7f9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d42b199c6873e7f9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d42b199c6873e7f9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d42b199c6873e7f9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d42b199c6873e7f9)]
    fn reference_d42b199c6873e7f9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d42b199c6873e7f9"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ae61f8a5762edb95(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_AE61F8A5762EDB95,
        GROUP_NAME,
        "count_rust_ms_s_yaml_ae61f8a5762edb95"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ae61f8a5762edb95)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ae61f8a5762edb95)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ae61f8a5762edb95)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ae61f8a5762edb95)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ae61f8a5762edb95)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ae61f8a5762edb95)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ae61f8a5762edb95)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ae61f8a5762edb95)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ae61f8a5762edb95)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ae61f8a5762edb95)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ae61f8a5762edb95)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ae61f8a5762edb95)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ae61f8a5762edb95)]
    fn rust_ae61f8a5762edb95(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ae61f8a5762edb95"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ae61f8a5762edb95(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_AE61F8A5762EDB95,
        GROUP_NAME,
        "count_rust_ms_s_yaml_ae61f8a5762edb95"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ae61f8a5762edb95)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ae61f8a5762edb95)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ae61f8a5762edb95)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ae61f8a5762edb95)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ae61f8a5762edb95)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ae61f8a5762edb95)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ae61f8a5762edb95)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ae61f8a5762edb95)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ae61f8a5762edb95)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ae61f8a5762edb95)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ae61f8a5762edb95)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ae61f8a5762edb95)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ae61f8a5762edb95)]
    fn reference_ae61f8a5762edb95(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ae61f8a5762edb95"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_55a50d76e11710fb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_55A50D76E11710FB, GROUP_NAME, "count_rust_id_55a50d76e11710fb")]
    #[bench::empty(args = (0usize), setup = setup_rust_55a50d76e11710fb)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_55a50d76e11710fb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_55a50d76e11710fb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_55a50d76e11710fb)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_55a50d76e11710fb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_55a50d76e11710fb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_55a50d76e11710fb)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_55a50d76e11710fb)]
    #[bench::space_run(args = (8usize), setup = setup_rust_55a50d76e11710fb)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_55a50d76e11710fb)]
    #[bench::alternating(args = (10usize), setup = setup_rust_55a50d76e11710fb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_55a50d76e11710fb)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_55a50d76e11710fb)]
    fn rust_55a50d76e11710fb(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_55a50d76e11710fb"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_55a50d76e11710fb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_55A50D76E11710FB,
        GROUP_NAME,
        "count_rust_id_55a50d76e11710fb"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_55a50d76e11710fb)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_55a50d76e11710fb)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_55a50d76e11710fb)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_55a50d76e11710fb)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_55a50d76e11710fb)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_55a50d76e11710fb)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_55a50d76e11710fb)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_55a50d76e11710fb)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_55a50d76e11710fb)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_55a50d76e11710fb)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_55a50d76e11710fb)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_55a50d76e11710fb)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_55a50d76e11710fb)]
    fn reference_55a50d76e11710fb(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_55a50d76e11710fb"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_98b85239b6a6c5dc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_98B85239B6A6C5DC,
        GROUP_NAME,
        "count_rust_populate_start_s_s_98b85239b6a6c5dc"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_98b85239b6a6c5dc)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_98b85239b6a6c5dc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_98b85239b6a6c5dc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_98b85239b6a6c5dc)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_98b85239b6a6c5dc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_98b85239b6a6c5dc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_98b85239b6a6c5dc)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_98b85239b6a6c5dc)]
    #[bench::space_run(args = (8usize), setup = setup_rust_98b85239b6a6c5dc)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_98b85239b6a6c5dc)]
    #[bench::alternating(args = (10usize), setup = setup_rust_98b85239b6a6c5dc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_98b85239b6a6c5dc)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_98b85239b6a6c5dc)]
    fn rust_98b85239b6a6c5dc(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_98b85239b6a6c5dc"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_98b85239b6a6c5dc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_98B85239B6A6C5DC,
        GROUP_NAME,
        "count_rust_populate_start_s_s_98b85239b6a6c5dc"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_98b85239b6a6c5dc)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_98b85239b6a6c5dc)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_98b85239b6a6c5dc)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_98b85239b6a6c5dc)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_98b85239b6a6c5dc)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_98b85239b6a6c5dc)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_98b85239b6a6c5dc)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_98b85239b6a6c5dc)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_98b85239b6a6c5dc)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_98b85239b6a6c5dc)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_98b85239b6a6c5dc)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_98b85239b6a6c5dc)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_98b85239b6a6c5dc)]
    fn reference_98b85239b6a6c5dc(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_98b85239b6a6c5dc"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_abd8093536927775(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_ABD8093536927775,
        GROUP_NAME,
        "count_rust_portable_d_abd8093536927775"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_abd8093536927775)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_abd8093536927775)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_abd8093536927775)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_abd8093536927775)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_abd8093536927775)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_abd8093536927775)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_abd8093536927775)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_abd8093536927775)]
    #[bench::space_run(args = (8usize), setup = setup_rust_abd8093536927775)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_abd8093536927775)]
    #[bench::alternating(args = (10usize), setup = setup_rust_abd8093536927775)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_abd8093536927775)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_abd8093536927775)]
    fn rust_abd8093536927775(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_abd8093536927775"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_abd8093536927775(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_ABD8093536927775,
        GROUP_NAME,
        "count_rust_portable_d_abd8093536927775"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_abd8093536927775)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_abd8093536927775)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_abd8093536927775)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_abd8093536927775)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_abd8093536927775)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_abd8093536927775)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_abd8093536927775)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_abd8093536927775)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_abd8093536927775)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_abd8093536927775)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_abd8093536927775)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_abd8093536927775)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_abd8093536927775)]
    fn reference_abd8093536927775(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_abd8093536927775"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_de65bd0161976a9b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_DE65BD0161976A9B,
        GROUP_NAME,
        "count_rust_if_windows_end_if_de65bd0161976a9b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_de65bd0161976a9b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_de65bd0161976a9b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_de65bd0161976a9b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_de65bd0161976a9b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_de65bd0161976a9b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_de65bd0161976a9b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_de65bd0161976a9b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_de65bd0161976a9b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_de65bd0161976a9b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_de65bd0161976a9b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_de65bd0161976a9b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_de65bd0161976a9b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_de65bd0161976a9b)]
    fn rust_de65bd0161976a9b(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_de65bd0161976a9b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_de65bd0161976a9b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DE65BD0161976A9B,
        GROUP_NAME,
        "count_rust_if_windows_end_if_de65bd0161976a9b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_de65bd0161976a9b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_de65bd0161976a9b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_de65bd0161976a9b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_de65bd0161976a9b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_de65bd0161976a9b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_de65bd0161976a9b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_de65bd0161976a9b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_de65bd0161976a9b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_de65bd0161976a9b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_de65bd0161976a9b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_de65bd0161976a9b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_de65bd0161976a9b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_de65bd0161976a9b)]
    fn reference_de65bd0161976a9b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_de65bd0161976a9b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_eca121e216f63138(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_ECA121E216F63138, GROUP_NAME, "count_rust_ln_s_eca121e216f63138")]
    #[bench::empty(args = (0usize), setup = setup_rust_eca121e216f63138)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_eca121e216f63138)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_eca121e216f63138)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_eca121e216f63138)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_eca121e216f63138)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_eca121e216f63138)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_eca121e216f63138)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_eca121e216f63138)]
    #[bench::space_run(args = (8usize), setup = setup_rust_eca121e216f63138)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_eca121e216f63138)]
    #[bench::alternating(args = (10usize), setup = setup_rust_eca121e216f63138)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_eca121e216f63138)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_eca121e216f63138)]
    fn rust_eca121e216f63138(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_eca121e216f63138"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_eca121e216f63138(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_ECA121E216F63138,
        GROUP_NAME,
        "count_rust_ln_s_eca121e216f63138"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_eca121e216f63138)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_eca121e216f63138)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_eca121e216f63138)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_eca121e216f63138)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_eca121e216f63138)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_eca121e216f63138)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_eca121e216f63138)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_eca121e216f63138)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_eca121e216f63138)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_eca121e216f63138)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_eca121e216f63138)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_eca121e216f63138)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_eca121e216f63138)]
    fn reference_eca121e216f63138(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_eca121e216f63138"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_60c72023e7ec784c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_60C72023E7EC784C,
        GROUP_NAME,
        "count_rust_authorization_s_bearer_s_60c72023e7ec784c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_60c72023e7ec784c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_60c72023e7ec784c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_60c72023e7ec784c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_60c72023e7ec784c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_60c72023e7ec784c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_60c72023e7ec784c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_60c72023e7ec784c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_60c72023e7ec784c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_60c72023e7ec784c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_60c72023e7ec784c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_60c72023e7ec784c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_60c72023e7ec784c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_60c72023e7ec784c)]
    fn rust_60c72023e7ec784c(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_60c72023e7ec784c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_60c72023e7ec784c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_60C72023E7EC784C,
        GROUP_NAME,
        "count_rust_authorization_s_bearer_s_60c72023e7ec784c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_60c72023e7ec784c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_60c72023e7ec784c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_60c72023e7ec784c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_60c72023e7ec784c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_60c72023e7ec784c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_60c72023e7ec784c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_60c72023e7ec784c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_60c72023e7ec784c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_60c72023e7ec784c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_60c72023e7ec784c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_60c72023e7ec784c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_60c72023e7ec784c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_60c72023e7ec784c)]
    fn reference_60c72023e7ec784c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_60c72023e7ec784c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f933c308968a5ee7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F933C308968A5EE7,
        GROUP_NAME,
        "count_dotnet_s_toc_start_s_f933c308968a5ee7"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f933c308968a5ee7)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f933c308968a5ee7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f933c308968a5ee7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f933c308968a5ee7)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f933c308968a5ee7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f933c308968a5ee7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f933c308968a5ee7)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f933c308968a5ee7)]
    #[bench::space_run(args = (8usize), setup = setup_native_f933c308968a5ee7)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f933c308968a5ee7)]
    #[bench::alternating(args = (10usize), setup = setup_native_f933c308968a5ee7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f933c308968a5ee7)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f933c308968a5ee7)]
    fn native_f933c308968a5ee7(input: support::Input) -> usize {
        let result = native_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f933c308968a5ee7"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f933c308968a5ee7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F933C308968A5EE7,
        GROUP_NAME,
        "count_rust_s_toc_start_s_f933c308968a5ee7"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f933c308968a5ee7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f933c308968a5ee7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f933c308968a5ee7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f933c308968a5ee7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f933c308968a5ee7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f933c308968a5ee7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f933c308968a5ee7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f933c308968a5ee7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f933c308968a5ee7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f933c308968a5ee7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f933c308968a5ee7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f933c308968a5ee7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f933c308968a5ee7)]
    fn rust_f933c308968a5ee7(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f933c308968a5ee7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f933c308968a5ee7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F933C308968A5EE7,
        GROUP_NAME,
        "count_rust_s_toc_start_s_f933c308968a5ee7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f933c308968a5ee7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f933c308968a5ee7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f933c308968a5ee7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f933c308968a5ee7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f933c308968a5ee7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f933c308968a5ee7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f933c308968a5ee7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f933c308968a5ee7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f933c308968a5ee7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f933c308968a5ee7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f933c308968a5ee7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f933c308968a5ee7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f933c308968a5ee7)]
    fn reference_f933c308968a5ee7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f933c308968a5ee7"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7a36e5770bf54854(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_7A36E5770BF54854, GROUP_NAME, "count_rust_s_s_7a36e5770bf54854")]
    #[bench::empty(args = (0usize), setup = setup_rust_7a36e5770bf54854)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7a36e5770bf54854)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7a36e5770bf54854)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7a36e5770bf54854)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7a36e5770bf54854)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7a36e5770bf54854)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7a36e5770bf54854)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7a36e5770bf54854)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7a36e5770bf54854)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7a36e5770bf54854)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7a36e5770bf54854)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7a36e5770bf54854)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7a36e5770bf54854)]
    fn rust_7a36e5770bf54854(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7a36e5770bf54854"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7a36e5770bf54854(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7A36E5770BF54854,
        GROUP_NAME,
        "count_rust_s_s_7a36e5770bf54854"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7a36e5770bf54854)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7a36e5770bf54854)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7a36e5770bf54854)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7a36e5770bf54854)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7a36e5770bf54854)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7a36e5770bf54854)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7a36e5770bf54854)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7a36e5770bf54854)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7a36e5770bf54854)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7a36e5770bf54854)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7a36e5770bf54854)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7a36e5770bf54854)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7a36e5770bf54854)]
    fn reference_7a36e5770bf54854(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7a36e5770bf54854"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a2311f4fcb7a0beb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A2311F4FCB7A0BEB,
        GROUP_NAME,
        "count_rust_xmlns_s_a2311f4fcb7a0beb"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a2311f4fcb7a0beb)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a2311f4fcb7a0beb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a2311f4fcb7a0beb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a2311f4fcb7a0beb)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a2311f4fcb7a0beb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a2311f4fcb7a0beb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a2311f4fcb7a0beb)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a2311f4fcb7a0beb)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a2311f4fcb7a0beb)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a2311f4fcb7a0beb)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a2311f4fcb7a0beb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a2311f4fcb7a0beb)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a2311f4fcb7a0beb)]
    fn rust_a2311f4fcb7a0beb(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a2311f4fcb7a0beb"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a2311f4fcb7a0beb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A2311F4FCB7A0BEB,
        GROUP_NAME,
        "count_rust_xmlns_s_a2311f4fcb7a0beb"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a2311f4fcb7a0beb)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a2311f4fcb7a0beb)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a2311f4fcb7a0beb)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a2311f4fcb7a0beb)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a2311f4fcb7a0beb)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a2311f4fcb7a0beb)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a2311f4fcb7a0beb)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a2311f4fcb7a0beb)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a2311f4fcb7a0beb)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a2311f4fcb7a0beb)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a2311f4fcb7a0beb)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a2311f4fcb7a0beb)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a2311f4fcb7a0beb)]
    fn reference_a2311f4fcb7a0beb(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a2311f4fcb7a0beb"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_bd28a6aaf8e91827(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_BD28A6AAF8E91827,
        GROUP_NAME,
        "count_rust_p_s_strong_full_bd28a6aaf8e91827"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_bd28a6aaf8e91827)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_bd28a6aaf8e91827)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_bd28a6aaf8e91827)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_bd28a6aaf8e91827)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_bd28a6aaf8e91827)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_bd28a6aaf8e91827)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_bd28a6aaf8e91827)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_bd28a6aaf8e91827)]
    #[bench::space_run(args = (8usize), setup = setup_rust_bd28a6aaf8e91827)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_bd28a6aaf8e91827)]
    #[bench::alternating(args = (10usize), setup = setup_rust_bd28a6aaf8e91827)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_bd28a6aaf8e91827)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_bd28a6aaf8e91827)]
    fn rust_bd28a6aaf8e91827(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_bd28a6aaf8e91827"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_bd28a6aaf8e91827(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BD28A6AAF8E91827,
        GROUP_NAME,
        "count_rust_p_s_strong_full_bd28a6aaf8e91827"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_bd28a6aaf8e91827)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_bd28a6aaf8e91827)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_bd28a6aaf8e91827)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_bd28a6aaf8e91827)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_bd28a6aaf8e91827)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_bd28a6aaf8e91827)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_bd28a6aaf8e91827)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_bd28a6aaf8e91827)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_bd28a6aaf8e91827)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_bd28a6aaf8e91827)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_bd28a6aaf8e91827)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_bd28a6aaf8e91827)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_bd28a6aaf8e91827)]
    fn reference_bd28a6aaf8e91827(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_bd28a6aaf8e91827"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ccccfa7a524bc409(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_CCCCFA7A524BC409,
        GROUP_NAME,
        "count_rust_s_bundlerfriendlyimports_s_ccccfa7a524bc409"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ccccfa7a524bc409)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ccccfa7a524bc409)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ccccfa7a524bc409)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ccccfa7a524bc409)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ccccfa7a524bc409)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ccccfa7a524bc409)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ccccfa7a524bc409)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ccccfa7a524bc409)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ccccfa7a524bc409)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ccccfa7a524bc409)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ccccfa7a524bc409)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ccccfa7a524bc409)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ccccfa7a524bc409)]
    fn rust_ccccfa7a524bc409(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ccccfa7a524bc409"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ccccfa7a524bc409(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CCCCFA7A524BC409,
        GROUP_NAME,
        "count_rust_s_bundlerfriendlyimports_s_ccccfa7a524bc409"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ccccfa7a524bc409)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ccccfa7a524bc409)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ccccfa7a524bc409)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ccccfa7a524bc409)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ccccfa7a524bc409)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ccccfa7a524bc409)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ccccfa7a524bc409)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ccccfa7a524bc409)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ccccfa7a524bc409)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ccccfa7a524bc409)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ccccfa7a524bc409)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ccccfa7a524bc409)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ccccfa7a524bc409)]
    fn reference_ccccfa7a524bc409(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ccccfa7a524bc409"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0c8ac6a1f2762e67(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0C8AC6A1F2762E67,
        GROUP_NAME,
        "count_rust_password_0c8ac6a1f2762e67"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0c8ac6a1f2762e67)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0c8ac6a1f2762e67)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0c8ac6a1f2762e67)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0c8ac6a1f2762e67)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0c8ac6a1f2762e67)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0c8ac6a1f2762e67)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0c8ac6a1f2762e67)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0c8ac6a1f2762e67)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0c8ac6a1f2762e67)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0c8ac6a1f2762e67)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0c8ac6a1f2762e67)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0c8ac6a1f2762e67)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0c8ac6a1f2762e67)]
    fn rust_0c8ac6a1f2762e67(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0c8ac6a1f2762e67"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0c8ac6a1f2762e67(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0C8AC6A1F2762E67,
        GROUP_NAME,
        "count_rust_password_0c8ac6a1f2762e67"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0c8ac6a1f2762e67)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0c8ac6a1f2762e67)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0c8ac6a1f2762e67)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0c8ac6a1f2762e67)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0c8ac6a1f2762e67)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0c8ac6a1f2762e67)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0c8ac6a1f2762e67)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0c8ac6a1f2762e67)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0c8ac6a1f2762e67)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0c8ac6a1f2762e67)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0c8ac6a1f2762e67)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0c8ac6a1f2762e67)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0c8ac6a1f2762e67)]
    fn reference_0c8ac6a1f2762e67(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0c8ac6a1f2762e67"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_49360784bc3aca96(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_49360784BC3ACA96,
        GROUP_NAME,
        "count_rust_username_49360784bc3aca96"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_49360784bc3aca96)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_49360784bc3aca96)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_49360784bc3aca96)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_49360784bc3aca96)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_49360784bc3aca96)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_49360784bc3aca96)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_49360784bc3aca96)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_49360784bc3aca96)]
    #[bench::space_run(args = (8usize), setup = setup_rust_49360784bc3aca96)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_49360784bc3aca96)]
    #[bench::alternating(args = (10usize), setup = setup_rust_49360784bc3aca96)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_49360784bc3aca96)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_49360784bc3aca96)]
    fn rust_49360784bc3aca96(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_49360784bc3aca96"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_49360784bc3aca96(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_49360784BC3ACA96,
        GROUP_NAME,
        "count_rust_username_49360784bc3aca96"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_49360784bc3aca96)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_49360784bc3aca96)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_49360784bc3aca96)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_49360784bc3aca96)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_49360784bc3aca96)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_49360784bc3aca96)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_49360784bc3aca96)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_49360784bc3aca96)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_49360784bc3aca96)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_49360784bc3aca96)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_49360784bc3aca96)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_49360784bc3aca96)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_49360784bc3aca96)]
    fn reference_49360784bc3aca96(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_49360784bc3aca96"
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
                criterion::BenchmarkId::new(RUST_36C334D04778EF3A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_36c334d04778ef3a(regime);
                    bencher.iter(|| rust_36c334d04778ef3a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_36C334D04778EF3A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_36c334d04778ef3a(regime);
                    bencher.iter(|| reference_36c334d04778ef3a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_57DEC64BAE5E3CFB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_57dec64bae5e3cfb(regime);
                    bencher.iter(|| rust_57dec64bae5e3cfb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_57DEC64BAE5E3CFB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_57dec64bae5e3cfb(regime);
                    bencher.iter(|| reference_57dec64bae5e3cfb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_841F2989699AC426.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_841f2989699ac426(regime);
                    bencher.iter(|| rust_841f2989699ac426(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_841F2989699AC426.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_841f2989699ac426(regime);
                    bencher.iter(|| reference_841f2989699ac426(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9E5F353143B03D00.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9e5f353143b03d00(regime);
                    bencher.iter(|| rust_9e5f353143b03d00(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9E5F353143B03D00.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9e5f353143b03d00(regime);
                    bencher.iter(|| reference_9e5f353143b03d00(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_044E3F105DA5D2E4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_044e3f105da5d2e4(regime);
                    bencher.iter(|| rust_044e3f105da5d2e4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_044E3F105DA5D2E4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_044e3f105da5d2e4(regime);
                    bencher.iter(|| reference_044e3f105da5d2e4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4DBFB6718A60010E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4dbfb6718a60010e(regime);
                    bencher.iter(|| rust_4dbfb6718a60010e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4DBFB6718A60010E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4dbfb6718a60010e(regime);
                    bencher.iter(|| reference_4dbfb6718a60010e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_100A669938598DBD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_100a669938598dbd(regime);
                    bencher.iter(|| rust_100a669938598dbd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_100A669938598DBD.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_100a669938598dbd(regime);
                    bencher.iter(|| reference_100a669938598dbd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0128C16AD053E19A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0128c16ad053e19a(regime);
                    bencher.iter(|| rust_0128c16ad053e19a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0128C16AD053E19A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0128c16ad053e19a(regime);
                    bencher.iter(|| reference_0128c16ad053e19a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A42213D73B715382.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a42213d73b715382(regime);
                    bencher.iter(|| rust_a42213d73b715382(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A42213D73B715382.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a42213d73b715382(regime);
                    bencher.iter(|| reference_a42213d73b715382(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_764B4BE0AF924845.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_764b4be0af924845(regime);
                    bencher.iter(|| rust_764b4be0af924845(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_764B4BE0AF924845.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_764b4be0af924845(regime);
                    bencher.iter(|| reference_764b4be0af924845(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_CA493D0F29B3C910.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ca493d0f29b3c910(regime);
                    bencher.iter(|| native_ca493d0f29b3c910(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CA493D0F29B3C910.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ca493d0f29b3c910(regime);
                    bencher.iter(|| rust_ca493d0f29b3c910(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CA493D0F29B3C910.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ca493d0f29b3c910(regime);
                    bencher.iter(|| reference_ca493d0f29b3c910(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_2F5C01989A292F2E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_2f5c01989a292f2e(regime);
                    bencher.iter(|| native_2f5c01989a292f2e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2F5C01989A292F2E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2f5c01989a292f2e(regime);
                    bencher.iter(|| rust_2f5c01989a292f2e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2F5C01989A292F2E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2f5c01989a292f2e(regime);
                    bencher.iter(|| reference_2f5c01989a292f2e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_166655C33E1C778F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_166655c33e1c778f(regime);
                    bencher.iter(|| native_166655c33e1c778f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_166655C33E1C778F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_166655c33e1c778f(regime);
                    bencher.iter(|| rust_166655c33e1c778f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_166655C33E1C778F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_166655c33e1c778f(regime);
                    bencher.iter(|| reference_166655c33e1c778f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1218A197B79A1F7F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1218a197b79a1f7f(regime);
                    bencher.iter(|| rust_1218a197b79a1f7f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1218A197B79A1F7F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1218a197b79a1f7f(regime);
                    bencher.iter(|| reference_1218a197b79a1f7f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5251A098289C4981.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5251a098289c4981(regime);
                    bencher.iter(|| rust_5251a098289c4981(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5251A098289C4981.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5251a098289c4981(regime);
                    bencher.iter(|| reference_5251a098289c4981(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_62122866ADFA1232.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_62122866adfa1232(regime);
                    bencher.iter(|| rust_62122866adfa1232(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_62122866ADFA1232.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_62122866adfa1232(regime);
                    bencher.iter(|| reference_62122866adfa1232(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6BFBA1110695A9F3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6bfba1110695a9f3(regime);
                    bencher.iter(|| rust_6bfba1110695a9f3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6BFBA1110695A9F3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6bfba1110695a9f3(regime);
                    bencher.iter(|| reference_6bfba1110695a9f3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D42B199C6873E7F9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d42b199c6873e7f9(regime);
                    bencher.iter(|| rust_d42b199c6873e7f9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D42B199C6873E7F9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d42b199c6873e7f9(regime);
                    bencher.iter(|| reference_d42b199c6873e7f9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_AE61F8A5762EDB95.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ae61f8a5762edb95(regime);
                    bencher.iter(|| rust_ae61f8a5762edb95(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_AE61F8A5762EDB95.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ae61f8a5762edb95(regime);
                    bencher.iter(|| reference_ae61f8a5762edb95(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_55A50D76E11710FB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_55a50d76e11710fb(regime);
                    bencher.iter(|| rust_55a50d76e11710fb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_55A50D76E11710FB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_55a50d76e11710fb(regime);
                    bencher.iter(|| reference_55a50d76e11710fb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_98B85239B6A6C5DC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_98b85239b6a6c5dc(regime);
                    bencher.iter(|| rust_98b85239b6a6c5dc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_98B85239B6A6C5DC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_98b85239b6a6c5dc(regime);
                    bencher.iter(|| reference_98b85239b6a6c5dc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_ABD8093536927775.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_abd8093536927775(regime);
                    bencher.iter(|| rust_abd8093536927775(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_ABD8093536927775.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_abd8093536927775(regime);
                    bencher.iter(|| reference_abd8093536927775(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DE65BD0161976A9B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_de65bd0161976a9b(regime);
                    bencher.iter(|| rust_de65bd0161976a9b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DE65BD0161976A9B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_de65bd0161976a9b(regime);
                    bencher.iter(|| reference_de65bd0161976a9b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_ECA121E216F63138.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_eca121e216f63138(regime);
                    bencher.iter(|| rust_eca121e216f63138(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_ECA121E216F63138.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_eca121e216f63138(regime);
                    bencher.iter(|| reference_eca121e216f63138(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_60C72023E7EC784C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_60c72023e7ec784c(regime);
                    bencher.iter(|| rust_60c72023e7ec784c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_60C72023E7EC784C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_60c72023e7ec784c(regime);
                    bencher.iter(|| reference_60c72023e7ec784c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F933C308968A5EE7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f933c308968a5ee7(regime);
                    bencher.iter(|| native_f933c308968a5ee7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F933C308968A5EE7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f933c308968a5ee7(regime);
                    bencher.iter(|| rust_f933c308968a5ee7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F933C308968A5EE7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f933c308968a5ee7(regime);
                    bencher.iter(|| reference_f933c308968a5ee7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7A36E5770BF54854.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7a36e5770bf54854(regime);
                    bencher.iter(|| rust_7a36e5770bf54854(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7A36E5770BF54854.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7a36e5770bf54854(regime);
                    bencher.iter(|| reference_7a36e5770bf54854(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A2311F4FCB7A0BEB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a2311f4fcb7a0beb(regime);
                    bencher.iter(|| rust_a2311f4fcb7a0beb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A2311F4FCB7A0BEB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a2311f4fcb7a0beb(regime);
                    bencher.iter(|| reference_a2311f4fcb7a0beb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BD28A6AAF8E91827.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_bd28a6aaf8e91827(regime);
                    bencher.iter(|| rust_bd28a6aaf8e91827(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BD28A6AAF8E91827.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_bd28a6aaf8e91827(regime);
                    bencher.iter(|| reference_bd28a6aaf8e91827(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CCCCFA7A524BC409.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ccccfa7a524bc409(regime);
                    bencher.iter(|| rust_ccccfa7a524bc409(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CCCCFA7A524BC409.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ccccfa7a524bc409(regime);
                    bencher.iter(|| reference_ccccfa7a524bc409(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0C8AC6A1F2762E67.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0c8ac6a1f2762e67(regime);
                    bencher.iter(|| rust_0c8ac6a1f2762e67(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0C8AC6A1F2762E67.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0c8ac6a1f2762e67(regime);
                    bencher.iter(|| reference_0c8ac6a1f2762e67(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_49360784BC3ACA96.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_49360784bc3aca96(regime);
                    bencher.iter(|| rust_49360784bc3aca96(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_49360784BC3ACA96.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_49360784bc3aca96(regime);
                    bencher.iter(|| reference_49360784bc3aca96(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [RUST_36C334D04778EF3A , REFERENCE_36C334D04778EF3A , RUST_57DEC64BAE5E3CFB , REFERENCE_57DEC64BAE5E3CFB , RUST_841F2989699AC426 , REFERENCE_841F2989699AC426 , RUST_9E5F353143B03D00 , REFERENCE_9E5F353143B03D00 , RUST_044E3F105DA5D2E4 , REFERENCE_044E3F105DA5D2E4 , RUST_4DBFB6718A60010E , REFERENCE_4DBFB6718A60010E , RUST_100A669938598DBD , REFERENCE_100A669938598DBD , RUST_0128C16AD053E19A , REFERENCE_0128C16AD053E19A , RUST_A42213D73B715382 , REFERENCE_A42213D73B715382 , RUST_764B4BE0AF924845 , REFERENCE_764B4BE0AF924845 , NATIVE_CA493D0F29B3C910 , RUST_CA493D0F29B3C910 , REFERENCE_CA493D0F29B3C910 , NATIVE_2F5C01989A292F2E , RUST_2F5C01989A292F2E , REFERENCE_2F5C01989A292F2E , NATIVE_166655C33E1C778F , RUST_166655C33E1C778F , REFERENCE_166655C33E1C778F , RUST_1218A197B79A1F7F , REFERENCE_1218A197B79A1F7F , RUST_5251A098289C4981 , REFERENCE_5251A098289C4981 , RUST_62122866ADFA1232 , REFERENCE_62122866ADFA1232 , RUST_6BFBA1110695A9F3 , REFERENCE_6BFBA1110695A9F3 , RUST_D42B199C6873E7F9 , REFERENCE_D42B199C6873E7F9 , RUST_AE61F8A5762EDB95 , REFERENCE_AE61F8A5762EDB95 , RUST_55A50D76E11710FB , REFERENCE_55A50D76E11710FB , RUST_98B85239B6A6C5DC , REFERENCE_98B85239B6A6C5DC , RUST_ABD8093536927775 , REFERENCE_ABD8093536927775 , RUST_DE65BD0161976A9B , REFERENCE_DE65BD0161976A9B , RUST_ECA121E216F63138 , REFERENCE_ECA121E216F63138 , RUST_60C72023E7EC784C , REFERENCE_60C72023E7EC784C , NATIVE_F933C308968A5EE7 , RUST_F933C308968A5EE7 , REFERENCE_F933C308968A5EE7 , RUST_7A36E5770BF54854 , REFERENCE_7A36E5770BF54854 , RUST_A2311F4FCB7A0BEB , REFERENCE_A2311F4FCB7A0BEB , RUST_BD28A6AAF8E91827 , REFERENCE_BD28A6AAF8E91827 , RUST_CCCCFA7A524BC409 , REFERENCE_CCCCFA7A524BC409 , RUST_0C8AC6A1F2762E67 , REFERENCE_0C8AC6A1F2762E67 , RUST_49360784BC3ACA96 , REFERENCE_49360784BC3ACA96] , } , } ,);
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
