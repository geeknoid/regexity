//! Count workloads for related dotnet expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_dotnet_repeat_unicode_006";
regexity::regex!(Native0, "cache[ ]*[\"]([^\"]*)[\"]", dialect = DotNet);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "cache[ ]*[\"]([^\"]*)[\"]", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(Native1, "authtype[:][ ]*[\"]([^\"]*)[\"]", dialect = DotNet);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "authtype[:][ ]*[\"]([^\"]*)[\"]", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(Native2, "source[ ]*[\"]([^\"]*)[\"]", dialect = DotNet);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, "source[ ]*[\"]([^\"]*)[\"]", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(Native3, "<[ ]*img.*>", dialect = DotNet);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Rust3, "<[ ]*img.*>", dialect = Rust);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(Native4, "tmdb(id)?-(?<tmdbid>\\d+)", dialect = DotNet);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Rust4, "tmdb(id)?-(?<tmdbid>\\d+)", dialect = Rust);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(
    Native5,
    "\"SynoToken\"\\s?\\:\\s?\"(?<token>[^\"]+)\"",
    dialect = DotNet
);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(
    Rust5,
    "\"SynoToken\"\\s?\\:\\s?\"(?<token>[^\"]+)\"",
    dialect = Rust
);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(
    Native6,
    "Show(?:Async)?<(?<dialogname>Dialog.*?_Dialog)>",
    dialect = DotNet
);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(
    Rust6,
    "Show(?:Async)?<(?<dialogname>Dialog.*?_Dialog)>",
    dialect = Rust
);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(Native7, "https?://[^\\s]+", dialect = DotNet);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Rust7, "https?://[^\\s]+", dialect = Rust);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(
    Native8,
    "https?://\\S*?code-analysis/quality-rules/[^\\s)]+",
    dialect = DotNet
);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(
    Rust8,
    "https?://\\S*?code-analysis/quality-rules/[^\\s)]+",
    dialect = Rust
);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(
    Native9,
    "Action\\s(?<actionTime>\\d+:\\d+:\\d+):\\s+(?<actionName>.*)\\.\\s+(?<actionDescription>.*)",
    dialect = DotNet
);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(
    Rust9,
    "Action\\s(?<actionTime>\\d+:\\d+:\\d+):\\s+(?<actionName>.*)\\.\\s+(?<actionDescription>.*)",
    dialect = Rust
);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(Native10, "<img\\s[^>]*?>", dialect = DotNet);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Rust10, "<img\\s[^>]*?>", dialect = Rust);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(
    Native11,
    "\\n\\s\\s\\s\\sVersion List\\=(?<VersionList>[^;\\s]*);",
    dialect = DotNet
);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(
    Rust11,
    "\\n\\s\\s\\s\\sVersion List\\=(?<VersionList>[^;\\s]*);",
    dialect = Rust
);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(
    Native12,
    "\\n\\s\\s\\s\\sTime\\=(?<Time>[^;]*);",
    dialect = DotNet
);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(
    Rust12,
    "\\n\\s\\s\\s\\sTime\\=(?<Time>[^;]*);",
    dialect = Rust
);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(
    Native13,
    "\\n\\s\\s\\s\\sDate\\=(?<Date>[^;]*);",
    dialect = DotNet
);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(
    Rust13,
    "\\n\\s\\s\\s\\sDate\\=(?<Date>[^;]*);",
    dialect = Rust
);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(
    Native14,
    "Видео:\\ (?<quality>.+).\\ Размер:\\ (?<size>.+).\\ Перевод",
    dialect = DotNet
);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(
    Rust14,
    "Видео:\\ (?<quality>.+).\\ Размер:\\ (?<size>.+).\\ Перевод",
    dialect = Rust
);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(Native15, "Сезон\\s*[:]*\\s+(\\d+)", dialect = DotNet);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Rust15, "Сезон\\s*[:]*\\s+(\\d+)", dialect = Rust);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(Native16, "ТВ[-]*(?:(\\d+))", dialect = DotNet);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(Rust16, "ТВ[-]*(?:(\\d+))", dialect = Rust);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(Native17, "[\\.\\s\\(\\)\\[\\]]+", dialect = DotNet);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(Rust17, "[\\.\\s\\(\\)\\[\\]]+", dialect = Rust);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(Native18, "\\p{L}+", dialect = DotNet);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(Rust18, "\\p{L}+", dialect = Rust);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(Native19, "\\p{Pd}+", dialect = DotNet);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(Rust19, "\\p{Pd}+", dialect = Rust);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(Native20, "[^0-9A-Za-z_]+", dialect = DotNet);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(Rust20, "[^0-9A-Za-z_]+", dialect = Rust);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(Native21, "[^A-Za-z0-9]+", dialect = DotNet);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(Rust21, "[^A-Za-z0-9]+", dialect = Rust);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(Native22, "[^a-zA-Z0-9._-]+", dialect = DotNet);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(Rust22, "[^a-zA-Z0-9._-]+", dialect = Rust);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(Native23, "[^a-zA-Zа-яА-ЯёЁ0-9]+", dialect = DotNet);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(Rust23, "[^a-zA-Zа-яА-ЯёЁ0-9]+", dialect = Rust);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(Native24, "[^\\u0000-\\u007F]+", dialect = DotNet);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(Rust24, "[^\\u0000-\\u007F]+", dialect = Rust);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(Native25, "[-\\.\\(\\)\\s]+", dialect = DotNet);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(Rust25, "[-\\.\\(\\)\\s]+", dialect = Rust);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(Native26, "[^\\u0001-\\u00FF]+", dialect = DotNet);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(Rust26, "[^\\u0001-\\u00FF]+", dialect = Rust);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(Native27, "[^a-zA-Z0-9_]+", dialect = DotNet);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(Rust27, "[^a-zA-Z0-9_]+", dialect = Rust);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(Native28, ".{0,8}", dialect = DotNet);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(Rust28, ".{0,8}", dialect = Rust);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
static ENTRIES: [support::Entry; 29usize] = [
    support::Entry {
        local: 0usize,
        index: 13133usize,
        id: "5699c1726b9ed124",
        pattern: "cache[ ]*[\"]([^\"]*)[\"]",
        engine: ".NET Regex",
        url: "https://github.com/fsprojects/Paket/blob/21b88e5be90334b8cce3d364ca74965147fa6aff/src/Paket.Core/Versioning/Cache.fs",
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
        index: 13092usize,
        id: "6f4f6dc302918304",
        pattern: "authtype[:][ ]*[\"]([^\"]*)[\"]",
        engine: ".NET Regex",
        url: "https://github.com/fsprojects/Paket/blob/21b88e5be90334b8cce3d364ca74965147fa6aff/src/Paket.Core/Versioning/PackageSources.fs",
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
        index: 13747usize,
        id: "a7be8f73594ca7e3",
        pattern: "source[ ]*[\"]([^\"]*)[\"]",
        engine: ".NET Regex",
        url: "https://github.com/fsprojects/Paket/blob/21b88e5be90334b8cce3d364ca74965147fa6aff/src/Paket.Core/Versioning/PackageSources.fs",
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
        index: 4301usize,
        id: "85bc8c01f11432e8",
        pattern: "<[ ]*img.*>",
        engine: ".NET Regex",
        url: "https://github.com/microsoft/PowerToys/blob/885459a2f4d63bc9548e3b015490c6e16876ad9a/src/modules/previewpane/MarkdownPreviewHandler/MarkdownPreviewHandlerControl.cs",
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
        index: 13811usize,
        id: "75d97293772fd617",
        pattern: "tmdb(id)?-(?<tmdbid>\\d+)",
        engine: ".NET Regex",
        url: "https://github.com/Radarr/Radarr/blob/94ef97b1f1187aeeca20d658a747620df8980238/src/NzbDrone.Core/Parser/Parser.cs",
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
        index: 279usize,
        id: "2032205c1e330cbd",
        pattern: "\"SynoToken\"\\s?\\:\\s?\"(?<token>[^\"]+)\"",
        engine: ".NET Regex",
        url: "https://github.com/duplicati/duplicati/blob/19b7cbe239ab1e054d6701b63d6da318bc4f9c36/Duplicati/WebserverCore/Middlewares/SynologyAuthMiddleware.cs",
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
        index: 5161usize,
        id: "06dc6f714bd6e906",
        pattern: "Show(?:Async)?<(?<dialogname>Dialog.*?_Dialog)>",
        engine: ".NET Regex",
        url: "https://github.com/MudBlazor/MudBlazor/blob/e311c3edf9110b2c5391c1b68f25af1952b5b119/src/MudBlazor.Docs/Components/SectionContent.razor.cs",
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
        index: 13423usize,
        id: "193429109cf62895",
        pattern: "https?://[^\\s]+",
        engine: ".NET Regex",
        url: "https://github.com/ShareX/ShareX/blob/20048db1370f59cf26d6aa86fa7bee4ee8ec49aa/ShareX.Tools/Tools/Metadata/MetadataViewModel.cs",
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
        index: 13424usize,
        id: "ed7e452e7f3d1e43",
        pattern: "https?://\\S*?code-analysis/quality-rules/[^\\s)]+",
        engine: ".NET Regex",
        url: "https://github.com/dotnet/sdk/blob/dc0c776d17d3d00a98381d32c2ed3b7f8c749823/src/Microsoft.CodeAnalysis.NetAnalyzers/tools/GenerateDocumentationAndConfigFiles/ReleaseTrackingHelper.cs",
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
        index: 4599usize,
        id: "48792fd1b67b3f91",
        pattern: "Action\\s(?<actionTime>\\d+:\\d+:\\d+):\\s+(?<actionName>.*)\\.\\s+(?<actionDescription>.*)",
        engine: ".NET Regex",
        url: "https://github.com/dotnet/sdk/blob/dc0c776d17d3d00a98381d32c2ed3b7f8c749823/src/Microsoft.Win32.Msi/ActionStartEventArgs.cs",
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
        index: 4403usize,
        id: "4e8ad396bcc47886",
        pattern: "<img\\s[^>]*?>",
        engine: ".NET Regex",
        url: "https://github.com/PowerShell/PowerShell/blob/5e7d60bac8b5cfe798e92188882a774d19cf1642/src/Microsoft.PowerShell.Commands.Utility/commands/utility/WebCmdlet/Common/BasicHtmlWebResponseObject.Common.cs",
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
        index: 8098usize,
        id: "03d2745a8355568b",
        pattern: "\\n\\s\\s\\s\\sVersion List\\=(?<VersionList>[^;\\s]*);",
        engine: ".NET Regex",
        url: "https://github.com/fsprojects/FAKE/blob/e8e1cae79e3573167d7421c622b51adc8c536004/src/legacy/FakeLib/DynamicsNavFile.fs",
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
        index: 8097usize,
        id: "31217d87f11da9e2",
        pattern: "\\n\\s\\s\\s\\sTime\\=(?<Time>[^;]*);",
        engine: ".NET Regex",
        url: "https://github.com/fsprojects/FAKE/blob/e8e1cae79e3573167d7421c622b51adc8c536004/src/legacy/FakeLib/DynamicsNavFile.fs",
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
        index: 8096usize,
        id: "8da6f7fe8182b210",
        pattern: "\\n\\s\\s\\s\\sDate\\=(?<Date>[^;]*);",
        engine: ".NET Regex",
        url: "https://github.com/fsprojects/FAKE/blob/e8e1cae79e3573167d7421c622b51adc8c536004/src/legacy/FakeLib/DynamicsNavFile.fs",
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
        index: 13984usize,
        id: "f8499d6779fdb321",
        pattern: "Видео:\\ (?<quality>.+).\\ Размер:\\ (?<size>.+).\\ Перевод",
        engine: ".NET Regex",
        url: "https://github.com/Jackett/Jackett/blob/6fe4926bc50d78b2f09ec4c1b2d6436f82cb65a9/src/Jackett.Common/Indexers/Definitions/LostFilm.cs",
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
        index: 13986usize,
        id: "b1184da3085af016",
        pattern: "Сезон\\s*[:]*\\s+(\\d+)",
        engine: ".NET Regex",
        url: "https://github.com/Jackett/Jackett/blob/6fe4926bc50d78b2f09ec4c1b2d6436f82cb65a9/src/Jackett.Common/Indexers/Definitions/Toloka.cs",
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
        index: 13991usize,
        id: "4627e38ada83eb38",
        pattern: "ТВ[-]*(?:(\\d+))",
        engine: ".NET Regex",
        url: "https://github.com/Jackett/Jackett/blob/6fe4926bc50d78b2f09ec4c1b2d6436f82cb65a9/src/Jackett.Common/Indexers/Definitions/RuTracker.cs",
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
        index: 5625usize,
        id: "37e379b2f778e280",
        pattern: "[\\.\\s\\(\\)\\[\\]]+",
        engine: ".NET Regex",
        url: "https://github.com/Jackett/Jackett/blob/6fe4926bc50d78b2f09ec4c1b2d6436f82cb65a9/src/Jackett.Common/Indexers/Definitions/Shazbat.cs",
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
        index: 8119usize,
        id: "3f8528b0cfaa184e",
        pattern: "\\p{L}+",
        engine: ".NET Regex",
        url: "https://github.com/microsoft/semantic-kernel/blob/b39d95a34435f4c1d55dd00c86120ce118d847e1/dotnet/src/SemanticKernel.Core/Data/TextSearchStore/TextSearchStore.cs",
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
        index: 8121usize,
        id: "46b0384d5ad4c31a",
        pattern: "\\p{Pd}+",
        engine: ".NET Regex",
        url: "https://github.com/Jackett/Jackett/blob/6fe4926bc50d78b2f09ec4c1b2d6436f82cb65a9/src/Jackett.Common/Models/TorznabQuery.cs",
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
        index: 5908usize,
        id: "696d8f6e2b95457b",
        pattern: "[^0-9A-Za-z_]+",
        engine: ".NET Regex",
        url: "https://github.com/microsoft/semantic-kernel/blob/b39d95a34435f4c1d55dd00c86120ce118d847e1/dotnet/src/Functions/Functions.OpenApi/Extensions/RestApiOperationExtensions.cs",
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
        index: 5942usize,
        id: "78d36cc2822a2a3e",
        pattern: "[^A-Za-z0-9]+",
        engine: ".NET Regex",
        url: "https://github.com/ShareX/ShareX/blob/20048db1370f59cf26d6aa86fa7bee4ee8ec49aa/ShareX.ImageEffectsLib/Localization/ImageEffectsLocalization.cs",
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
        index: 6088usize,
        id: "8394e1e327e5889c",
        pattern: "[^a-zA-Z0-9._-]+",
        engine: ".NET Regex",
        url: "https://github.com/microsoft/kiota/blob/02a60a87c7c9742bdf2be9fb39f71d37f0b0a464/src/Kiota.Builder/Configuration/GenerationConfiguration.cs",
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
        index: 6112usize,
        id: "a3948a401eb040d4",
        pattern: "[^a-zA-Zа-яА-ЯёЁ0-9]+",
        engine: ".NET Regex",
        url: "https://github.com/Jackett/Jackett/blob/6fe4926bc50d78b2f09ec4c1b2d6436f82cb65a9/src/Jackett.Common/Indexers/Definitions/RuTracker.cs",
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
        index: 6008usize,
        id: "aa497172bbbfeea0",
        pattern: "[^\\u0000-\\u007F]+",
        engine: ".NET Regex",
        url: "https://github.com/microsoft/kiota/blob/02a60a87c7c9742bdf2be9fb39f71d37f0b0a464/src/Kiota.Builder/Writers/Java/JavaConventionService.cs",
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
        index: 5433usize,
        id: "ae963615d6ca5ea5",
        pattern: "[-\\.\\(\\)\\s]+",
        engine: ".NET Regex",
        url: "https://github.com/jellyfin/jellyfin/blob/904699ba21be3479f6133f3903f87f8adfe81c53/Emby.Naming/Audio/AlbumParser.cs",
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
        index: 6009usize,
        id: "c51c321d2f3e9bd0",
        pattern: "[^\\u0001-\\u00FF]+",
        engine: ".NET Regex",
        url: "https://github.com/Jackett/Jackett/blob/6fe4926bc50d78b2f09ec4c1b2d6436f82cb65a9/src/Jackett.Common/Indexers/Definitions/MejorTorrent.cs",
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
        index: 6102usize,
        id: "d8bf07c75af35f5b",
        pattern: "[^a-zA-Z0-9_]+",
        engine: ".NET Regex",
        url: "https://github.com/microsoft/kiota/blob/02a60a87c7c9742bdf2be9fb39f71d37f0b0a464/src/Kiota.Builder/Configuration/GenerationConfiguration.cs",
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
        index: 3561usize,
        id: "a18e06649b62f3b9",
        pattern: ".{0,8}",
        engine: ".NET Regex",
        url: "https://github.com/mono/mono/blob/0f53e9e151d92944cacab3e24ac359410c606df6/mcs/class/referencesource/System.Web/Configuration/CapabilitiesPattern.cs",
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
];
mod measurements {
    use super::*;
    fn setup_rust_5699c1726b9ed124(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_5699C1726B9ED124, GROUP_NAME, "count_rust_cache_5699c1726b9ed124")]
    #[bench::empty(args = (0usize), setup = setup_rust_5699c1726b9ed124)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5699c1726b9ed124)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5699c1726b9ed124)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5699c1726b9ed124)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5699c1726b9ed124)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5699c1726b9ed124)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5699c1726b9ed124)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5699c1726b9ed124)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5699c1726b9ed124)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5699c1726b9ed124)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5699c1726b9ed124)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5699c1726b9ed124)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5699c1726b9ed124)]
    fn rust_5699c1726b9ed124(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5699c1726b9ed124"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5699c1726b9ed124(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5699C1726B9ED124,
        GROUP_NAME,
        "count_rust_cache_5699c1726b9ed124"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5699c1726b9ed124)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5699c1726b9ed124)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5699c1726b9ed124)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5699c1726b9ed124)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5699c1726b9ed124)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5699c1726b9ed124)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5699c1726b9ed124)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5699c1726b9ed124)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5699c1726b9ed124)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5699c1726b9ed124)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5699c1726b9ed124)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5699c1726b9ed124)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5699c1726b9ed124)]
    fn reference_5699c1726b9ed124(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5699c1726b9ed124"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6f4f6dc302918304(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6F4F6DC302918304,
        GROUP_NAME,
        "count_rust_authtype_6f4f6dc302918304"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6f4f6dc302918304)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6f4f6dc302918304)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6f4f6dc302918304)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6f4f6dc302918304)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6f4f6dc302918304)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6f4f6dc302918304)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6f4f6dc302918304)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6f4f6dc302918304)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6f4f6dc302918304)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6f4f6dc302918304)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6f4f6dc302918304)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6f4f6dc302918304)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6f4f6dc302918304)]
    fn rust_6f4f6dc302918304(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6f4f6dc302918304"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6f4f6dc302918304(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6F4F6DC302918304,
        GROUP_NAME,
        "count_rust_authtype_6f4f6dc302918304"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6f4f6dc302918304)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6f4f6dc302918304)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6f4f6dc302918304)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6f4f6dc302918304)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6f4f6dc302918304)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6f4f6dc302918304)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6f4f6dc302918304)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6f4f6dc302918304)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6f4f6dc302918304)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6f4f6dc302918304)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6f4f6dc302918304)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6f4f6dc302918304)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6f4f6dc302918304)]
    fn reference_6f4f6dc302918304(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6f4f6dc302918304"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a7be8f73594ca7e3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A7BE8F73594CA7E3,
        GROUP_NAME,
        "count_rust_source_a7be8f73594ca7e3"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a7be8f73594ca7e3)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a7be8f73594ca7e3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a7be8f73594ca7e3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a7be8f73594ca7e3)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a7be8f73594ca7e3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a7be8f73594ca7e3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a7be8f73594ca7e3)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a7be8f73594ca7e3)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a7be8f73594ca7e3)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a7be8f73594ca7e3)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a7be8f73594ca7e3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a7be8f73594ca7e3)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a7be8f73594ca7e3)]
    fn rust_a7be8f73594ca7e3(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a7be8f73594ca7e3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a7be8f73594ca7e3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A7BE8F73594CA7E3,
        GROUP_NAME,
        "count_rust_source_a7be8f73594ca7e3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a7be8f73594ca7e3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a7be8f73594ca7e3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a7be8f73594ca7e3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a7be8f73594ca7e3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a7be8f73594ca7e3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a7be8f73594ca7e3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a7be8f73594ca7e3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a7be8f73594ca7e3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a7be8f73594ca7e3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a7be8f73594ca7e3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a7be8f73594ca7e3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a7be8f73594ca7e3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a7be8f73594ca7e3)]
    fn reference_a7be8f73594ca7e3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a7be8f73594ca7e3"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_85bc8c01f11432e8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_85BC8C01F11432E8, GROUP_NAME, "count_rust_img_85bc8c01f11432e8")]
    #[bench::empty(args = (0usize), setup = setup_rust_85bc8c01f11432e8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_85bc8c01f11432e8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_85bc8c01f11432e8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_85bc8c01f11432e8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_85bc8c01f11432e8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_85bc8c01f11432e8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_85bc8c01f11432e8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_85bc8c01f11432e8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_85bc8c01f11432e8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_85bc8c01f11432e8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_85bc8c01f11432e8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_85bc8c01f11432e8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_85bc8c01f11432e8)]
    fn rust_85bc8c01f11432e8(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_85bc8c01f11432e8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_85bc8c01f11432e8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_85BC8C01F11432E8,
        GROUP_NAME,
        "count_rust_img_85bc8c01f11432e8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_85bc8c01f11432e8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_85bc8c01f11432e8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_85bc8c01f11432e8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_85bc8c01f11432e8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_85bc8c01f11432e8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_85bc8c01f11432e8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_85bc8c01f11432e8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_85bc8c01f11432e8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_85bc8c01f11432e8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_85bc8c01f11432e8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_85bc8c01f11432e8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_85bc8c01f11432e8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_85bc8c01f11432e8)]
    fn reference_85bc8c01f11432e8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_85bc8c01f11432e8"
        );
        std::hint::black_box(result)
    }
    fn setup_native_75d97293772fd617(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_75D97293772FD617,
        GROUP_NAME,
        "count_dotnet_tmdb_id_tmdbid_d_75d97293772fd617"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_75d97293772fd617)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_75d97293772fd617)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_75d97293772fd617)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_75d97293772fd617)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_75d97293772fd617)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_75d97293772fd617)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_75d97293772fd617)]
    #[bench::zero_run(args = (7usize), setup = setup_native_75d97293772fd617)]
    #[bench::space_run(args = (8usize), setup = setup_native_75d97293772fd617)]
    #[bench::newline_run(args = (9usize), setup = setup_native_75d97293772fd617)]
    #[bench::alternating(args = (10usize), setup = setup_native_75d97293772fd617)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_75d97293772fd617)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_75d97293772fd617)]
    fn native_75d97293772fd617(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_75d97293772fd617"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_75d97293772fd617(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_75D97293772FD617,
        GROUP_NAME,
        "count_rust_tmdb_id_tmdbid_d_75d97293772fd617"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_75d97293772fd617)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_75d97293772fd617)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_75d97293772fd617)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_75d97293772fd617)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_75d97293772fd617)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_75d97293772fd617)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_75d97293772fd617)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_75d97293772fd617)]
    #[bench::space_run(args = (8usize), setup = setup_rust_75d97293772fd617)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_75d97293772fd617)]
    #[bench::alternating(args = (10usize), setup = setup_rust_75d97293772fd617)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_75d97293772fd617)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_75d97293772fd617)]
    fn rust_75d97293772fd617(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_75d97293772fd617"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_75d97293772fd617(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_75D97293772FD617,
        GROUP_NAME,
        "count_rust_tmdb_id_tmdbid_d_75d97293772fd617"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_75d97293772fd617)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_75d97293772fd617)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_75d97293772fd617)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_75d97293772fd617)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_75d97293772fd617)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_75d97293772fd617)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_75d97293772fd617)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_75d97293772fd617)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_75d97293772fd617)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_75d97293772fd617)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_75d97293772fd617)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_75d97293772fd617)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_75d97293772fd617)]
    fn reference_75d97293772fd617(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_75d97293772fd617"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2032205c1e330cbd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2032205C1E330CBD,
        GROUP_NAME,
        "count_rust_synotoken_s_s_token_2032205c1e330cbd"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2032205c1e330cbd)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2032205c1e330cbd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2032205c1e330cbd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2032205c1e330cbd)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2032205c1e330cbd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2032205c1e330cbd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2032205c1e330cbd)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2032205c1e330cbd)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2032205c1e330cbd)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2032205c1e330cbd)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2032205c1e330cbd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2032205c1e330cbd)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2032205c1e330cbd)]
    fn rust_2032205c1e330cbd(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2032205c1e330cbd"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2032205c1e330cbd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2032205C1E330CBD,
        GROUP_NAME,
        "count_rust_synotoken_s_s_token_2032205c1e330cbd"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2032205c1e330cbd)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2032205c1e330cbd)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2032205c1e330cbd)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2032205c1e330cbd)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2032205c1e330cbd)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2032205c1e330cbd)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2032205c1e330cbd)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2032205c1e330cbd)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2032205c1e330cbd)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2032205c1e330cbd)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2032205c1e330cbd)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2032205c1e330cbd)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2032205c1e330cbd)]
    fn reference_2032205c1e330cbd(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2032205c1e330cbd"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_06dc6f714bd6e906(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_06DC6F714BD6E906,
        GROUP_NAME,
        "count_rust_show_async_dialogname_dialog_06dc6f714bd6e906"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_06dc6f714bd6e906)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_06dc6f714bd6e906)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_06dc6f714bd6e906)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_06dc6f714bd6e906)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_06dc6f714bd6e906)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_06dc6f714bd6e906)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_06dc6f714bd6e906)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_06dc6f714bd6e906)]
    #[bench::space_run(args = (8usize), setup = setup_rust_06dc6f714bd6e906)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_06dc6f714bd6e906)]
    #[bench::alternating(args = (10usize), setup = setup_rust_06dc6f714bd6e906)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_06dc6f714bd6e906)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_06dc6f714bd6e906)]
    fn rust_06dc6f714bd6e906(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_06dc6f714bd6e906"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_06dc6f714bd6e906(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_06DC6F714BD6E906,
        GROUP_NAME,
        "count_rust_show_async_dialogname_dialog_06dc6f714bd6e906"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_06dc6f714bd6e906)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_06dc6f714bd6e906)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_06dc6f714bd6e906)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_06dc6f714bd6e906)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_06dc6f714bd6e906)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_06dc6f714bd6e906)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_06dc6f714bd6e906)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_06dc6f714bd6e906)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_06dc6f714bd6e906)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_06dc6f714bd6e906)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_06dc6f714bd6e906)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_06dc6f714bd6e906)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_06dc6f714bd6e906)]
    fn reference_06dc6f714bd6e906(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_06dc6f714bd6e906"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_193429109cf62895(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_193429109CF62895,
        GROUP_NAME,
        "count_rust_https_s_193429109cf62895"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_193429109cf62895)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_193429109cf62895)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_193429109cf62895)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_193429109cf62895)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_193429109cf62895)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_193429109cf62895)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_193429109cf62895)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_193429109cf62895)]
    #[bench::space_run(args = (8usize), setup = setup_rust_193429109cf62895)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_193429109cf62895)]
    #[bench::alternating(args = (10usize), setup = setup_rust_193429109cf62895)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_193429109cf62895)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_193429109cf62895)]
    fn rust_193429109cf62895(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_193429109cf62895"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_193429109cf62895(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_193429109CF62895,
        GROUP_NAME,
        "count_rust_https_s_193429109cf62895"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_193429109cf62895)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_193429109cf62895)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_193429109cf62895)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_193429109cf62895)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_193429109cf62895)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_193429109cf62895)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_193429109cf62895)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_193429109cf62895)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_193429109cf62895)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_193429109cf62895)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_193429109cf62895)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_193429109cf62895)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_193429109cf62895)]
    fn reference_193429109cf62895(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_193429109cf62895"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ed7e452e7f3d1e43(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_ED7E452E7F3D1E43,
        GROUP_NAME,
        "count_rust_https_s_code_analysis_ed7e452e7f3d1e43"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ed7e452e7f3d1e43)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ed7e452e7f3d1e43)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ed7e452e7f3d1e43)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ed7e452e7f3d1e43)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ed7e452e7f3d1e43)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ed7e452e7f3d1e43)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ed7e452e7f3d1e43)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ed7e452e7f3d1e43)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ed7e452e7f3d1e43)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ed7e452e7f3d1e43)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ed7e452e7f3d1e43)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ed7e452e7f3d1e43)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ed7e452e7f3d1e43)]
    fn rust_ed7e452e7f3d1e43(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ed7e452e7f3d1e43"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ed7e452e7f3d1e43(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_ED7E452E7F3D1E43,
        GROUP_NAME,
        "count_rust_https_s_code_analysis_ed7e452e7f3d1e43"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ed7e452e7f3d1e43)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ed7e452e7f3d1e43)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ed7e452e7f3d1e43)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ed7e452e7f3d1e43)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ed7e452e7f3d1e43)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ed7e452e7f3d1e43)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ed7e452e7f3d1e43)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ed7e452e7f3d1e43)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ed7e452e7f3d1e43)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ed7e452e7f3d1e43)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ed7e452e7f3d1e43)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ed7e452e7f3d1e43)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ed7e452e7f3d1e43)]
    fn reference_ed7e452e7f3d1e43(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ed7e452e7f3d1e43"
        );
        std::hint::black_box(result)
    }
    fn setup_native_48792fd1b67b3f91(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_48792FD1B67B3F91,
        GROUP_NAME,
        "count_dotnet_action_s_actiontime_d_48792fd1b67b3f91"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_48792fd1b67b3f91)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_48792fd1b67b3f91)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_48792fd1b67b3f91)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_48792fd1b67b3f91)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_48792fd1b67b3f91)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_48792fd1b67b3f91)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_48792fd1b67b3f91)]
    #[bench::zero_run(args = (7usize), setup = setup_native_48792fd1b67b3f91)]
    #[bench::space_run(args = (8usize), setup = setup_native_48792fd1b67b3f91)]
    #[bench::newline_run(args = (9usize), setup = setup_native_48792fd1b67b3f91)]
    #[bench::alternating(args = (10usize), setup = setup_native_48792fd1b67b3f91)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_48792fd1b67b3f91)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_48792fd1b67b3f91)]
    fn native_48792fd1b67b3f91(input: support::Input) -> usize {
        let result = native_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_48792fd1b67b3f91"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_48792fd1b67b3f91(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_48792FD1B67B3F91,
        GROUP_NAME,
        "count_rust_action_s_actiontime_d_48792fd1b67b3f91"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_48792fd1b67b3f91)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_48792fd1b67b3f91)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_48792fd1b67b3f91)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_48792fd1b67b3f91)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_48792fd1b67b3f91)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_48792fd1b67b3f91)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_48792fd1b67b3f91)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_48792fd1b67b3f91)]
    #[bench::space_run(args = (8usize), setup = setup_rust_48792fd1b67b3f91)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_48792fd1b67b3f91)]
    #[bench::alternating(args = (10usize), setup = setup_rust_48792fd1b67b3f91)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_48792fd1b67b3f91)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_48792fd1b67b3f91)]
    fn rust_48792fd1b67b3f91(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_48792fd1b67b3f91"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_48792fd1b67b3f91(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_48792FD1B67B3F91,
        GROUP_NAME,
        "count_rust_action_s_actiontime_d_48792fd1b67b3f91"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_48792fd1b67b3f91)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_48792fd1b67b3f91)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_48792fd1b67b3f91)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_48792fd1b67b3f91)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_48792fd1b67b3f91)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_48792fd1b67b3f91)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_48792fd1b67b3f91)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_48792fd1b67b3f91)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_48792fd1b67b3f91)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_48792fd1b67b3f91)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_48792fd1b67b3f91)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_48792fd1b67b3f91)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_48792fd1b67b3f91)]
    fn reference_48792fd1b67b3f91(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_48792fd1b67b3f91"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4e8ad396bcc47886(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_4E8AD396BCC47886, GROUP_NAME, "count_rust_img_s_4e8ad396bcc47886")]
    #[bench::empty(args = (0usize), setup = setup_rust_4e8ad396bcc47886)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4e8ad396bcc47886)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4e8ad396bcc47886)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4e8ad396bcc47886)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4e8ad396bcc47886)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4e8ad396bcc47886)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4e8ad396bcc47886)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4e8ad396bcc47886)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4e8ad396bcc47886)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4e8ad396bcc47886)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4e8ad396bcc47886)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4e8ad396bcc47886)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4e8ad396bcc47886)]
    fn rust_4e8ad396bcc47886(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4e8ad396bcc47886"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4e8ad396bcc47886(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4E8AD396BCC47886,
        GROUP_NAME,
        "count_rust_img_s_4e8ad396bcc47886"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4e8ad396bcc47886)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4e8ad396bcc47886)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4e8ad396bcc47886)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4e8ad396bcc47886)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4e8ad396bcc47886)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4e8ad396bcc47886)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4e8ad396bcc47886)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4e8ad396bcc47886)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4e8ad396bcc47886)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4e8ad396bcc47886)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4e8ad396bcc47886)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4e8ad396bcc47886)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4e8ad396bcc47886)]
    fn reference_4e8ad396bcc47886(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4e8ad396bcc47886"
        );
        std::hint::black_box(result)
    }
    fn setup_native_03d2745a8355568b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_03D2745A8355568B,
        GROUP_NAME,
        "count_dotnet_n_s_s_s_03d2745a8355568b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_03d2745a8355568b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_03d2745a8355568b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_03d2745a8355568b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_03d2745a8355568b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_03d2745a8355568b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_03d2745a8355568b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_03d2745a8355568b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_03d2745a8355568b)]
    #[bench::space_run(args = (8usize), setup = setup_native_03d2745a8355568b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_03d2745a8355568b)]
    #[bench::alternating(args = (10usize), setup = setup_native_03d2745a8355568b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_03d2745a8355568b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_03d2745a8355568b)]
    fn native_03d2745a8355568b(input: support::Input) -> usize {
        let result = native_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_03d2745a8355568b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_03d2745a8355568b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_03D2745A8355568B,
        GROUP_NAME,
        "count_rust_n_s_s_s_03d2745a8355568b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_03d2745a8355568b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_03d2745a8355568b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_03d2745a8355568b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_03d2745a8355568b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_03d2745a8355568b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_03d2745a8355568b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_03d2745a8355568b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_03d2745a8355568b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_03d2745a8355568b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_03d2745a8355568b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_03d2745a8355568b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_03d2745a8355568b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_03d2745a8355568b)]
    fn rust_03d2745a8355568b(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_03d2745a8355568b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_03d2745a8355568b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_03D2745A8355568B,
        GROUP_NAME,
        "count_rust_n_s_s_s_03d2745a8355568b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_03d2745a8355568b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_03d2745a8355568b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_03d2745a8355568b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_03d2745a8355568b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_03d2745a8355568b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_03d2745a8355568b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_03d2745a8355568b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_03d2745a8355568b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_03d2745a8355568b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_03d2745a8355568b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_03d2745a8355568b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_03d2745a8355568b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_03d2745a8355568b)]
    fn reference_03d2745a8355568b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_03d2745a8355568b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_31217d87f11da9e2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_31217D87F11DA9E2,
        GROUP_NAME,
        "count_dotnet_n_s_s_s_31217d87f11da9e2"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_31217d87f11da9e2)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_31217d87f11da9e2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_31217d87f11da9e2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_31217d87f11da9e2)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_31217d87f11da9e2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_31217d87f11da9e2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_31217d87f11da9e2)]
    #[bench::zero_run(args = (7usize), setup = setup_native_31217d87f11da9e2)]
    #[bench::space_run(args = (8usize), setup = setup_native_31217d87f11da9e2)]
    #[bench::newline_run(args = (9usize), setup = setup_native_31217d87f11da9e2)]
    #[bench::alternating(args = (10usize), setup = setup_native_31217d87f11da9e2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_31217d87f11da9e2)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_31217d87f11da9e2)]
    fn native_31217d87f11da9e2(input: support::Input) -> usize {
        let result = native_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_31217d87f11da9e2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_31217d87f11da9e2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_31217D87F11DA9E2,
        GROUP_NAME,
        "count_rust_n_s_s_s_31217d87f11da9e2"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_31217d87f11da9e2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_31217d87f11da9e2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_31217d87f11da9e2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_31217d87f11da9e2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_31217d87f11da9e2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_31217d87f11da9e2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_31217d87f11da9e2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_31217d87f11da9e2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_31217d87f11da9e2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_31217d87f11da9e2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_31217d87f11da9e2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_31217d87f11da9e2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_31217d87f11da9e2)]
    fn rust_31217d87f11da9e2(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_31217d87f11da9e2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_31217d87f11da9e2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_31217D87F11DA9E2,
        GROUP_NAME,
        "count_rust_n_s_s_s_31217d87f11da9e2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_31217d87f11da9e2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_31217d87f11da9e2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_31217d87f11da9e2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_31217d87f11da9e2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_31217d87f11da9e2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_31217d87f11da9e2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_31217d87f11da9e2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_31217d87f11da9e2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_31217d87f11da9e2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_31217d87f11da9e2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_31217d87f11da9e2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_31217d87f11da9e2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_31217d87f11da9e2)]
    fn reference_31217d87f11da9e2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_31217d87f11da9e2"
        );
        std::hint::black_box(result)
    }
    fn setup_native_8da6f7fe8182b210(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_8DA6F7FE8182B210,
        GROUP_NAME,
        "count_dotnet_n_s_s_s_8da6f7fe8182b210"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_8da6f7fe8182b210)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_8da6f7fe8182b210)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_8da6f7fe8182b210)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_8da6f7fe8182b210)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_8da6f7fe8182b210)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_8da6f7fe8182b210)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_8da6f7fe8182b210)]
    #[bench::zero_run(args = (7usize), setup = setup_native_8da6f7fe8182b210)]
    #[bench::space_run(args = (8usize), setup = setup_native_8da6f7fe8182b210)]
    #[bench::newline_run(args = (9usize), setup = setup_native_8da6f7fe8182b210)]
    #[bench::alternating(args = (10usize), setup = setup_native_8da6f7fe8182b210)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_8da6f7fe8182b210)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_8da6f7fe8182b210)]
    fn native_8da6f7fe8182b210(input: support::Input) -> usize {
        let result = native_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_8da6f7fe8182b210"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8da6f7fe8182b210(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8DA6F7FE8182B210,
        GROUP_NAME,
        "count_rust_n_s_s_s_8da6f7fe8182b210"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8da6f7fe8182b210)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8da6f7fe8182b210)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8da6f7fe8182b210)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8da6f7fe8182b210)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8da6f7fe8182b210)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8da6f7fe8182b210)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8da6f7fe8182b210)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8da6f7fe8182b210)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8da6f7fe8182b210)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8da6f7fe8182b210)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8da6f7fe8182b210)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8da6f7fe8182b210)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8da6f7fe8182b210)]
    fn rust_8da6f7fe8182b210(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8da6f7fe8182b210"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8da6f7fe8182b210(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8DA6F7FE8182B210,
        GROUP_NAME,
        "count_rust_n_s_s_s_8da6f7fe8182b210"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8da6f7fe8182b210)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8da6f7fe8182b210)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8da6f7fe8182b210)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8da6f7fe8182b210)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8da6f7fe8182b210)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8da6f7fe8182b210)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8da6f7fe8182b210)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8da6f7fe8182b210)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8da6f7fe8182b210)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8da6f7fe8182b210)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8da6f7fe8182b210)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8da6f7fe8182b210)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8da6f7fe8182b210)]
    fn reference_8da6f7fe8182b210(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8da6f7fe8182b210"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f8499d6779fdb321(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F8499D6779FDB321,
        GROUP_NAME,
        "count_rust_quality_size_f8499d6779fdb321"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f8499d6779fdb321)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f8499d6779fdb321)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f8499d6779fdb321)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f8499d6779fdb321)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f8499d6779fdb321)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f8499d6779fdb321)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f8499d6779fdb321)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f8499d6779fdb321)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f8499d6779fdb321)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f8499d6779fdb321)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f8499d6779fdb321)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f8499d6779fdb321)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f8499d6779fdb321)]
    fn rust_f8499d6779fdb321(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f8499d6779fdb321"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f8499d6779fdb321(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F8499D6779FDB321,
        GROUP_NAME,
        "count_rust_quality_size_f8499d6779fdb321"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f8499d6779fdb321)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f8499d6779fdb321)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f8499d6779fdb321)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f8499d6779fdb321)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f8499d6779fdb321)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f8499d6779fdb321)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f8499d6779fdb321)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f8499d6779fdb321)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f8499d6779fdb321)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f8499d6779fdb321)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f8499d6779fdb321)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f8499d6779fdb321)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f8499d6779fdb321)]
    fn reference_f8499d6779fdb321(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f8499d6779fdb321"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b1184da3085af016(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B1184DA3085AF016,
        GROUP_NAME,
        "count_dotnet_s_s_d_b1184da3085af016"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b1184da3085af016)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b1184da3085af016)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b1184da3085af016)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b1184da3085af016)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b1184da3085af016)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b1184da3085af016)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b1184da3085af016)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b1184da3085af016)]
    #[bench::space_run(args = (8usize), setup = setup_native_b1184da3085af016)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b1184da3085af016)]
    #[bench::alternating(args = (10usize), setup = setup_native_b1184da3085af016)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b1184da3085af016)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b1184da3085af016)]
    fn native_b1184da3085af016(input: support::Input) -> usize {
        let result = native_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b1184da3085af016"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b1184da3085af016(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_B1184DA3085AF016, GROUP_NAME, "count_rust_s_s_d_b1184da3085af016")]
    #[bench::empty(args = (0usize), setup = setup_rust_b1184da3085af016)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b1184da3085af016)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b1184da3085af016)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b1184da3085af016)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b1184da3085af016)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b1184da3085af016)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b1184da3085af016)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b1184da3085af016)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b1184da3085af016)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b1184da3085af016)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b1184da3085af016)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b1184da3085af016)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b1184da3085af016)]
    fn rust_b1184da3085af016(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b1184da3085af016"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b1184da3085af016(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B1184DA3085AF016,
        GROUP_NAME,
        "count_rust_s_s_d_b1184da3085af016"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b1184da3085af016)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b1184da3085af016)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b1184da3085af016)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b1184da3085af016)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b1184da3085af016)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b1184da3085af016)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b1184da3085af016)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b1184da3085af016)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b1184da3085af016)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b1184da3085af016)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b1184da3085af016)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b1184da3085af016)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b1184da3085af016)]
    fn reference_b1184da3085af016(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b1184da3085af016"
        );
        std::hint::black_box(result)
    }
    fn setup_native_4627e38ada83eb38(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_4627E38ADA83EB38, GROUP_NAME, "count_dotnet_d_4627e38ada83eb38")]
    #[bench::empty(args = (0usize), setup = setup_native_4627e38ada83eb38)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_4627e38ada83eb38)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_4627e38ada83eb38)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_4627e38ada83eb38)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_4627e38ada83eb38)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_4627e38ada83eb38)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_4627e38ada83eb38)]
    #[bench::zero_run(args = (7usize), setup = setup_native_4627e38ada83eb38)]
    #[bench::space_run(args = (8usize), setup = setup_native_4627e38ada83eb38)]
    #[bench::newline_run(args = (9usize), setup = setup_native_4627e38ada83eb38)]
    #[bench::alternating(args = (10usize), setup = setup_native_4627e38ada83eb38)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_4627e38ada83eb38)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_4627e38ada83eb38)]
    fn native_4627e38ada83eb38(input: support::Input) -> usize {
        let result = native_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_4627e38ada83eb38"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4627e38ada83eb38(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_4627E38ADA83EB38, GROUP_NAME, "count_rust_d_4627e38ada83eb38")]
    #[bench::empty(args = (0usize), setup = setup_rust_4627e38ada83eb38)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4627e38ada83eb38)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4627e38ada83eb38)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4627e38ada83eb38)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4627e38ada83eb38)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4627e38ada83eb38)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4627e38ada83eb38)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4627e38ada83eb38)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4627e38ada83eb38)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4627e38ada83eb38)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4627e38ada83eb38)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4627e38ada83eb38)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4627e38ada83eb38)]
    fn rust_4627e38ada83eb38(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4627e38ada83eb38"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4627e38ada83eb38(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4627E38ADA83EB38,
        GROUP_NAME,
        "count_rust_d_4627e38ada83eb38"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4627e38ada83eb38)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4627e38ada83eb38)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4627e38ada83eb38)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4627e38ada83eb38)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4627e38ada83eb38)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4627e38ada83eb38)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4627e38ada83eb38)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4627e38ada83eb38)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4627e38ada83eb38)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4627e38ada83eb38)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4627e38ada83eb38)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4627e38ada83eb38)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4627e38ada83eb38)]
    fn reference_4627e38ada83eb38(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4627e38ada83eb38"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_37e379b2f778e280(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_37E379B2F778E280, GROUP_NAME, "count_rust_s_37e379b2f778e280")]
    #[bench::empty(args = (0usize), setup = setup_rust_37e379b2f778e280)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_37e379b2f778e280)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_37e379b2f778e280)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_37e379b2f778e280)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_37e379b2f778e280)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_37e379b2f778e280)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_37e379b2f778e280)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_37e379b2f778e280)]
    #[bench::space_run(args = (8usize), setup = setup_rust_37e379b2f778e280)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_37e379b2f778e280)]
    #[bench::alternating(args = (10usize), setup = setup_rust_37e379b2f778e280)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_37e379b2f778e280)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_37e379b2f778e280)]
    fn rust_37e379b2f778e280(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_37e379b2f778e280"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_37e379b2f778e280(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_37E379B2F778E280,
        GROUP_NAME,
        "count_rust_s_37e379b2f778e280"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_37e379b2f778e280)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_37e379b2f778e280)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_37e379b2f778e280)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_37e379b2f778e280)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_37e379b2f778e280)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_37e379b2f778e280)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_37e379b2f778e280)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_37e379b2f778e280)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_37e379b2f778e280)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_37e379b2f778e280)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_37e379b2f778e280)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_37e379b2f778e280)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_37e379b2f778e280)]
    fn reference_37e379b2f778e280(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_37e379b2f778e280"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3f8528b0cfaa184e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_3F8528B0CFAA184E, GROUP_NAME, "count_rust_p_l_3f8528b0cfaa184e")]
    #[bench::empty(args = (0usize), setup = setup_rust_3f8528b0cfaa184e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3f8528b0cfaa184e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3f8528b0cfaa184e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3f8528b0cfaa184e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3f8528b0cfaa184e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3f8528b0cfaa184e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3f8528b0cfaa184e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3f8528b0cfaa184e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3f8528b0cfaa184e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3f8528b0cfaa184e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3f8528b0cfaa184e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3f8528b0cfaa184e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3f8528b0cfaa184e)]
    fn rust_3f8528b0cfaa184e(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3f8528b0cfaa184e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3f8528b0cfaa184e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3F8528B0CFAA184E,
        GROUP_NAME,
        "count_rust_p_l_3f8528b0cfaa184e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3f8528b0cfaa184e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3f8528b0cfaa184e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3f8528b0cfaa184e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3f8528b0cfaa184e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3f8528b0cfaa184e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3f8528b0cfaa184e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3f8528b0cfaa184e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3f8528b0cfaa184e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3f8528b0cfaa184e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3f8528b0cfaa184e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3f8528b0cfaa184e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3f8528b0cfaa184e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3f8528b0cfaa184e)]
    fn reference_3f8528b0cfaa184e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3f8528b0cfaa184e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_46b0384d5ad4c31a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_46B0384D5AD4C31A, GROUP_NAME, "count_rust_p_pd_46b0384d5ad4c31a")]
    #[bench::empty(args = (0usize), setup = setup_rust_46b0384d5ad4c31a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_46b0384d5ad4c31a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_46b0384d5ad4c31a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_46b0384d5ad4c31a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_46b0384d5ad4c31a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_46b0384d5ad4c31a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_46b0384d5ad4c31a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_46b0384d5ad4c31a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_46b0384d5ad4c31a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_46b0384d5ad4c31a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_46b0384d5ad4c31a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_46b0384d5ad4c31a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_46b0384d5ad4c31a)]
    fn rust_46b0384d5ad4c31a(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_46b0384d5ad4c31a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_46b0384d5ad4c31a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_46B0384D5AD4C31A,
        GROUP_NAME,
        "count_rust_p_pd_46b0384d5ad4c31a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_46b0384d5ad4c31a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_46b0384d5ad4c31a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_46b0384d5ad4c31a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_46b0384d5ad4c31a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_46b0384d5ad4c31a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_46b0384d5ad4c31a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_46b0384d5ad4c31a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_46b0384d5ad4c31a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_46b0384d5ad4c31a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_46b0384d5ad4c31a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_46b0384d5ad4c31a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_46b0384d5ad4c31a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_46b0384d5ad4c31a)]
    fn reference_46b0384d5ad4c31a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_46b0384d5ad4c31a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_696d8f6e2b95457b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_696D8F6E2B95457B,
        GROUP_NAME,
        "count_rust_0_9a_za_z_696d8f6e2b95457b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_696d8f6e2b95457b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_696d8f6e2b95457b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_696d8f6e2b95457b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_696d8f6e2b95457b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_696d8f6e2b95457b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_696d8f6e2b95457b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_696d8f6e2b95457b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_696d8f6e2b95457b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_696d8f6e2b95457b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_696d8f6e2b95457b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_696d8f6e2b95457b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_696d8f6e2b95457b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_696d8f6e2b95457b)]
    fn rust_696d8f6e2b95457b(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_696d8f6e2b95457b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_696d8f6e2b95457b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_696D8F6E2B95457B,
        GROUP_NAME,
        "count_rust_0_9a_za_z_696d8f6e2b95457b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_696d8f6e2b95457b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_696d8f6e2b95457b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_696d8f6e2b95457b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_696d8f6e2b95457b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_696d8f6e2b95457b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_696d8f6e2b95457b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_696d8f6e2b95457b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_696d8f6e2b95457b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_696d8f6e2b95457b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_696d8f6e2b95457b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_696d8f6e2b95457b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_696d8f6e2b95457b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_696d8f6e2b95457b)]
    fn reference_696d8f6e2b95457b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_696d8f6e2b95457b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_78d36cc2822a2a3e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_78D36CC2822A2A3E,
        GROUP_NAME,
        "count_rust_a_za_z0_9_78d36cc2822a2a3e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_78d36cc2822a2a3e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_78d36cc2822a2a3e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_78d36cc2822a2a3e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_78d36cc2822a2a3e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_78d36cc2822a2a3e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_78d36cc2822a2a3e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_78d36cc2822a2a3e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_78d36cc2822a2a3e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_78d36cc2822a2a3e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_78d36cc2822a2a3e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_78d36cc2822a2a3e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_78d36cc2822a2a3e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_78d36cc2822a2a3e)]
    fn rust_78d36cc2822a2a3e(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_78d36cc2822a2a3e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_78d36cc2822a2a3e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_78D36CC2822A2A3E,
        GROUP_NAME,
        "count_rust_a_za_z0_9_78d36cc2822a2a3e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_78d36cc2822a2a3e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_78d36cc2822a2a3e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_78d36cc2822a2a3e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_78d36cc2822a2a3e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_78d36cc2822a2a3e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_78d36cc2822a2a3e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_78d36cc2822a2a3e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_78d36cc2822a2a3e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_78d36cc2822a2a3e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_78d36cc2822a2a3e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_78d36cc2822a2a3e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_78d36cc2822a2a3e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_78d36cc2822a2a3e)]
    fn reference_78d36cc2822a2a3e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_78d36cc2822a2a3e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8394e1e327e5889c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8394E1E327E5889C,
        GROUP_NAME,
        "count_rust_a_za_z0_9_8394e1e327e5889c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8394e1e327e5889c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8394e1e327e5889c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8394e1e327e5889c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8394e1e327e5889c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8394e1e327e5889c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8394e1e327e5889c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8394e1e327e5889c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8394e1e327e5889c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8394e1e327e5889c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8394e1e327e5889c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8394e1e327e5889c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8394e1e327e5889c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8394e1e327e5889c)]
    fn rust_8394e1e327e5889c(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8394e1e327e5889c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8394e1e327e5889c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8394E1E327E5889C,
        GROUP_NAME,
        "count_rust_a_za_z0_9_8394e1e327e5889c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8394e1e327e5889c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8394e1e327e5889c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8394e1e327e5889c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8394e1e327e5889c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8394e1e327e5889c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8394e1e327e5889c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8394e1e327e5889c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8394e1e327e5889c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8394e1e327e5889c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8394e1e327e5889c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8394e1e327e5889c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8394e1e327e5889c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8394e1e327e5889c)]
    fn reference_8394e1e327e5889c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8394e1e327e5889c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a3948a401eb040d4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A3948A401EB040D4,
        GROUP_NAME,
        "count_rust_a_za_z_0_a3948a401eb040d4"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a3948a401eb040d4)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a3948a401eb040d4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a3948a401eb040d4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a3948a401eb040d4)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a3948a401eb040d4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a3948a401eb040d4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a3948a401eb040d4)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a3948a401eb040d4)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a3948a401eb040d4)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a3948a401eb040d4)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a3948a401eb040d4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a3948a401eb040d4)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a3948a401eb040d4)]
    fn rust_a3948a401eb040d4(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a3948a401eb040d4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a3948a401eb040d4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A3948A401EB040D4,
        GROUP_NAME,
        "count_rust_a_za_z_0_a3948a401eb040d4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a3948a401eb040d4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a3948a401eb040d4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a3948a401eb040d4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a3948a401eb040d4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a3948a401eb040d4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a3948a401eb040d4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a3948a401eb040d4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a3948a401eb040d4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a3948a401eb040d4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a3948a401eb040d4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a3948a401eb040d4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a3948a401eb040d4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a3948a401eb040d4)]
    fn reference_a3948a401eb040d4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a3948a401eb040d4"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_aa497172bbbfeea0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_AA497172BBBFEEA0,
        GROUP_NAME,
        "count_rust_u0000_u007f_aa497172bbbfeea0"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_aa497172bbbfeea0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_aa497172bbbfeea0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_aa497172bbbfeea0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_aa497172bbbfeea0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_aa497172bbbfeea0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_aa497172bbbfeea0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_aa497172bbbfeea0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_aa497172bbbfeea0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_aa497172bbbfeea0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_aa497172bbbfeea0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_aa497172bbbfeea0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_aa497172bbbfeea0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_aa497172bbbfeea0)]
    fn rust_aa497172bbbfeea0(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_aa497172bbbfeea0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_aa497172bbbfeea0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_AA497172BBBFEEA0,
        GROUP_NAME,
        "count_rust_u0000_u007f_aa497172bbbfeea0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_aa497172bbbfeea0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_aa497172bbbfeea0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_aa497172bbbfeea0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_aa497172bbbfeea0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_aa497172bbbfeea0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_aa497172bbbfeea0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_aa497172bbbfeea0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_aa497172bbbfeea0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_aa497172bbbfeea0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_aa497172bbbfeea0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_aa497172bbbfeea0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_aa497172bbbfeea0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_aa497172bbbfeea0)]
    fn reference_aa497172bbbfeea0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_aa497172bbbfeea0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ae963615d6ca5ea5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_AE963615D6CA5EA5, GROUP_NAME, "count_rust_s_ae963615d6ca5ea5")]
    #[bench::empty(args = (0usize), setup = setup_rust_ae963615d6ca5ea5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ae963615d6ca5ea5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ae963615d6ca5ea5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ae963615d6ca5ea5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ae963615d6ca5ea5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ae963615d6ca5ea5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ae963615d6ca5ea5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ae963615d6ca5ea5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ae963615d6ca5ea5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ae963615d6ca5ea5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ae963615d6ca5ea5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ae963615d6ca5ea5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ae963615d6ca5ea5)]
    fn rust_ae963615d6ca5ea5(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ae963615d6ca5ea5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ae963615d6ca5ea5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_AE963615D6CA5EA5,
        GROUP_NAME,
        "count_rust_s_ae963615d6ca5ea5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ae963615d6ca5ea5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ae963615d6ca5ea5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ae963615d6ca5ea5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ae963615d6ca5ea5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ae963615d6ca5ea5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ae963615d6ca5ea5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ae963615d6ca5ea5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ae963615d6ca5ea5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ae963615d6ca5ea5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ae963615d6ca5ea5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ae963615d6ca5ea5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ae963615d6ca5ea5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ae963615d6ca5ea5)]
    fn reference_ae963615d6ca5ea5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ae963615d6ca5ea5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c51c321d2f3e9bd0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C51C321D2F3E9BD0,
        GROUP_NAME,
        "count_rust_u0001_u00ff_c51c321d2f3e9bd0"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c51c321d2f3e9bd0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c51c321d2f3e9bd0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c51c321d2f3e9bd0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c51c321d2f3e9bd0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c51c321d2f3e9bd0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c51c321d2f3e9bd0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c51c321d2f3e9bd0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c51c321d2f3e9bd0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c51c321d2f3e9bd0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c51c321d2f3e9bd0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c51c321d2f3e9bd0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c51c321d2f3e9bd0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c51c321d2f3e9bd0)]
    fn rust_c51c321d2f3e9bd0(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c51c321d2f3e9bd0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c51c321d2f3e9bd0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C51C321D2F3E9BD0,
        GROUP_NAME,
        "count_rust_u0001_u00ff_c51c321d2f3e9bd0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c51c321d2f3e9bd0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c51c321d2f3e9bd0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c51c321d2f3e9bd0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c51c321d2f3e9bd0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c51c321d2f3e9bd0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c51c321d2f3e9bd0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c51c321d2f3e9bd0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c51c321d2f3e9bd0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c51c321d2f3e9bd0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c51c321d2f3e9bd0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c51c321d2f3e9bd0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c51c321d2f3e9bd0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c51c321d2f3e9bd0)]
    fn reference_c51c321d2f3e9bd0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c51c321d2f3e9bd0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d8bf07c75af35f5b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D8BF07C75AF35F5B,
        GROUP_NAME,
        "count_rust_a_za_z0_9_d8bf07c75af35f5b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d8bf07c75af35f5b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d8bf07c75af35f5b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d8bf07c75af35f5b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d8bf07c75af35f5b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d8bf07c75af35f5b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d8bf07c75af35f5b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d8bf07c75af35f5b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d8bf07c75af35f5b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d8bf07c75af35f5b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d8bf07c75af35f5b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d8bf07c75af35f5b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d8bf07c75af35f5b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d8bf07c75af35f5b)]
    fn rust_d8bf07c75af35f5b(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d8bf07c75af35f5b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d8bf07c75af35f5b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D8BF07C75AF35F5B,
        GROUP_NAME,
        "count_rust_a_za_z0_9_d8bf07c75af35f5b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d8bf07c75af35f5b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d8bf07c75af35f5b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d8bf07c75af35f5b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d8bf07c75af35f5b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d8bf07c75af35f5b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d8bf07c75af35f5b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d8bf07c75af35f5b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d8bf07c75af35f5b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d8bf07c75af35f5b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d8bf07c75af35f5b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d8bf07c75af35f5b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d8bf07c75af35f5b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d8bf07c75af35f5b)]
    fn reference_d8bf07c75af35f5b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d8bf07c75af35f5b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a18e06649b62f3b9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_A18E06649B62F3B9, GROUP_NAME, "count_rust_0_8_a18e06649b62f3b9")]
    #[bench::empty(args = (0usize), setup = setup_rust_a18e06649b62f3b9)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a18e06649b62f3b9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a18e06649b62f3b9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a18e06649b62f3b9)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a18e06649b62f3b9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a18e06649b62f3b9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a18e06649b62f3b9)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a18e06649b62f3b9)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a18e06649b62f3b9)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a18e06649b62f3b9)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a18e06649b62f3b9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a18e06649b62f3b9)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a18e06649b62f3b9)]
    fn rust_a18e06649b62f3b9(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a18e06649b62f3b9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a18e06649b62f3b9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A18E06649B62F3B9,
        GROUP_NAME,
        "count_rust_0_8_a18e06649b62f3b9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a18e06649b62f3b9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a18e06649b62f3b9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a18e06649b62f3b9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a18e06649b62f3b9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a18e06649b62f3b9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a18e06649b62f3b9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a18e06649b62f3b9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a18e06649b62f3b9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a18e06649b62f3b9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a18e06649b62f3b9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a18e06649b62f3b9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a18e06649b62f3b9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a18e06649b62f3b9)]
    fn reference_a18e06649b62f3b9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a18e06649b62f3b9"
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
                criterion::BenchmarkId::new(RUST_5699C1726B9ED124.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5699c1726b9ed124(regime);
                    bencher.iter(|| rust_5699c1726b9ed124(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5699C1726B9ED124.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5699c1726b9ed124(regime);
                    bencher.iter(|| reference_5699c1726b9ed124(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6F4F6DC302918304.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6f4f6dc302918304(regime);
                    bencher.iter(|| rust_6f4f6dc302918304(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6F4F6DC302918304.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6f4f6dc302918304(regime);
                    bencher.iter(|| reference_6f4f6dc302918304(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A7BE8F73594CA7E3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a7be8f73594ca7e3(regime);
                    bencher.iter(|| rust_a7be8f73594ca7e3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A7BE8F73594CA7E3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a7be8f73594ca7e3(regime);
                    bencher.iter(|| reference_a7be8f73594ca7e3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_85BC8C01F11432E8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_85bc8c01f11432e8(regime);
                    bencher.iter(|| rust_85bc8c01f11432e8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_85BC8C01F11432E8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_85bc8c01f11432e8(regime);
                    bencher.iter(|| reference_85bc8c01f11432e8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_75D97293772FD617.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_75d97293772fd617(regime);
                    bencher.iter(|| native_75d97293772fd617(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_75D97293772FD617.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_75d97293772fd617(regime);
                    bencher.iter(|| rust_75d97293772fd617(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_75D97293772FD617.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_75d97293772fd617(regime);
                    bencher.iter(|| reference_75d97293772fd617(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2032205C1E330CBD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2032205c1e330cbd(regime);
                    bencher.iter(|| rust_2032205c1e330cbd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2032205C1E330CBD.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2032205c1e330cbd(regime);
                    bencher.iter(|| reference_2032205c1e330cbd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_06DC6F714BD6E906.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_06dc6f714bd6e906(regime);
                    bencher.iter(|| rust_06dc6f714bd6e906(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_06DC6F714BD6E906.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_06dc6f714bd6e906(regime);
                    bencher.iter(|| reference_06dc6f714bd6e906(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_193429109CF62895.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_193429109cf62895(regime);
                    bencher.iter(|| rust_193429109cf62895(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_193429109CF62895.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_193429109cf62895(regime);
                    bencher.iter(|| reference_193429109cf62895(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_ED7E452E7F3D1E43.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ed7e452e7f3d1e43(regime);
                    bencher.iter(|| rust_ed7e452e7f3d1e43(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_ED7E452E7F3D1E43.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ed7e452e7f3d1e43(regime);
                    bencher.iter(|| reference_ed7e452e7f3d1e43(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_48792FD1B67B3F91.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_48792fd1b67b3f91(regime);
                    bencher.iter(|| native_48792fd1b67b3f91(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_48792FD1B67B3F91.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_48792fd1b67b3f91(regime);
                    bencher.iter(|| rust_48792fd1b67b3f91(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_48792FD1B67B3F91.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_48792fd1b67b3f91(regime);
                    bencher.iter(|| reference_48792fd1b67b3f91(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4E8AD396BCC47886.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4e8ad396bcc47886(regime);
                    bencher.iter(|| rust_4e8ad396bcc47886(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4E8AD396BCC47886.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4e8ad396bcc47886(regime);
                    bencher.iter(|| reference_4e8ad396bcc47886(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_03D2745A8355568B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_03d2745a8355568b(regime);
                    bencher.iter(|| native_03d2745a8355568b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_03D2745A8355568B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_03d2745a8355568b(regime);
                    bencher.iter(|| rust_03d2745a8355568b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_03D2745A8355568B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_03d2745a8355568b(regime);
                    bencher.iter(|| reference_03d2745a8355568b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_31217D87F11DA9E2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_31217d87f11da9e2(regime);
                    bencher.iter(|| native_31217d87f11da9e2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_31217D87F11DA9E2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_31217d87f11da9e2(regime);
                    bencher.iter(|| rust_31217d87f11da9e2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_31217D87F11DA9E2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_31217d87f11da9e2(regime);
                    bencher.iter(|| reference_31217d87f11da9e2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_8DA6F7FE8182B210.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_8da6f7fe8182b210(regime);
                    bencher.iter(|| native_8da6f7fe8182b210(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8DA6F7FE8182B210.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8da6f7fe8182b210(regime);
                    bencher.iter(|| rust_8da6f7fe8182b210(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8DA6F7FE8182B210.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8da6f7fe8182b210(regime);
                    bencher.iter(|| reference_8da6f7fe8182b210(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F8499D6779FDB321.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f8499d6779fdb321(regime);
                    bencher.iter(|| rust_f8499d6779fdb321(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F8499D6779FDB321.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f8499d6779fdb321(regime);
                    bencher.iter(|| reference_f8499d6779fdb321(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B1184DA3085AF016.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b1184da3085af016(regime);
                    bencher.iter(|| native_b1184da3085af016(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B1184DA3085AF016.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b1184da3085af016(regime);
                    bencher.iter(|| rust_b1184da3085af016(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B1184DA3085AF016.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b1184da3085af016(regime);
                    bencher.iter(|| reference_b1184da3085af016(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_4627E38ADA83EB38.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_4627e38ada83eb38(regime);
                    bencher.iter(|| native_4627e38ada83eb38(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4627E38ADA83EB38.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4627e38ada83eb38(regime);
                    bencher.iter(|| rust_4627e38ada83eb38(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4627E38ADA83EB38.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4627e38ada83eb38(regime);
                    bencher.iter(|| reference_4627e38ada83eb38(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_37E379B2F778E280.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_37e379b2f778e280(regime);
                    bencher.iter(|| rust_37e379b2f778e280(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_37E379B2F778E280.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_37e379b2f778e280(regime);
                    bencher.iter(|| reference_37e379b2f778e280(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3F8528B0CFAA184E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3f8528b0cfaa184e(regime);
                    bencher.iter(|| rust_3f8528b0cfaa184e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3F8528B0CFAA184E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3f8528b0cfaa184e(regime);
                    bencher.iter(|| reference_3f8528b0cfaa184e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_46B0384D5AD4C31A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_46b0384d5ad4c31a(regime);
                    bencher.iter(|| rust_46b0384d5ad4c31a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_46B0384D5AD4C31A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_46b0384d5ad4c31a(regime);
                    bencher.iter(|| reference_46b0384d5ad4c31a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_696D8F6E2B95457B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_696d8f6e2b95457b(regime);
                    bencher.iter(|| rust_696d8f6e2b95457b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_696D8F6E2B95457B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_696d8f6e2b95457b(regime);
                    bencher.iter(|| reference_696d8f6e2b95457b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_78D36CC2822A2A3E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_78d36cc2822a2a3e(regime);
                    bencher.iter(|| rust_78d36cc2822a2a3e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_78D36CC2822A2A3E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_78d36cc2822a2a3e(regime);
                    bencher.iter(|| reference_78d36cc2822a2a3e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8394E1E327E5889C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8394e1e327e5889c(regime);
                    bencher.iter(|| rust_8394e1e327e5889c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8394E1E327E5889C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8394e1e327e5889c(regime);
                    bencher.iter(|| reference_8394e1e327e5889c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A3948A401EB040D4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a3948a401eb040d4(regime);
                    bencher.iter(|| rust_a3948a401eb040d4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A3948A401EB040D4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a3948a401eb040d4(regime);
                    bencher.iter(|| reference_a3948a401eb040d4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_AA497172BBBFEEA0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_aa497172bbbfeea0(regime);
                    bencher.iter(|| rust_aa497172bbbfeea0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_AA497172BBBFEEA0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_aa497172bbbfeea0(regime);
                    bencher.iter(|| reference_aa497172bbbfeea0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_AE963615D6CA5EA5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ae963615d6ca5ea5(regime);
                    bencher.iter(|| rust_ae963615d6ca5ea5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_AE963615D6CA5EA5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ae963615d6ca5ea5(regime);
                    bencher.iter(|| reference_ae963615d6ca5ea5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C51C321D2F3E9BD0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c51c321d2f3e9bd0(regime);
                    bencher.iter(|| rust_c51c321d2f3e9bd0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C51C321D2F3E9BD0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c51c321d2f3e9bd0(regime);
                    bencher.iter(|| reference_c51c321d2f3e9bd0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D8BF07C75AF35F5B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d8bf07c75af35f5b(regime);
                    bencher.iter(|| rust_d8bf07c75af35f5b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D8BF07C75AF35F5B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d8bf07c75af35f5b(regime);
                    bencher.iter(|| reference_d8bf07c75af35f5b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A18E06649B62F3B9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a18e06649b62f3b9(regime);
                    bencher.iter(|| rust_a18e06649b62f3b9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A18E06649B62F3B9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a18e06649b62f3b9(regime);
                    bencher.iter(|| reference_a18e06649b62f3b9(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [RUST_5699C1726B9ED124 , REFERENCE_5699C1726B9ED124 , RUST_6F4F6DC302918304 , REFERENCE_6F4F6DC302918304 , RUST_A7BE8F73594CA7E3 , REFERENCE_A7BE8F73594CA7E3 , RUST_85BC8C01F11432E8 , REFERENCE_85BC8C01F11432E8 , NATIVE_75D97293772FD617 , RUST_75D97293772FD617 , REFERENCE_75D97293772FD617 , RUST_2032205C1E330CBD , REFERENCE_2032205C1E330CBD , RUST_06DC6F714BD6E906 , REFERENCE_06DC6F714BD6E906 , RUST_193429109CF62895 , REFERENCE_193429109CF62895 , RUST_ED7E452E7F3D1E43 , REFERENCE_ED7E452E7F3D1E43 , NATIVE_48792FD1B67B3F91 , RUST_48792FD1B67B3F91 , REFERENCE_48792FD1B67B3F91 , RUST_4E8AD396BCC47886 , REFERENCE_4E8AD396BCC47886 , NATIVE_03D2745A8355568B , RUST_03D2745A8355568B , REFERENCE_03D2745A8355568B , NATIVE_31217D87F11DA9E2 , RUST_31217D87F11DA9E2 , REFERENCE_31217D87F11DA9E2 , NATIVE_8DA6F7FE8182B210 , RUST_8DA6F7FE8182B210 , REFERENCE_8DA6F7FE8182B210 , RUST_F8499D6779FDB321 , REFERENCE_F8499D6779FDB321 , NATIVE_B1184DA3085AF016 , RUST_B1184DA3085AF016 , REFERENCE_B1184DA3085AF016 , NATIVE_4627E38ADA83EB38 , RUST_4627E38ADA83EB38 , REFERENCE_4627E38ADA83EB38 , RUST_37E379B2F778E280 , REFERENCE_37E379B2F778E280 , RUST_3F8528B0CFAA184E , REFERENCE_3F8528B0CFAA184E , RUST_46B0384D5AD4C31A , REFERENCE_46B0384D5AD4C31A , RUST_696D8F6E2B95457B , REFERENCE_696D8F6E2B95457B , RUST_78D36CC2822A2A3E , REFERENCE_78D36CC2822A2A3E , RUST_8394E1E327E5889C , REFERENCE_8394E1E327E5889C , RUST_A3948A401EB040D4 , REFERENCE_A3948A401EB040D4 , RUST_AA497172BBBFEEA0 , REFERENCE_AA497172BBBFEEA0 , RUST_AE963615D6CA5EA5 , REFERENCE_AE963615D6CA5EA5 , RUST_C51C321D2F3E9BD0 , REFERENCE_C51C321D2F3E9BD0 , RUST_D8BF07C75AF35F5B , REFERENCE_D8BF07C75AF35F5B , RUST_A18E06649B62F3B9 , REFERENCE_A18E06649B62F3B9] , } , } ,);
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
