//! Count workloads for related dotnet expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_dotnet_repeat_unicode_anchored_001";
regexity::regex!(Native0, "^[0-9]+\\.\\t(?<name>.*)$", dialect = DotNet);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "^[0-9]+\\.\\t(?<name>.*)$", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(Native1, "^[a-z]+-[a-z\\d]+$", dialect = DotNet);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "^[a-z]+-[a-z\\d]+$", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(Native2, "^\\s+(.*)", dialect = DotNet);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, "^\\s+(.*)", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(Native3, "^[^a-zA-Z0-9_]+", dialect = DotNet);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Rust3, "^[^a-zA-Z0-9_]+", dialect = Rust);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(Native4, "^[^a-zA-Z_]+", dialect = DotNet);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Rust4, "^[^a-zA-Z_]+", dialect = Rust);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(Native5, "^[\\w\\.-]+$", dialect = DotNet);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Rust5, "^[\\w\\.-]+$", dialect = Rust);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(
    Native6,
    "^[a-zA-Z0-9\\.\\-\\s\\+\\(\\)]+$",
    dialect = DotNet
);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Rust6, "^[a-zA-Z0-9\\.\\-\\s\\+\\(\\)]+$", dialect = Rust);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(Native7, "^[\\S]+$", dialect = DotNet);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Rust7, "^[\\S]+$", dialect = Rust);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(Native8, "^\\d+\\sobjects", dialect = DotNet);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Rust8, "^\\d+\\sobjects", dialect = Rust);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(Native9, "^\\w{2,}\\:", dialect = DotNet);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Rust9, "^\\w{2,}\\:", dialect = Rust);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(Native10, "^\\s+I:\\s+(.*?)\\s+LUFS", dialect = DotNet);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Rust10, "^\\s+I:\\s+(.*?)\\s+LUFS", dialect = Rust);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(Native11, "^[^.]+\\.[^.]+$", dialect = DotNet);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Rust11, "^[^.]+\\.[^.]+$", dialect = Rust);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(Native12, "^\\w+-azurerm\\w+$", dialect = DotNet);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Rust12, "^\\w+-azurerm\\w+$", dialect = Rust);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(Native13, "^\\w+-az\\w+$", dialect = DotNet);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(Rust13, "^\\w+-az\\w+$", dialect = Rust);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(
    Native14,
    "^(\\d|[A-F]){8}-(\\d|[A-F]){4}-(\\d|[A-F]){4}-(\\d|[A-F]){4}-(\\d|[A-F]){12}$",
    dialect = DotNet
);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(
    Rust14,
    "^(\\d|[A-F]){8}-(\\d|[A-F]){4}-(\\d|[A-F]){4}-(\\d|[A-F]){4}-(\\d|[A-F]){12}$",
    dialect = Rust
);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(Native15, "^[A-Z]{11}\\d{3}$", dialect = DotNet);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Rust15, "^[A-Z]{11}\\d{3}$", dialect = Rust);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(Native16, "^[a-z]{12}\\d{3}$", dialect = DotNet);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(Rust16, "^[a-z]{12}\\d{3}$", dialect = Rust);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(
    Native17,
    "^[^\\x00-\\x1f\"\\\\/:|<>?*\\uE000-\\uF8FF]{1,255}$",
    dialect = DotNet
);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(
    Rust17,
    "^[^\\x00-\\x1f\"\\\\/:|<>?*\\uE000-\\uF8FF]{1,255}$",
    dialect = Rust
);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(Native18, "^\\d{6}_\\d{2}$", dialect = DotNet);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(Rust18, "^\\d{6}_\\d{2}$", dialect = Rust);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(Native19, "^.*?\\/\\s*", dialect = DotNet);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(Rust19, "^.*?\\/\\s*", dialect = Rust);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(Native20, "^[^\"'=;\\s\\p{Cc}]*$", dialect = DotNet);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(Rust20, "^[^\"'=;\\s\\p{Cc}]*$", dialect = Rust);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(Native21, "^\\s*(?:\\+|\\-)?[0-9]+\\s*$", dialect = DotNet);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(Rust21, "^\\s*(?:\\+|\\-)?[0-9]+\\s*$", dialect = Rust);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(
    Native22,
    "^\\s*Successfully registered URL \"(?<url>[^\"]+)\" for site.*$",
    dialect = DotNet
);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(
    Rust22,
    "^\\s*Successfully registered URL \"(?<url>[^\"]+)\" for site.*$",
    dialect = Rust
);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(Native23, "^.*\\-(.*)$", dialect = DotNet);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(Rust23, "^.*\\-(.*)$", dialect = Rust);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(
    Native24,
    "^\\s*Now listening on: (?<url>.*)$",
    dialect = DotNet
);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(Rust24, "^\\s*Now listening on: (?<url>.*)$", dialect = Rust);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(
    Native25,
    "^\\s*Debug proxy for firefox now listening on tcp://(?<url>.*)\\. And expecting firefox at port 6000\\.$",
    dialect = DotNet
);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(
    Rust25,
    "^\\s*Debug proxy for firefox now listening on tcp://(?<url>.*)\\. And expecting firefox at port 6000\\.$",
    dialect = Rust
);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(Native26, "^\\s*/(.*)/\\s*$", dialect = DotNet);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(Rust26, "^\\s*/(.*)/\\s*$", dialect = Rust);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(
    Native27,
    "^\\s*Application started\\. Press Ctrl\\+C to shut down\\.$",
    dialect = DotNet
);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(
    Rust27,
    "^\\s*Application started\\. Press Ctrl\\+C to shut down\\.$",
    dialect = Rust
);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(Native28, "^\\s*version\\s+(?<args>.*)$", dialect = DotNet);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(Rust28, "^\\s*version\\s+(?<args>.*)$", dialect = Rust);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(
    Native29,
    "^\\s*async\\s+\\([^)]*\\)\\s*=>",
    dialect = DotNet
);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(Rust29, "^\\s*async\\s+\\([^)]*\\)\\s*=>", dialect = Rust);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(Native30, "^\\s*<!--.*?-->\\s*", dialect = DotNet);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(Rust30, "^\\s*<!--.*?-->\\s*", dialect = Rust);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(Native31, "^\\s*#region\\s*(.*)$", dialect = DotNet);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(Rust31, "^\\s*#region\\s*(.*)$", dialect = Rust);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 11057usize,
        id: "035f7c19e3d112d1",
        pattern: "^[0-9]+\\.\\t(?<name>.*)$",
        engine: ".NET Regex",
        url: "https://github.com/dotnet/runtime/blob/cd254340926a9de135f596224d5d4daff12c2395/src/tasks/installer.tasks/StaticFileRegeneration/TpnSectionHeader.cs",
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
        index: 11618usize,
        id: "b0aeddcfdc47b72e",
        pattern: "^[a-z]+-[a-z\\d]+$",
        engine: ".NET Regex",
        url: "https://github.com/Azure/azure-powershell/blob/5545850085d33463c88c22c10b10d92aa20a320a/src/Accounts/Authentication/Utilities/PSNamingUtilities.cs",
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
        index: 12254usize,
        id: "63993a54553b3c2e",
        pattern: "^\\s+(.*)",
        engine: ".NET Regex",
        url: "https://github.com/fsprojects/Paket/blob/21b88e5be90334b8cce3d364ca74965147fa6aff/src/Paket.Core/PaketConfigFiles/TemplateFile.fs",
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
        index: 11402usize,
        id: "a1f1ee991e37fce7",
        pattern: "^[^a-zA-Z0-9_]+",
        engine: ".NET Regex",
        url: "https://github.com/microsoft/kiota/blob/02a60a87c7c9742bdf2be9fb39f71d37f0b0a464/src/Kiota.Builder/Configuration/GenerationConfiguration.cs",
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
        index: 11404usize,
        id: "c6f1be5cce210a31",
        pattern: "^[^a-zA-Z_]+",
        engine: ".NET Regex",
        url: "https://github.com/microsoft/kiota/blob/02a60a87c7c9742bdf2be9fb39f71d37f0b0a464/src/Kiota.Builder/Configuration/GenerationConfiguration.cs",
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
        index: 11299usize,
        id: "2b6bdd8de3d13234",
        pattern: "^[\\w\\.-]+$",
        engine: ".NET Regex",
        url: "https://github.com/dotnet/docfx/blob/99467658e2303a46aa238e330e8172c341d586de/src/Docfx.MarkdigEngine.Extensions/CodeSnippet/CodeSnippetExtractor.cs",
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
        index: 11513usize,
        id: "8d36e1df54d555b2",
        pattern: "^[a-zA-Z0-9\\.\\-\\s\\+\\(\\)]+$",
        engine: ".NET Regex",
        url: "https://github.com/NuGet/NuGet.Client/blob/baf40afdc54efdcf4a0541dc6bbedc91ad52d5eb/src/NuGet.Core/NuGet.Packaging/Licenses/LicenseExpressionTokenizer.cs",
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
        index: 11242usize,
        id: "b4553aa67e910d69",
        pattern: "^[\\S]+$",
        engine: ".NET Regex",
        url: "https://github.com/PowerShell/PowerShell/blob/5e7d60bac8b5cfe798e92188882a774d19cf1642/src/System.Management.Automation/engine/CommandCompletion/CompletionAnalysis.cs",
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
        index: 11986usize,
        id: "19d68e1f381fcd25",
        pattern: "^\\d+\\sobjects",
        engine: ".NET Regex",
        url: "https://github.com/Sonarr/Sonarr/blob/022f69e14bc333588bc775b9cab98f5e8f12df0c/src/NzbDrone.Core/Datastore/Migration/163_mediainfo_to_ffmpeg.cs",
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
        index: 12318usize,
        id: "db1f7e1812e281cc",
        pattern: "^\\w{2,}\\:",
        engine: ".NET Regex",
        url: "https://github.com/dotnet/docfx/blob/99467658e2303a46aa238e330e8172c341d586de/src/Docfx.Common/Path/PathUtility.cs",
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
        index: 12269usize,
        id: "5acd59974bd0fe92",
        pattern: "^\\s+I:\\s+(.*?)\\s+LUFS",
        engine: ".NET Regex",
        url: "https://github.com/jellyfin/jellyfin/blob/904699ba21be3479f6133f3903f87f8adfe81c53/Emby.Server.Implementations/ScheduledTasks/Tasks/AudioNormalizationTask.cs",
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
        index: 11346usize,
        id: "413eb267b49482c7",
        pattern: "^[^.]+\\.[^.]+$",
        engine: ".NET Regex",
        url: "https://github.com/microsoft/semantic-kernel/blob/b39d95a34435f4c1d55dd00c86120ce118d847e1/dotnet/src/InternalUtilities/src/Diagnostics/Verify.cs",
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
        index: 12306usize,
        id: "8065024e55be3e88",
        pattern: "^\\w+-azurerm\\w+$",
        engine: ".NET Regex",
        url: "https://github.com/Azure/azure-powershell/blob/5545850085d33463c88c22c10b10d92aa20a320a/src/Accounts/Accounts/Utilities/CommandNotFoundHelper.cs",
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
        index: 12305usize,
        id: "9d8abdd451e878d5",
        pattern: "^\\w+-az\\w+$",
        engine: ".NET Regex",
        url: "https://github.com/Azure/azure-powershell/blob/5545850085d33463c88c22c10b10d92aa20a320a/src/Accounts/Accounts/Utilities/CommandNotFoundHelper.cs",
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
        index: 10021usize,
        id: "6f24c5336720965b",
        pattern: "^(\\d|[A-F]){8}-(\\d|[A-F]){4}-(\\d|[A-F]){4}-(\\d|[A-F]){4}-(\\d|[A-F]){12}$",
        engine: ".NET Regex",
        url: "https://github.com/dotnet/efcore/blob/92af53b4e2f9b761f8aaf2f4b8bd804d2cd39a2c/src/EFCore.Sqlite.Core/Scaffolding/Internal/SqliteDatabaseModelFactory.cs",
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
        index: 11164usize,
        id: "86fac7e8fb1424d8",
        pattern: "^[A-Z]{11}\\d{3}$",
        engine: ".NET Regex",
        url: "https://github.com/Radarr/Radarr/blob/94ef97b1f1187aeeca20d658a747620df8980238/src/NzbDrone.Core/Parser/Parser.cs",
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
        index: 11653usize,
        id: "a4451ba9d1023ed7",
        pattern: "^[a-z]{12}\\d{3}$",
        engine: ".NET Regex",
        url: "https://github.com/Radarr/Radarr/blob/94ef97b1f1187aeeca20d658a747620df8980238/src/NzbDrone.Core/Parser/Parser.cs",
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
        index: 11396usize,
        id: "1d4f66f469aa1f4c",
        pattern: "^[^\\x00-\\x1f\"\\\\/:|<>?*\\uE000-\\uF8FF]{1,255}$",
        engine: ".NET Regex",
        url: "https://github.com/Azure/azure-powershell/blob/5545850085d33463c88c22c10b10d92aa20a320a/src/Storage/Storage/File/NamingUtil.cs",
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
        index: 12001usize,
        id: "4311834f6b698ba0",
        pattern: "^\\d{6}_\\d{2}$",
        engine: ".NET Regex",
        url: "https://github.com/Sonarr/Sonarr/blob/022f69e14bc333588bc775b9cab98f5e8f12df0c/src/NzbDrone.Core/Parser/Parser.cs",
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
        index: 10386usize,
        id: "86703ca61ff36b48",
        pattern: "^.*?\\/\\s*",
        engine: ".NET Regex",
        url: "https://github.com/Jackett/Jackett/blob/6fe4926bc50d78b2f09ec4c1b2d6436f82cb65a9/src/Jackett.Common/Indexers/Definitions/AniDUB.cs",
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
        index: 11323usize,
        id: "55f5f4861ca0fa79",
        pattern: "^[^\"'=;\\s\\p{Cc}]*$",
        engine: ".NET Regex",
        url: "https://github.com/dotnet/runtime/blob/cd254340926a9de135f596224d5d4daff12c2395/src/libraries/System.Data.OleDb/src/DbConnectionOptions.cs",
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
        index: 12058usize,
        id: "9ee8209c3daf456b",
        pattern: "^\\s*(?:\\+|\\-)?[0-9]+\\s*$",
        engine: ".NET Regex",
        url: "https://github.com/dotnet/runtime/blob/cd254340926a9de135f596224d5d4daff12c2395/src/libraries/System.Text.Json/src/System/Text/Json/JsonHelpers.cs",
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
        index: 12169usize,
        id: "d48b9595778f4394",
        pattern: "^\\s*Successfully registered URL \"(?<url>[^\"]+)\" for site.*$",
        engine: ".NET Regex",
        url: "https://github.com/dotnet/aspnetcore/blob/d013315aeca63d9ade8a0e70f7d28b64582b6346/src/Servers/IIS/IntegrationTesting.IIS/src/IISExpressDeployer.cs",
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
        index: 10391usize,
        id: "039713f7da5b3fa3",
        pattern: "^.*\\-(.*)$",
        engine: ".NET Regex",
        url: "https://github.com/Radarr/Radarr/blob/94ef97b1f1187aeeca20d658a747620df8980238/src/NzbDrone.Core/Datastore/Migration/137_add_import_exclusions_table.cs",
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
        index: 12161usize,
        id: "fbab4ded09d3eac5",
        pattern: "^\\s*Now listening on: (?<url>.*)$",
        engine: ".NET Regex",
        url: "https://github.com/dotnet/runtime/blob/cd254340926a9de135f596224d5d4daff12c2395/src/mono/wasm/host/DevServer/DebugProxyLauncher.cs",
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
        index: 12156usize,
        id: "4e366a9ee345896c",
        pattern: "^\\s*Debug proxy for firefox now listening on tcp://(?<url>.*)\\. And expecting firefox at port 6000\\.$",
        engine: ".NET Regex",
        url: "https://github.com/dotnet/runtime/blob/cd254340926a9de135f596224d5d4daff12c2395/src/mono/wasm/host/DevServer/DebugProxyLauncher.cs",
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
        index: 12130usize,
        id: "5f7e771d11bd5a8e",
        pattern: "^\\s*/(.*)/\\s*$",
        engine: ".NET Regex",
        url: "https://github.com/dotnet/docfx/blob/99467658e2303a46aa238e330e8172c341d586de/src/Docfx.Build/TemplateProcessors/ViewRenderers/ParseTemplateHelper.cs",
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
        index: 12154usize,
        id: "740d5108259ced12",
        pattern: "^\\s*Application started\\. Press Ctrl\\+C to shut down\\.$",
        engine: ".NET Regex",
        url: "https://github.com/dotnet/runtime/blob/cd254340926a9de135f596224d5d4daff12c2395/src/mono/wasm/host/DevServer/DebugProxyLauncher.cs",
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
        index: 12250usize,
        id: "e800003d1d211449",
        pattern: "^\\s*version\\s+(?<args>.*)$",
        engine: ".NET Regex",
        url: "https://github.com/fsprojects/Paket/blob/21b88e5be90334b8cce3d364ca74965147fa6aff/src/Paket.Bootstrapper/PaketDependencies.cs",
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
        index: 12214usize,
        id: "4f4d8f9d7f0053ae",
        pattern: "^\\s*async\\s+\\([^)]*\\)\\s*=>",
        engine: ".NET Regex",
        url: "https://github.com/dotnet/maui/blob/90afade36f072e82f5918ebaf91427fb42310caa/src/Controls/src/SourceGen/CSharpExpressionHelpers.cs",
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
        index: 12134usize,
        id: "b8f59533e0bfc87d",
        pattern: "^\\s*<!--.*?-->\\s*",
        engine: ".NET Regex",
        url: "https://github.com/MudBlazor/MudBlazor/blob/e311c3edf9110b2c5391c1b68f25af1952b5b119/src/MudBlazor.Docs/Utilities/MarkdownToHtml.cs",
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
        index: 12031usize,
        id: "e26f558ea68635ed",
        pattern: "^\\s*#region\\s*(.*)$",
        engine: ".NET Regex",
        url: "https://github.com/dotnet/docfx/blob/99467658e2303a46aa238e330e8172c341d586de/src/Docfx.Dotnet/Parsers/XmlComment.cs",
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
    fn setup_native_035f7c19e3d112d1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_035F7C19E3D112D1,
        GROUP_NAME,
        "count_dotnet_0_9_t_name_035f7c19e3d112d1"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_035f7c19e3d112d1)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_035f7c19e3d112d1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_035f7c19e3d112d1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_035f7c19e3d112d1)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_035f7c19e3d112d1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_035f7c19e3d112d1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_035f7c19e3d112d1)]
    #[bench::zero_run(args = (7usize), setup = setup_native_035f7c19e3d112d1)]
    #[bench::space_run(args = (8usize), setup = setup_native_035f7c19e3d112d1)]
    #[bench::newline_run(args = (9usize), setup = setup_native_035f7c19e3d112d1)]
    #[bench::alternating(args = (10usize), setup = setup_native_035f7c19e3d112d1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_035f7c19e3d112d1)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_035f7c19e3d112d1)]
    fn native_035f7c19e3d112d1(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_035f7c19e3d112d1"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_035f7c19e3d112d1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_035F7C19E3D112D1,
        GROUP_NAME,
        "count_rust_0_9_t_name_035f7c19e3d112d1"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_035f7c19e3d112d1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_035f7c19e3d112d1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_035f7c19e3d112d1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_035f7c19e3d112d1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_035f7c19e3d112d1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_035f7c19e3d112d1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_035f7c19e3d112d1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_035f7c19e3d112d1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_035f7c19e3d112d1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_035f7c19e3d112d1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_035f7c19e3d112d1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_035f7c19e3d112d1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_035f7c19e3d112d1)]
    fn rust_035f7c19e3d112d1(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_035f7c19e3d112d1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_035f7c19e3d112d1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_035F7C19E3D112D1,
        GROUP_NAME,
        "count_rust_0_9_t_name_035f7c19e3d112d1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_035f7c19e3d112d1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_035f7c19e3d112d1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_035f7c19e3d112d1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_035f7c19e3d112d1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_035f7c19e3d112d1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_035f7c19e3d112d1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_035f7c19e3d112d1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_035f7c19e3d112d1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_035f7c19e3d112d1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_035f7c19e3d112d1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_035f7c19e3d112d1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_035f7c19e3d112d1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_035f7c19e3d112d1)]
    fn reference_035f7c19e3d112d1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_035f7c19e3d112d1"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b0aeddcfdc47b72e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B0AEDDCFDC47B72E,
        GROUP_NAME,
        "count_dotnet_a_z_a_z_b0aeddcfdc47b72e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b0aeddcfdc47b72e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b0aeddcfdc47b72e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b0aeddcfdc47b72e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b0aeddcfdc47b72e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b0aeddcfdc47b72e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b0aeddcfdc47b72e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b0aeddcfdc47b72e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b0aeddcfdc47b72e)]
    #[bench::space_run(args = (8usize), setup = setup_native_b0aeddcfdc47b72e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b0aeddcfdc47b72e)]
    #[bench::alternating(args = (10usize), setup = setup_native_b0aeddcfdc47b72e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b0aeddcfdc47b72e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b0aeddcfdc47b72e)]
    fn native_b0aeddcfdc47b72e(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b0aeddcfdc47b72e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b0aeddcfdc47b72e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B0AEDDCFDC47B72E,
        GROUP_NAME,
        "count_rust_a_z_a_z_b0aeddcfdc47b72e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b0aeddcfdc47b72e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b0aeddcfdc47b72e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b0aeddcfdc47b72e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b0aeddcfdc47b72e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b0aeddcfdc47b72e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b0aeddcfdc47b72e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b0aeddcfdc47b72e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b0aeddcfdc47b72e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b0aeddcfdc47b72e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b0aeddcfdc47b72e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b0aeddcfdc47b72e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b0aeddcfdc47b72e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b0aeddcfdc47b72e)]
    fn rust_b0aeddcfdc47b72e(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b0aeddcfdc47b72e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b0aeddcfdc47b72e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B0AEDDCFDC47B72E,
        GROUP_NAME,
        "count_rust_a_z_a_z_b0aeddcfdc47b72e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b0aeddcfdc47b72e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b0aeddcfdc47b72e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b0aeddcfdc47b72e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b0aeddcfdc47b72e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b0aeddcfdc47b72e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b0aeddcfdc47b72e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b0aeddcfdc47b72e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b0aeddcfdc47b72e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b0aeddcfdc47b72e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b0aeddcfdc47b72e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b0aeddcfdc47b72e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b0aeddcfdc47b72e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b0aeddcfdc47b72e)]
    fn reference_b0aeddcfdc47b72e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b0aeddcfdc47b72e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_63993a54553b3c2e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_63993A54553B3C2E, GROUP_NAME, "count_rust_s_63993a54553b3c2e")]
    #[bench::empty(args = (0usize), setup = setup_rust_63993a54553b3c2e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_63993a54553b3c2e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_63993a54553b3c2e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_63993a54553b3c2e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_63993a54553b3c2e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_63993a54553b3c2e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_63993a54553b3c2e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_63993a54553b3c2e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_63993a54553b3c2e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_63993a54553b3c2e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_63993a54553b3c2e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_63993a54553b3c2e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_63993a54553b3c2e)]
    fn rust_63993a54553b3c2e(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_63993a54553b3c2e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_63993a54553b3c2e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_63993A54553B3C2E,
        GROUP_NAME,
        "count_rust_s_63993a54553b3c2e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_63993a54553b3c2e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_63993a54553b3c2e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_63993a54553b3c2e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_63993a54553b3c2e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_63993a54553b3c2e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_63993a54553b3c2e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_63993a54553b3c2e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_63993a54553b3c2e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_63993a54553b3c2e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_63993a54553b3c2e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_63993a54553b3c2e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_63993a54553b3c2e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_63993a54553b3c2e)]
    fn reference_63993a54553b3c2e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_63993a54553b3c2e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a1f1ee991e37fce7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A1F1EE991E37FCE7,
        GROUP_NAME,
        "count_rust_a_za_z0_9_a1f1ee991e37fce7"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a1f1ee991e37fce7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a1f1ee991e37fce7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a1f1ee991e37fce7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a1f1ee991e37fce7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a1f1ee991e37fce7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a1f1ee991e37fce7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a1f1ee991e37fce7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a1f1ee991e37fce7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a1f1ee991e37fce7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a1f1ee991e37fce7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a1f1ee991e37fce7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a1f1ee991e37fce7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a1f1ee991e37fce7)]
    fn rust_a1f1ee991e37fce7(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a1f1ee991e37fce7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a1f1ee991e37fce7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A1F1EE991E37FCE7,
        GROUP_NAME,
        "count_rust_a_za_z0_9_a1f1ee991e37fce7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a1f1ee991e37fce7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a1f1ee991e37fce7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a1f1ee991e37fce7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a1f1ee991e37fce7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a1f1ee991e37fce7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a1f1ee991e37fce7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a1f1ee991e37fce7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a1f1ee991e37fce7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a1f1ee991e37fce7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a1f1ee991e37fce7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a1f1ee991e37fce7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a1f1ee991e37fce7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a1f1ee991e37fce7)]
    fn reference_a1f1ee991e37fce7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a1f1ee991e37fce7"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c6f1be5cce210a31(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C6F1BE5CCE210A31,
        GROUP_NAME,
        "count_rust_a_za_z_c6f1be5cce210a31"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c6f1be5cce210a31)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c6f1be5cce210a31)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c6f1be5cce210a31)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c6f1be5cce210a31)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c6f1be5cce210a31)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c6f1be5cce210a31)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c6f1be5cce210a31)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c6f1be5cce210a31)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c6f1be5cce210a31)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c6f1be5cce210a31)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c6f1be5cce210a31)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c6f1be5cce210a31)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c6f1be5cce210a31)]
    fn rust_c6f1be5cce210a31(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c6f1be5cce210a31"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c6f1be5cce210a31(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C6F1BE5CCE210A31,
        GROUP_NAME,
        "count_rust_a_za_z_c6f1be5cce210a31"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c6f1be5cce210a31)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c6f1be5cce210a31)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c6f1be5cce210a31)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c6f1be5cce210a31)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c6f1be5cce210a31)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c6f1be5cce210a31)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c6f1be5cce210a31)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c6f1be5cce210a31)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c6f1be5cce210a31)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c6f1be5cce210a31)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c6f1be5cce210a31)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c6f1be5cce210a31)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c6f1be5cce210a31)]
    fn reference_c6f1be5cce210a31(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c6f1be5cce210a31"
        );
        std::hint::black_box(result)
    }
    fn setup_native_2b6bdd8de3d13234(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_2B6BDD8DE3D13234, GROUP_NAME, "count_dotnet_w_2b6bdd8de3d13234")]
    #[bench::empty(args = (0usize), setup = setup_native_2b6bdd8de3d13234)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_2b6bdd8de3d13234)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_2b6bdd8de3d13234)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_2b6bdd8de3d13234)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_2b6bdd8de3d13234)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_2b6bdd8de3d13234)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_2b6bdd8de3d13234)]
    #[bench::zero_run(args = (7usize), setup = setup_native_2b6bdd8de3d13234)]
    #[bench::space_run(args = (8usize), setup = setup_native_2b6bdd8de3d13234)]
    #[bench::newline_run(args = (9usize), setup = setup_native_2b6bdd8de3d13234)]
    #[bench::alternating(args = (10usize), setup = setup_native_2b6bdd8de3d13234)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_2b6bdd8de3d13234)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_2b6bdd8de3d13234)]
    fn native_2b6bdd8de3d13234(input: support::Input) -> usize {
        let result = native_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_2b6bdd8de3d13234"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2b6bdd8de3d13234(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_2B6BDD8DE3D13234, GROUP_NAME, "count_rust_w_2b6bdd8de3d13234")]
    #[bench::empty(args = (0usize), setup = setup_rust_2b6bdd8de3d13234)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2b6bdd8de3d13234)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2b6bdd8de3d13234)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2b6bdd8de3d13234)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2b6bdd8de3d13234)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2b6bdd8de3d13234)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2b6bdd8de3d13234)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2b6bdd8de3d13234)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2b6bdd8de3d13234)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2b6bdd8de3d13234)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2b6bdd8de3d13234)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2b6bdd8de3d13234)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2b6bdd8de3d13234)]
    fn rust_2b6bdd8de3d13234(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2b6bdd8de3d13234"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2b6bdd8de3d13234(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2B6BDD8DE3D13234,
        GROUP_NAME,
        "count_rust_w_2b6bdd8de3d13234"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2b6bdd8de3d13234)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2b6bdd8de3d13234)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2b6bdd8de3d13234)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2b6bdd8de3d13234)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2b6bdd8de3d13234)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2b6bdd8de3d13234)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2b6bdd8de3d13234)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2b6bdd8de3d13234)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2b6bdd8de3d13234)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2b6bdd8de3d13234)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2b6bdd8de3d13234)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2b6bdd8de3d13234)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2b6bdd8de3d13234)]
    fn reference_2b6bdd8de3d13234(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2b6bdd8de3d13234"
        );
        std::hint::black_box(result)
    }
    fn setup_native_8d36e1df54d555b2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_8D36E1DF54D555B2,
        GROUP_NAME,
        "count_dotnet_a_za_z0_9_8d36e1df54d555b2"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_8d36e1df54d555b2)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_8d36e1df54d555b2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_8d36e1df54d555b2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_8d36e1df54d555b2)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_8d36e1df54d555b2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_8d36e1df54d555b2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_8d36e1df54d555b2)]
    #[bench::zero_run(args = (7usize), setup = setup_native_8d36e1df54d555b2)]
    #[bench::space_run(args = (8usize), setup = setup_native_8d36e1df54d555b2)]
    #[bench::newline_run(args = (9usize), setup = setup_native_8d36e1df54d555b2)]
    #[bench::alternating(args = (10usize), setup = setup_native_8d36e1df54d555b2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_8d36e1df54d555b2)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_8d36e1df54d555b2)]
    fn native_8d36e1df54d555b2(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_8d36e1df54d555b2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8d36e1df54d555b2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8D36E1DF54D555B2,
        GROUP_NAME,
        "count_rust_a_za_z0_9_8d36e1df54d555b2"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8d36e1df54d555b2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8d36e1df54d555b2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8d36e1df54d555b2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8d36e1df54d555b2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8d36e1df54d555b2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8d36e1df54d555b2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8d36e1df54d555b2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8d36e1df54d555b2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8d36e1df54d555b2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8d36e1df54d555b2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8d36e1df54d555b2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8d36e1df54d555b2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8d36e1df54d555b2)]
    fn rust_8d36e1df54d555b2(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8d36e1df54d555b2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8d36e1df54d555b2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8D36E1DF54D555B2,
        GROUP_NAME,
        "count_rust_a_za_z0_9_8d36e1df54d555b2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8d36e1df54d555b2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8d36e1df54d555b2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8d36e1df54d555b2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8d36e1df54d555b2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8d36e1df54d555b2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8d36e1df54d555b2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8d36e1df54d555b2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8d36e1df54d555b2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8d36e1df54d555b2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8d36e1df54d555b2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8d36e1df54d555b2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8d36e1df54d555b2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8d36e1df54d555b2)]
    fn reference_8d36e1df54d555b2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8d36e1df54d555b2"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b4553aa67e910d69(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_B4553AA67E910D69, GROUP_NAME, "count_dotnet_s_b4553aa67e910d69")]
    #[bench::empty(args = (0usize), setup = setup_native_b4553aa67e910d69)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b4553aa67e910d69)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b4553aa67e910d69)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b4553aa67e910d69)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b4553aa67e910d69)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b4553aa67e910d69)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b4553aa67e910d69)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b4553aa67e910d69)]
    #[bench::space_run(args = (8usize), setup = setup_native_b4553aa67e910d69)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b4553aa67e910d69)]
    #[bench::alternating(args = (10usize), setup = setup_native_b4553aa67e910d69)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b4553aa67e910d69)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b4553aa67e910d69)]
    fn native_b4553aa67e910d69(input: support::Input) -> usize {
        let result = native_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b4553aa67e910d69"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b4553aa67e910d69(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_B4553AA67E910D69, GROUP_NAME, "count_rust_s_b4553aa67e910d69")]
    #[bench::empty(args = (0usize), setup = setup_rust_b4553aa67e910d69)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b4553aa67e910d69)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b4553aa67e910d69)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b4553aa67e910d69)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b4553aa67e910d69)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b4553aa67e910d69)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b4553aa67e910d69)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b4553aa67e910d69)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b4553aa67e910d69)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b4553aa67e910d69)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b4553aa67e910d69)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b4553aa67e910d69)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b4553aa67e910d69)]
    fn rust_b4553aa67e910d69(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b4553aa67e910d69"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b4553aa67e910d69(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B4553AA67E910D69,
        GROUP_NAME,
        "count_rust_s_b4553aa67e910d69"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b4553aa67e910d69)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b4553aa67e910d69)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b4553aa67e910d69)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b4553aa67e910d69)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b4553aa67e910d69)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b4553aa67e910d69)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b4553aa67e910d69)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b4553aa67e910d69)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b4553aa67e910d69)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b4553aa67e910d69)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b4553aa67e910d69)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b4553aa67e910d69)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b4553aa67e910d69)]
    fn reference_b4553aa67e910d69(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b4553aa67e910d69"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_19d68e1f381fcd25(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_19D68E1F381FCD25,
        GROUP_NAME,
        "count_rust_d_sobjects_19d68e1f381fcd25"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_19d68e1f381fcd25)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_19d68e1f381fcd25)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_19d68e1f381fcd25)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_19d68e1f381fcd25)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_19d68e1f381fcd25)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_19d68e1f381fcd25)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_19d68e1f381fcd25)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_19d68e1f381fcd25)]
    #[bench::space_run(args = (8usize), setup = setup_rust_19d68e1f381fcd25)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_19d68e1f381fcd25)]
    #[bench::alternating(args = (10usize), setup = setup_rust_19d68e1f381fcd25)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_19d68e1f381fcd25)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_19d68e1f381fcd25)]
    fn rust_19d68e1f381fcd25(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_19d68e1f381fcd25"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_19d68e1f381fcd25(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_19D68E1F381FCD25,
        GROUP_NAME,
        "count_rust_d_sobjects_19d68e1f381fcd25"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_19d68e1f381fcd25)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_19d68e1f381fcd25)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_19d68e1f381fcd25)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_19d68e1f381fcd25)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_19d68e1f381fcd25)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_19d68e1f381fcd25)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_19d68e1f381fcd25)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_19d68e1f381fcd25)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_19d68e1f381fcd25)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_19d68e1f381fcd25)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_19d68e1f381fcd25)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_19d68e1f381fcd25)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_19d68e1f381fcd25)]
    fn reference_19d68e1f381fcd25(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_19d68e1f381fcd25"
        );
        std::hint::black_box(result)
    }
    fn setup_native_db1f7e1812e281cc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_DB1F7E1812E281CC,
        GROUP_NAME,
        "count_dotnet_w_2_db1f7e1812e281cc"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_db1f7e1812e281cc)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_db1f7e1812e281cc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_db1f7e1812e281cc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_db1f7e1812e281cc)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_db1f7e1812e281cc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_db1f7e1812e281cc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_db1f7e1812e281cc)]
    #[bench::zero_run(args = (7usize), setup = setup_native_db1f7e1812e281cc)]
    #[bench::space_run(args = (8usize), setup = setup_native_db1f7e1812e281cc)]
    #[bench::newline_run(args = (9usize), setup = setup_native_db1f7e1812e281cc)]
    #[bench::alternating(args = (10usize), setup = setup_native_db1f7e1812e281cc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_db1f7e1812e281cc)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_db1f7e1812e281cc)]
    fn native_db1f7e1812e281cc(input: support::Input) -> usize {
        let result = native_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_db1f7e1812e281cc"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_db1f7e1812e281cc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_DB1F7E1812E281CC, GROUP_NAME, "count_rust_w_2_db1f7e1812e281cc")]
    #[bench::empty(args = (0usize), setup = setup_rust_db1f7e1812e281cc)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_db1f7e1812e281cc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_db1f7e1812e281cc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_db1f7e1812e281cc)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_db1f7e1812e281cc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_db1f7e1812e281cc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_db1f7e1812e281cc)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_db1f7e1812e281cc)]
    #[bench::space_run(args = (8usize), setup = setup_rust_db1f7e1812e281cc)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_db1f7e1812e281cc)]
    #[bench::alternating(args = (10usize), setup = setup_rust_db1f7e1812e281cc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_db1f7e1812e281cc)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_db1f7e1812e281cc)]
    fn rust_db1f7e1812e281cc(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_db1f7e1812e281cc"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_db1f7e1812e281cc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DB1F7E1812E281CC,
        GROUP_NAME,
        "count_rust_w_2_db1f7e1812e281cc"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_db1f7e1812e281cc)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_db1f7e1812e281cc)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_db1f7e1812e281cc)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_db1f7e1812e281cc)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_db1f7e1812e281cc)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_db1f7e1812e281cc)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_db1f7e1812e281cc)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_db1f7e1812e281cc)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_db1f7e1812e281cc)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_db1f7e1812e281cc)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_db1f7e1812e281cc)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_db1f7e1812e281cc)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_db1f7e1812e281cc)]
    fn reference_db1f7e1812e281cc(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_db1f7e1812e281cc"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5acd59974bd0fe92(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5ACD59974BD0FE92,
        GROUP_NAME,
        "count_rust_s_i_s_s_5acd59974bd0fe92"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5acd59974bd0fe92)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5acd59974bd0fe92)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5acd59974bd0fe92)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5acd59974bd0fe92)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5acd59974bd0fe92)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5acd59974bd0fe92)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5acd59974bd0fe92)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5acd59974bd0fe92)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5acd59974bd0fe92)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5acd59974bd0fe92)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5acd59974bd0fe92)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5acd59974bd0fe92)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5acd59974bd0fe92)]
    fn rust_5acd59974bd0fe92(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5acd59974bd0fe92"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5acd59974bd0fe92(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5ACD59974BD0FE92,
        GROUP_NAME,
        "count_rust_s_i_s_s_5acd59974bd0fe92"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5acd59974bd0fe92)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5acd59974bd0fe92)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5acd59974bd0fe92)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5acd59974bd0fe92)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5acd59974bd0fe92)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5acd59974bd0fe92)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5acd59974bd0fe92)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5acd59974bd0fe92)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5acd59974bd0fe92)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5acd59974bd0fe92)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5acd59974bd0fe92)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5acd59974bd0fe92)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5acd59974bd0fe92)]
    fn reference_5acd59974bd0fe92(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5acd59974bd0fe92"
        );
        std::hint::black_box(result)
    }
    fn setup_native_413eb267b49482c7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_413EB267B49482C7,
        GROUP_NAME,
        "count_dotnet_pattern_413eb267b49482c7"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_413eb267b49482c7)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_413eb267b49482c7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_413eb267b49482c7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_413eb267b49482c7)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_413eb267b49482c7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_413eb267b49482c7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_413eb267b49482c7)]
    #[bench::zero_run(args = (7usize), setup = setup_native_413eb267b49482c7)]
    #[bench::space_run(args = (8usize), setup = setup_native_413eb267b49482c7)]
    #[bench::newline_run(args = (9usize), setup = setup_native_413eb267b49482c7)]
    #[bench::alternating(args = (10usize), setup = setup_native_413eb267b49482c7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_413eb267b49482c7)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_413eb267b49482c7)]
    fn native_413eb267b49482c7(input: support::Input) -> usize {
        let result = native_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_413eb267b49482c7"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_413eb267b49482c7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_413EB267B49482C7,
        GROUP_NAME,
        "count_rust_pattern_413eb267b49482c7"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_413eb267b49482c7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_413eb267b49482c7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_413eb267b49482c7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_413eb267b49482c7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_413eb267b49482c7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_413eb267b49482c7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_413eb267b49482c7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_413eb267b49482c7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_413eb267b49482c7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_413eb267b49482c7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_413eb267b49482c7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_413eb267b49482c7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_413eb267b49482c7)]
    fn rust_413eb267b49482c7(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_413eb267b49482c7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_413eb267b49482c7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_413EB267B49482C7,
        GROUP_NAME,
        "count_rust_pattern_413eb267b49482c7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_413eb267b49482c7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_413eb267b49482c7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_413eb267b49482c7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_413eb267b49482c7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_413eb267b49482c7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_413eb267b49482c7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_413eb267b49482c7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_413eb267b49482c7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_413eb267b49482c7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_413eb267b49482c7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_413eb267b49482c7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_413eb267b49482c7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_413eb267b49482c7)]
    fn reference_413eb267b49482c7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_413eb267b49482c7"
        );
        std::hint::black_box(result)
    }
    fn setup_native_8065024e55be3e88(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_8065024E55BE3E88,
        GROUP_NAME,
        "count_dotnet_w_azurerm_w_8065024e55be3e88"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_8065024e55be3e88)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_8065024e55be3e88)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_8065024e55be3e88)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_8065024e55be3e88)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_8065024e55be3e88)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_8065024e55be3e88)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_8065024e55be3e88)]
    #[bench::zero_run(args = (7usize), setup = setup_native_8065024e55be3e88)]
    #[bench::space_run(args = (8usize), setup = setup_native_8065024e55be3e88)]
    #[bench::newline_run(args = (9usize), setup = setup_native_8065024e55be3e88)]
    #[bench::alternating(args = (10usize), setup = setup_native_8065024e55be3e88)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_8065024e55be3e88)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_8065024e55be3e88)]
    fn native_8065024e55be3e88(input: support::Input) -> usize {
        let result = native_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_8065024e55be3e88"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8065024e55be3e88(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8065024E55BE3E88,
        GROUP_NAME,
        "count_rust_w_azurerm_w_8065024e55be3e88"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8065024e55be3e88)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8065024e55be3e88)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8065024e55be3e88)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8065024e55be3e88)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8065024e55be3e88)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8065024e55be3e88)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8065024e55be3e88)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8065024e55be3e88)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8065024e55be3e88)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8065024e55be3e88)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8065024e55be3e88)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8065024e55be3e88)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8065024e55be3e88)]
    fn rust_8065024e55be3e88(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8065024e55be3e88"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8065024e55be3e88(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8065024E55BE3E88,
        GROUP_NAME,
        "count_rust_w_azurerm_w_8065024e55be3e88"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8065024e55be3e88)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8065024e55be3e88)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8065024e55be3e88)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8065024e55be3e88)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8065024e55be3e88)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8065024e55be3e88)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8065024e55be3e88)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8065024e55be3e88)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8065024e55be3e88)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8065024e55be3e88)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8065024e55be3e88)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8065024e55be3e88)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8065024e55be3e88)]
    fn reference_8065024e55be3e88(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8065024e55be3e88"
        );
        std::hint::black_box(result)
    }
    fn setup_native_9d8abdd451e878d5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_9D8ABDD451E878D5,
        GROUP_NAME,
        "count_dotnet_w_az_w_9d8abdd451e878d5"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_9d8abdd451e878d5)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_9d8abdd451e878d5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_9d8abdd451e878d5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_9d8abdd451e878d5)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_9d8abdd451e878d5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_9d8abdd451e878d5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_9d8abdd451e878d5)]
    #[bench::zero_run(args = (7usize), setup = setup_native_9d8abdd451e878d5)]
    #[bench::space_run(args = (8usize), setup = setup_native_9d8abdd451e878d5)]
    #[bench::newline_run(args = (9usize), setup = setup_native_9d8abdd451e878d5)]
    #[bench::alternating(args = (10usize), setup = setup_native_9d8abdd451e878d5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_9d8abdd451e878d5)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_9d8abdd451e878d5)]
    fn native_9d8abdd451e878d5(input: support::Input) -> usize {
        let result = native_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_9d8abdd451e878d5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9d8abdd451e878d5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9D8ABDD451E878D5,
        GROUP_NAME,
        "count_rust_w_az_w_9d8abdd451e878d5"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9d8abdd451e878d5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9d8abdd451e878d5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9d8abdd451e878d5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9d8abdd451e878d5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9d8abdd451e878d5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9d8abdd451e878d5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9d8abdd451e878d5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9d8abdd451e878d5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9d8abdd451e878d5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9d8abdd451e878d5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9d8abdd451e878d5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9d8abdd451e878d5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9d8abdd451e878d5)]
    fn rust_9d8abdd451e878d5(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9d8abdd451e878d5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9d8abdd451e878d5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9D8ABDD451E878D5,
        GROUP_NAME,
        "count_rust_w_az_w_9d8abdd451e878d5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9d8abdd451e878d5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9d8abdd451e878d5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9d8abdd451e878d5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9d8abdd451e878d5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9d8abdd451e878d5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9d8abdd451e878d5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9d8abdd451e878d5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9d8abdd451e878d5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9d8abdd451e878d5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9d8abdd451e878d5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9d8abdd451e878d5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9d8abdd451e878d5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9d8abdd451e878d5)]
    fn reference_9d8abdd451e878d5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9d8abdd451e878d5"
        );
        std::hint::black_box(result)
    }
    fn setup_native_6f24c5336720965b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_6F24C5336720965B,
        GROUP_NAME,
        "count_dotnet_d_a_f_8_6f24c5336720965b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_6f24c5336720965b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_6f24c5336720965b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_6f24c5336720965b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_6f24c5336720965b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_6f24c5336720965b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_6f24c5336720965b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_6f24c5336720965b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_6f24c5336720965b)]
    #[bench::space_run(args = (8usize), setup = setup_native_6f24c5336720965b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_6f24c5336720965b)]
    #[bench::alternating(args = (10usize), setup = setup_native_6f24c5336720965b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_6f24c5336720965b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_6f24c5336720965b)]
    fn native_6f24c5336720965b(input: support::Input) -> usize {
        let result = native_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_6f24c5336720965b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6f24c5336720965b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6F24C5336720965B,
        GROUP_NAME,
        "count_rust_d_a_f_8_6f24c5336720965b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6f24c5336720965b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6f24c5336720965b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6f24c5336720965b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6f24c5336720965b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6f24c5336720965b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6f24c5336720965b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6f24c5336720965b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6f24c5336720965b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6f24c5336720965b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6f24c5336720965b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6f24c5336720965b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6f24c5336720965b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6f24c5336720965b)]
    fn rust_6f24c5336720965b(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6f24c5336720965b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6f24c5336720965b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6F24C5336720965B,
        GROUP_NAME,
        "count_rust_d_a_f_8_6f24c5336720965b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6f24c5336720965b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6f24c5336720965b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6f24c5336720965b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6f24c5336720965b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6f24c5336720965b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6f24c5336720965b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6f24c5336720965b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6f24c5336720965b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6f24c5336720965b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6f24c5336720965b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6f24c5336720965b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6f24c5336720965b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6f24c5336720965b)]
    fn reference_6f24c5336720965b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6f24c5336720965b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_86fac7e8fb1424d8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_86FAC7E8FB1424D8,
        GROUP_NAME,
        "count_dotnet_a_z_11_d_86fac7e8fb1424d8"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_86fac7e8fb1424d8)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_86fac7e8fb1424d8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_86fac7e8fb1424d8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_86fac7e8fb1424d8)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_86fac7e8fb1424d8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_86fac7e8fb1424d8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_86fac7e8fb1424d8)]
    #[bench::zero_run(args = (7usize), setup = setup_native_86fac7e8fb1424d8)]
    #[bench::space_run(args = (8usize), setup = setup_native_86fac7e8fb1424d8)]
    #[bench::newline_run(args = (9usize), setup = setup_native_86fac7e8fb1424d8)]
    #[bench::alternating(args = (10usize), setup = setup_native_86fac7e8fb1424d8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_86fac7e8fb1424d8)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_86fac7e8fb1424d8)]
    fn native_86fac7e8fb1424d8(input: support::Input) -> usize {
        let result = native_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_86fac7e8fb1424d8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_86fac7e8fb1424d8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_86FAC7E8FB1424D8,
        GROUP_NAME,
        "count_rust_a_z_11_d_86fac7e8fb1424d8"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_86fac7e8fb1424d8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_86fac7e8fb1424d8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_86fac7e8fb1424d8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_86fac7e8fb1424d8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_86fac7e8fb1424d8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_86fac7e8fb1424d8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_86fac7e8fb1424d8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_86fac7e8fb1424d8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_86fac7e8fb1424d8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_86fac7e8fb1424d8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_86fac7e8fb1424d8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_86fac7e8fb1424d8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_86fac7e8fb1424d8)]
    fn rust_86fac7e8fb1424d8(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_86fac7e8fb1424d8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_86fac7e8fb1424d8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_86FAC7E8FB1424D8,
        GROUP_NAME,
        "count_rust_a_z_11_d_86fac7e8fb1424d8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_86fac7e8fb1424d8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_86fac7e8fb1424d8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_86fac7e8fb1424d8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_86fac7e8fb1424d8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_86fac7e8fb1424d8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_86fac7e8fb1424d8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_86fac7e8fb1424d8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_86fac7e8fb1424d8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_86fac7e8fb1424d8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_86fac7e8fb1424d8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_86fac7e8fb1424d8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_86fac7e8fb1424d8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_86fac7e8fb1424d8)]
    fn reference_86fac7e8fb1424d8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_86fac7e8fb1424d8"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a4451ba9d1023ed7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A4451BA9D1023ED7,
        GROUP_NAME,
        "count_dotnet_a_z_12_d_a4451ba9d1023ed7"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a4451ba9d1023ed7)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a4451ba9d1023ed7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a4451ba9d1023ed7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a4451ba9d1023ed7)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a4451ba9d1023ed7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a4451ba9d1023ed7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a4451ba9d1023ed7)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a4451ba9d1023ed7)]
    #[bench::space_run(args = (8usize), setup = setup_native_a4451ba9d1023ed7)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a4451ba9d1023ed7)]
    #[bench::alternating(args = (10usize), setup = setup_native_a4451ba9d1023ed7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a4451ba9d1023ed7)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a4451ba9d1023ed7)]
    fn native_a4451ba9d1023ed7(input: support::Input) -> usize {
        let result = native_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a4451ba9d1023ed7"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a4451ba9d1023ed7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A4451BA9D1023ED7,
        GROUP_NAME,
        "count_rust_a_z_12_d_a4451ba9d1023ed7"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a4451ba9d1023ed7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a4451ba9d1023ed7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a4451ba9d1023ed7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a4451ba9d1023ed7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a4451ba9d1023ed7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a4451ba9d1023ed7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a4451ba9d1023ed7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a4451ba9d1023ed7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a4451ba9d1023ed7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a4451ba9d1023ed7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a4451ba9d1023ed7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a4451ba9d1023ed7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a4451ba9d1023ed7)]
    fn rust_a4451ba9d1023ed7(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a4451ba9d1023ed7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a4451ba9d1023ed7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A4451BA9D1023ED7,
        GROUP_NAME,
        "count_rust_a_z_12_d_a4451ba9d1023ed7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a4451ba9d1023ed7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a4451ba9d1023ed7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a4451ba9d1023ed7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a4451ba9d1023ed7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a4451ba9d1023ed7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a4451ba9d1023ed7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a4451ba9d1023ed7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a4451ba9d1023ed7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a4451ba9d1023ed7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a4451ba9d1023ed7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a4451ba9d1023ed7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a4451ba9d1023ed7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a4451ba9d1023ed7)]
    fn reference_a4451ba9d1023ed7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a4451ba9d1023ed7"
        );
        std::hint::black_box(result)
    }
    fn setup_native_1d4f66f469aa1f4c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_1D4F66F469AA1F4C,
        GROUP_NAME,
        "count_dotnet_x00_x1f_ue000_uf8ff_1d4f66f469aa1f4c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_1d4f66f469aa1f4c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_1d4f66f469aa1f4c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_1d4f66f469aa1f4c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_1d4f66f469aa1f4c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_1d4f66f469aa1f4c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_1d4f66f469aa1f4c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_1d4f66f469aa1f4c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_1d4f66f469aa1f4c)]
    #[bench::space_run(args = (8usize), setup = setup_native_1d4f66f469aa1f4c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_1d4f66f469aa1f4c)]
    #[bench::alternating(args = (10usize), setup = setup_native_1d4f66f469aa1f4c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_1d4f66f469aa1f4c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_1d4f66f469aa1f4c)]
    fn native_1d4f66f469aa1f4c(input: support::Input) -> usize {
        let result = native_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_1d4f66f469aa1f4c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1d4f66f469aa1f4c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1D4F66F469AA1F4C,
        GROUP_NAME,
        "count_rust_x00_x1f_ue000_uf8ff_1d4f66f469aa1f4c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1d4f66f469aa1f4c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1d4f66f469aa1f4c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1d4f66f469aa1f4c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1d4f66f469aa1f4c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1d4f66f469aa1f4c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1d4f66f469aa1f4c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1d4f66f469aa1f4c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1d4f66f469aa1f4c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1d4f66f469aa1f4c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1d4f66f469aa1f4c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1d4f66f469aa1f4c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1d4f66f469aa1f4c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1d4f66f469aa1f4c)]
    fn rust_1d4f66f469aa1f4c(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1d4f66f469aa1f4c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1d4f66f469aa1f4c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1D4F66F469AA1F4C,
        GROUP_NAME,
        "count_rust_x00_x1f_ue000_uf8ff_1d4f66f469aa1f4c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1d4f66f469aa1f4c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1d4f66f469aa1f4c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1d4f66f469aa1f4c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1d4f66f469aa1f4c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1d4f66f469aa1f4c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1d4f66f469aa1f4c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1d4f66f469aa1f4c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1d4f66f469aa1f4c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1d4f66f469aa1f4c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1d4f66f469aa1f4c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1d4f66f469aa1f4c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1d4f66f469aa1f4c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1d4f66f469aa1f4c)]
    fn reference_1d4f66f469aa1f4c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1d4f66f469aa1f4c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_4311834f6b698ba0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_4311834F6B698BA0,
        GROUP_NAME,
        "count_dotnet_d_6_d_2_4311834f6b698ba0"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_4311834f6b698ba0)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_4311834f6b698ba0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_4311834f6b698ba0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_4311834f6b698ba0)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_4311834f6b698ba0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_4311834f6b698ba0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_4311834f6b698ba0)]
    #[bench::zero_run(args = (7usize), setup = setup_native_4311834f6b698ba0)]
    #[bench::space_run(args = (8usize), setup = setup_native_4311834f6b698ba0)]
    #[bench::newline_run(args = (9usize), setup = setup_native_4311834f6b698ba0)]
    #[bench::alternating(args = (10usize), setup = setup_native_4311834f6b698ba0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_4311834f6b698ba0)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_4311834f6b698ba0)]
    fn native_4311834f6b698ba0(input: support::Input) -> usize {
        let result = native_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_4311834f6b698ba0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4311834f6b698ba0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4311834F6B698BA0,
        GROUP_NAME,
        "count_rust_d_6_d_2_4311834f6b698ba0"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4311834f6b698ba0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4311834f6b698ba0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4311834f6b698ba0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4311834f6b698ba0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4311834f6b698ba0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4311834f6b698ba0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4311834f6b698ba0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4311834f6b698ba0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4311834f6b698ba0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4311834f6b698ba0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4311834f6b698ba0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4311834f6b698ba0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4311834f6b698ba0)]
    fn rust_4311834f6b698ba0(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4311834f6b698ba0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4311834f6b698ba0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4311834F6B698BA0,
        GROUP_NAME,
        "count_rust_d_6_d_2_4311834f6b698ba0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4311834f6b698ba0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4311834f6b698ba0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4311834f6b698ba0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4311834f6b698ba0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4311834f6b698ba0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4311834f6b698ba0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4311834f6b698ba0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4311834f6b698ba0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4311834f6b698ba0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4311834f6b698ba0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4311834f6b698ba0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4311834f6b698ba0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4311834f6b698ba0)]
    fn reference_4311834f6b698ba0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4311834f6b698ba0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_86703ca61ff36b48(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_86703CA61FF36B48, GROUP_NAME, "count_rust_s_86703ca61ff36b48")]
    #[bench::empty(args = (0usize), setup = setup_rust_86703ca61ff36b48)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_86703ca61ff36b48)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_86703ca61ff36b48)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_86703ca61ff36b48)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_86703ca61ff36b48)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_86703ca61ff36b48)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_86703ca61ff36b48)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_86703ca61ff36b48)]
    #[bench::space_run(args = (8usize), setup = setup_rust_86703ca61ff36b48)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_86703ca61ff36b48)]
    #[bench::alternating(args = (10usize), setup = setup_rust_86703ca61ff36b48)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_86703ca61ff36b48)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_86703ca61ff36b48)]
    fn rust_86703ca61ff36b48(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_86703ca61ff36b48"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_86703ca61ff36b48(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_86703CA61FF36B48,
        GROUP_NAME,
        "count_rust_s_86703ca61ff36b48"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_86703ca61ff36b48)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_86703ca61ff36b48)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_86703ca61ff36b48)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_86703ca61ff36b48)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_86703ca61ff36b48)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_86703ca61ff36b48)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_86703ca61ff36b48)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_86703ca61ff36b48)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_86703ca61ff36b48)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_86703ca61ff36b48)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_86703ca61ff36b48)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_86703ca61ff36b48)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_86703ca61ff36b48)]
    fn reference_86703ca61ff36b48(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_86703ca61ff36b48"
        );
        std::hint::black_box(result)
    }
    fn setup_native_55f5f4861ca0fa79(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_55F5F4861CA0FA79,
        GROUP_NAME,
        "count_dotnet_s_p_cc_55f5f4861ca0fa79"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_55f5f4861ca0fa79)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_55f5f4861ca0fa79)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_55f5f4861ca0fa79)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_55f5f4861ca0fa79)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_55f5f4861ca0fa79)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_55f5f4861ca0fa79)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_55f5f4861ca0fa79)]
    #[bench::zero_run(args = (7usize), setup = setup_native_55f5f4861ca0fa79)]
    #[bench::space_run(args = (8usize), setup = setup_native_55f5f4861ca0fa79)]
    #[bench::newline_run(args = (9usize), setup = setup_native_55f5f4861ca0fa79)]
    #[bench::alternating(args = (10usize), setup = setup_native_55f5f4861ca0fa79)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_55f5f4861ca0fa79)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_55f5f4861ca0fa79)]
    fn native_55f5f4861ca0fa79(input: support::Input) -> usize {
        let result = native_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_55f5f4861ca0fa79"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_55f5f4861ca0fa79(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_55F5F4861CA0FA79,
        GROUP_NAME,
        "count_rust_s_p_cc_55f5f4861ca0fa79"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_55f5f4861ca0fa79)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_55f5f4861ca0fa79)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_55f5f4861ca0fa79)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_55f5f4861ca0fa79)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_55f5f4861ca0fa79)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_55f5f4861ca0fa79)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_55f5f4861ca0fa79)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_55f5f4861ca0fa79)]
    #[bench::space_run(args = (8usize), setup = setup_rust_55f5f4861ca0fa79)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_55f5f4861ca0fa79)]
    #[bench::alternating(args = (10usize), setup = setup_rust_55f5f4861ca0fa79)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_55f5f4861ca0fa79)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_55f5f4861ca0fa79)]
    fn rust_55f5f4861ca0fa79(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_55f5f4861ca0fa79"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_55f5f4861ca0fa79(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_55F5F4861CA0FA79,
        GROUP_NAME,
        "count_rust_s_p_cc_55f5f4861ca0fa79"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_55f5f4861ca0fa79)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_55f5f4861ca0fa79)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_55f5f4861ca0fa79)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_55f5f4861ca0fa79)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_55f5f4861ca0fa79)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_55f5f4861ca0fa79)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_55f5f4861ca0fa79)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_55f5f4861ca0fa79)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_55f5f4861ca0fa79)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_55f5f4861ca0fa79)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_55f5f4861ca0fa79)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_55f5f4861ca0fa79)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_55f5f4861ca0fa79)]
    fn reference_55f5f4861ca0fa79(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_55f5f4861ca0fa79"
        );
        std::hint::black_box(result)
    }
    fn setup_native_9ee8209c3daf456b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_9EE8209C3DAF456B,
        GROUP_NAME,
        "count_dotnet_s_0_9_s_9ee8209c3daf456b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_9ee8209c3daf456b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_9ee8209c3daf456b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_9ee8209c3daf456b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_9ee8209c3daf456b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_9ee8209c3daf456b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_9ee8209c3daf456b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_9ee8209c3daf456b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_9ee8209c3daf456b)]
    #[bench::space_run(args = (8usize), setup = setup_native_9ee8209c3daf456b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_9ee8209c3daf456b)]
    #[bench::alternating(args = (10usize), setup = setup_native_9ee8209c3daf456b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_9ee8209c3daf456b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_9ee8209c3daf456b)]
    fn native_9ee8209c3daf456b(input: support::Input) -> usize {
        let result = native_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_9ee8209c3daf456b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9ee8209c3daf456b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9EE8209C3DAF456B,
        GROUP_NAME,
        "count_rust_s_0_9_s_9ee8209c3daf456b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9ee8209c3daf456b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9ee8209c3daf456b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9ee8209c3daf456b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9ee8209c3daf456b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9ee8209c3daf456b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9ee8209c3daf456b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9ee8209c3daf456b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9ee8209c3daf456b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9ee8209c3daf456b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9ee8209c3daf456b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9ee8209c3daf456b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9ee8209c3daf456b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9ee8209c3daf456b)]
    fn rust_9ee8209c3daf456b(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9ee8209c3daf456b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9ee8209c3daf456b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9EE8209C3DAF456B,
        GROUP_NAME,
        "count_rust_s_0_9_s_9ee8209c3daf456b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9ee8209c3daf456b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9ee8209c3daf456b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9ee8209c3daf456b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9ee8209c3daf456b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9ee8209c3daf456b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9ee8209c3daf456b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9ee8209c3daf456b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9ee8209c3daf456b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9ee8209c3daf456b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9ee8209c3daf456b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9ee8209c3daf456b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9ee8209c3daf456b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9ee8209c3daf456b)]
    fn reference_9ee8209c3daf456b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9ee8209c3daf456b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d48b9595778f4394(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D48B9595778F4394,
        GROUP_NAME,
        "count_dotnet_s_successfully_registered_ur_d48b9595778f4394"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d48b9595778f4394)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d48b9595778f4394)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d48b9595778f4394)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d48b9595778f4394)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d48b9595778f4394)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d48b9595778f4394)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d48b9595778f4394)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d48b9595778f4394)]
    #[bench::space_run(args = (8usize), setup = setup_native_d48b9595778f4394)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d48b9595778f4394)]
    #[bench::alternating(args = (10usize), setup = setup_native_d48b9595778f4394)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d48b9595778f4394)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d48b9595778f4394)]
    fn native_d48b9595778f4394(input: support::Input) -> usize {
        let result = native_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d48b9595778f4394"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d48b9595778f4394(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D48B9595778F4394,
        GROUP_NAME,
        "count_rust_s_successfully_registered_ur_d48b9595778f4394"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d48b9595778f4394)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d48b9595778f4394)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d48b9595778f4394)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d48b9595778f4394)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d48b9595778f4394)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d48b9595778f4394)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d48b9595778f4394)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d48b9595778f4394)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d48b9595778f4394)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d48b9595778f4394)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d48b9595778f4394)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d48b9595778f4394)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d48b9595778f4394)]
    fn rust_d48b9595778f4394(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d48b9595778f4394"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d48b9595778f4394(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D48B9595778F4394,
        GROUP_NAME,
        "count_rust_s_successfully_registered_ur_d48b9595778f4394"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d48b9595778f4394)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d48b9595778f4394)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d48b9595778f4394)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d48b9595778f4394)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d48b9595778f4394)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d48b9595778f4394)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d48b9595778f4394)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d48b9595778f4394)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d48b9595778f4394)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d48b9595778f4394)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d48b9595778f4394)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d48b9595778f4394)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d48b9595778f4394)]
    fn reference_d48b9595778f4394(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d48b9595778f4394"
        );
        std::hint::black_box(result)
    }
    fn setup_native_039713f7da5b3fa3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_039713F7DA5B3FA3,
        GROUP_NAME,
        "count_dotnet_pattern_039713f7da5b3fa3"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_039713f7da5b3fa3)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_039713f7da5b3fa3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_039713f7da5b3fa3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_039713f7da5b3fa3)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_039713f7da5b3fa3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_039713f7da5b3fa3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_039713f7da5b3fa3)]
    #[bench::zero_run(args = (7usize), setup = setup_native_039713f7da5b3fa3)]
    #[bench::space_run(args = (8usize), setup = setup_native_039713f7da5b3fa3)]
    #[bench::newline_run(args = (9usize), setup = setup_native_039713f7da5b3fa3)]
    #[bench::alternating(args = (10usize), setup = setup_native_039713f7da5b3fa3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_039713f7da5b3fa3)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_039713f7da5b3fa3)]
    fn native_039713f7da5b3fa3(input: support::Input) -> usize {
        let result = native_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_039713f7da5b3fa3"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_039713f7da5b3fa3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_039713F7DA5B3FA3,
        GROUP_NAME,
        "count_rust_pattern_039713f7da5b3fa3"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_039713f7da5b3fa3)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_039713f7da5b3fa3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_039713f7da5b3fa3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_039713f7da5b3fa3)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_039713f7da5b3fa3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_039713f7da5b3fa3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_039713f7da5b3fa3)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_039713f7da5b3fa3)]
    #[bench::space_run(args = (8usize), setup = setup_rust_039713f7da5b3fa3)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_039713f7da5b3fa3)]
    #[bench::alternating(args = (10usize), setup = setup_rust_039713f7da5b3fa3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_039713f7da5b3fa3)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_039713f7da5b3fa3)]
    fn rust_039713f7da5b3fa3(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_039713f7da5b3fa3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_039713f7da5b3fa3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_039713F7DA5B3FA3,
        GROUP_NAME,
        "count_rust_pattern_039713f7da5b3fa3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_039713f7da5b3fa3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_039713f7da5b3fa3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_039713f7da5b3fa3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_039713f7da5b3fa3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_039713f7da5b3fa3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_039713f7da5b3fa3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_039713f7da5b3fa3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_039713f7da5b3fa3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_039713f7da5b3fa3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_039713f7da5b3fa3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_039713f7da5b3fa3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_039713f7da5b3fa3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_039713f7da5b3fa3)]
    fn reference_039713f7da5b3fa3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_039713f7da5b3fa3"
        );
        std::hint::black_box(result)
    }
    fn setup_native_fbab4ded09d3eac5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_FBAB4DED09D3EAC5,
        GROUP_NAME,
        "count_dotnet_s_now_listening_on_fbab4ded09d3eac5"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_fbab4ded09d3eac5)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_fbab4ded09d3eac5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_fbab4ded09d3eac5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_fbab4ded09d3eac5)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_fbab4ded09d3eac5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_fbab4ded09d3eac5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_fbab4ded09d3eac5)]
    #[bench::zero_run(args = (7usize), setup = setup_native_fbab4ded09d3eac5)]
    #[bench::space_run(args = (8usize), setup = setup_native_fbab4ded09d3eac5)]
    #[bench::newline_run(args = (9usize), setup = setup_native_fbab4ded09d3eac5)]
    #[bench::alternating(args = (10usize), setup = setup_native_fbab4ded09d3eac5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_fbab4ded09d3eac5)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_fbab4ded09d3eac5)]
    fn native_fbab4ded09d3eac5(input: support::Input) -> usize {
        let result = native_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_fbab4ded09d3eac5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_fbab4ded09d3eac5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_FBAB4DED09D3EAC5,
        GROUP_NAME,
        "count_rust_s_now_listening_on_fbab4ded09d3eac5"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_fbab4ded09d3eac5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_fbab4ded09d3eac5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_fbab4ded09d3eac5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_fbab4ded09d3eac5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_fbab4ded09d3eac5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_fbab4ded09d3eac5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_fbab4ded09d3eac5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_fbab4ded09d3eac5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_fbab4ded09d3eac5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_fbab4ded09d3eac5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_fbab4ded09d3eac5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_fbab4ded09d3eac5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_fbab4ded09d3eac5)]
    fn rust_fbab4ded09d3eac5(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_fbab4ded09d3eac5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_fbab4ded09d3eac5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FBAB4DED09D3EAC5,
        GROUP_NAME,
        "count_rust_s_now_listening_on_fbab4ded09d3eac5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_fbab4ded09d3eac5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_fbab4ded09d3eac5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_fbab4ded09d3eac5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_fbab4ded09d3eac5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_fbab4ded09d3eac5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_fbab4ded09d3eac5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_fbab4ded09d3eac5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_fbab4ded09d3eac5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_fbab4ded09d3eac5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_fbab4ded09d3eac5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_fbab4ded09d3eac5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_fbab4ded09d3eac5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_fbab4ded09d3eac5)]
    fn reference_fbab4ded09d3eac5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_fbab4ded09d3eac5"
        );
        std::hint::black_box(result)
    }
    fn setup_native_4e366a9ee345896c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_4E366A9EE345896C,
        GROUP_NAME,
        "count_dotnet_s_debug_proxy_for_4e366a9ee345896c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_4e366a9ee345896c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_4e366a9ee345896c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_4e366a9ee345896c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_4e366a9ee345896c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_4e366a9ee345896c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_4e366a9ee345896c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_4e366a9ee345896c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_4e366a9ee345896c)]
    #[bench::space_run(args = (8usize), setup = setup_native_4e366a9ee345896c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_4e366a9ee345896c)]
    #[bench::alternating(args = (10usize), setup = setup_native_4e366a9ee345896c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_4e366a9ee345896c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_4e366a9ee345896c)]
    fn native_4e366a9ee345896c(input: support::Input) -> usize {
        let result = native_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_4e366a9ee345896c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4e366a9ee345896c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4E366A9EE345896C,
        GROUP_NAME,
        "count_rust_s_debug_proxy_for_4e366a9ee345896c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4e366a9ee345896c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4e366a9ee345896c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4e366a9ee345896c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4e366a9ee345896c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4e366a9ee345896c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4e366a9ee345896c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4e366a9ee345896c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4e366a9ee345896c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4e366a9ee345896c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4e366a9ee345896c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4e366a9ee345896c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4e366a9ee345896c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4e366a9ee345896c)]
    fn rust_4e366a9ee345896c(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4e366a9ee345896c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4e366a9ee345896c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4E366A9EE345896C,
        GROUP_NAME,
        "count_rust_s_debug_proxy_for_4e366a9ee345896c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4e366a9ee345896c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4e366a9ee345896c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4e366a9ee345896c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4e366a9ee345896c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4e366a9ee345896c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4e366a9ee345896c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4e366a9ee345896c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4e366a9ee345896c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4e366a9ee345896c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4e366a9ee345896c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4e366a9ee345896c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4e366a9ee345896c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4e366a9ee345896c)]
    fn reference_4e366a9ee345896c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4e366a9ee345896c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_5f7e771d11bd5a8e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_5F7E771D11BD5A8E,
        GROUP_NAME,
        "count_dotnet_s_s_5f7e771d11bd5a8e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_5f7e771d11bd5a8e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_5f7e771d11bd5a8e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_5f7e771d11bd5a8e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_5f7e771d11bd5a8e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_5f7e771d11bd5a8e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_5f7e771d11bd5a8e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_5f7e771d11bd5a8e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_5f7e771d11bd5a8e)]
    #[bench::space_run(args = (8usize), setup = setup_native_5f7e771d11bd5a8e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_5f7e771d11bd5a8e)]
    #[bench::alternating(args = (10usize), setup = setup_native_5f7e771d11bd5a8e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_5f7e771d11bd5a8e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_5f7e771d11bd5a8e)]
    fn native_5f7e771d11bd5a8e(input: support::Input) -> usize {
        let result = native_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_5f7e771d11bd5a8e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5f7e771d11bd5a8e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_5F7E771D11BD5A8E, GROUP_NAME, "count_rust_s_s_5f7e771d11bd5a8e")]
    #[bench::empty(args = (0usize), setup = setup_rust_5f7e771d11bd5a8e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5f7e771d11bd5a8e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5f7e771d11bd5a8e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5f7e771d11bd5a8e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5f7e771d11bd5a8e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5f7e771d11bd5a8e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5f7e771d11bd5a8e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5f7e771d11bd5a8e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5f7e771d11bd5a8e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5f7e771d11bd5a8e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5f7e771d11bd5a8e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5f7e771d11bd5a8e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5f7e771d11bd5a8e)]
    fn rust_5f7e771d11bd5a8e(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5f7e771d11bd5a8e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5f7e771d11bd5a8e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5F7E771D11BD5A8E,
        GROUP_NAME,
        "count_rust_s_s_5f7e771d11bd5a8e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5f7e771d11bd5a8e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5f7e771d11bd5a8e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5f7e771d11bd5a8e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5f7e771d11bd5a8e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5f7e771d11bd5a8e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5f7e771d11bd5a8e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5f7e771d11bd5a8e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5f7e771d11bd5a8e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5f7e771d11bd5a8e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5f7e771d11bd5a8e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5f7e771d11bd5a8e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5f7e771d11bd5a8e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5f7e771d11bd5a8e)]
    fn reference_5f7e771d11bd5a8e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5f7e771d11bd5a8e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_740d5108259ced12(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_740D5108259CED12,
        GROUP_NAME,
        "count_dotnet_s_application_started_press_740d5108259ced12"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_740d5108259ced12)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_740d5108259ced12)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_740d5108259ced12)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_740d5108259ced12)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_740d5108259ced12)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_740d5108259ced12)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_740d5108259ced12)]
    #[bench::zero_run(args = (7usize), setup = setup_native_740d5108259ced12)]
    #[bench::space_run(args = (8usize), setup = setup_native_740d5108259ced12)]
    #[bench::newline_run(args = (9usize), setup = setup_native_740d5108259ced12)]
    #[bench::alternating(args = (10usize), setup = setup_native_740d5108259ced12)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_740d5108259ced12)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_740d5108259ced12)]
    fn native_740d5108259ced12(input: support::Input) -> usize {
        let result = native_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_740d5108259ced12"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_740d5108259ced12(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_740D5108259CED12,
        GROUP_NAME,
        "count_rust_s_application_started_press_740d5108259ced12"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_740d5108259ced12)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_740d5108259ced12)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_740d5108259ced12)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_740d5108259ced12)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_740d5108259ced12)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_740d5108259ced12)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_740d5108259ced12)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_740d5108259ced12)]
    #[bench::space_run(args = (8usize), setup = setup_rust_740d5108259ced12)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_740d5108259ced12)]
    #[bench::alternating(args = (10usize), setup = setup_rust_740d5108259ced12)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_740d5108259ced12)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_740d5108259ced12)]
    fn rust_740d5108259ced12(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_740d5108259ced12"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_740d5108259ced12(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_740D5108259CED12,
        GROUP_NAME,
        "count_rust_s_application_started_press_740d5108259ced12"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_740d5108259ced12)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_740d5108259ced12)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_740d5108259ced12)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_740d5108259ced12)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_740d5108259ced12)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_740d5108259ced12)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_740d5108259ced12)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_740d5108259ced12)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_740d5108259ced12)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_740d5108259ced12)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_740d5108259ced12)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_740d5108259ced12)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_740d5108259ced12)]
    fn reference_740d5108259ced12(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_740d5108259ced12"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e800003d1d211449(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E800003D1D211449,
        GROUP_NAME,
        "count_dotnet_s_version_s_args_e800003d1d211449"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e800003d1d211449)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e800003d1d211449)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e800003d1d211449)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e800003d1d211449)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e800003d1d211449)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e800003d1d211449)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e800003d1d211449)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e800003d1d211449)]
    #[bench::space_run(args = (8usize), setup = setup_native_e800003d1d211449)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e800003d1d211449)]
    #[bench::alternating(args = (10usize), setup = setup_native_e800003d1d211449)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e800003d1d211449)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e800003d1d211449)]
    fn native_e800003d1d211449(input: support::Input) -> usize {
        let result = native_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e800003d1d211449"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e800003d1d211449(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E800003D1D211449,
        GROUP_NAME,
        "count_rust_s_version_s_args_e800003d1d211449"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e800003d1d211449)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e800003d1d211449)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e800003d1d211449)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e800003d1d211449)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e800003d1d211449)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e800003d1d211449)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e800003d1d211449)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e800003d1d211449)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e800003d1d211449)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e800003d1d211449)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e800003d1d211449)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e800003d1d211449)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e800003d1d211449)]
    fn rust_e800003d1d211449(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e800003d1d211449"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e800003d1d211449(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E800003D1D211449,
        GROUP_NAME,
        "count_rust_s_version_s_args_e800003d1d211449"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e800003d1d211449)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e800003d1d211449)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e800003d1d211449)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e800003d1d211449)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e800003d1d211449)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e800003d1d211449)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e800003d1d211449)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e800003d1d211449)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e800003d1d211449)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e800003d1d211449)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e800003d1d211449)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e800003d1d211449)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e800003d1d211449)]
    fn reference_e800003d1d211449(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e800003d1d211449"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4f4d8f9d7f0053ae(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4F4D8F9D7F0053AE,
        GROUP_NAME,
        "count_rust_s_async_s_s_4f4d8f9d7f0053ae"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4f4d8f9d7f0053ae)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4f4d8f9d7f0053ae)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4f4d8f9d7f0053ae)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4f4d8f9d7f0053ae)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4f4d8f9d7f0053ae)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4f4d8f9d7f0053ae)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4f4d8f9d7f0053ae)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4f4d8f9d7f0053ae)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4f4d8f9d7f0053ae)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4f4d8f9d7f0053ae)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4f4d8f9d7f0053ae)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4f4d8f9d7f0053ae)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4f4d8f9d7f0053ae)]
    fn rust_4f4d8f9d7f0053ae(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4f4d8f9d7f0053ae"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4f4d8f9d7f0053ae(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4F4D8F9D7F0053AE,
        GROUP_NAME,
        "count_rust_s_async_s_s_4f4d8f9d7f0053ae"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4f4d8f9d7f0053ae)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4f4d8f9d7f0053ae)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4f4d8f9d7f0053ae)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4f4d8f9d7f0053ae)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4f4d8f9d7f0053ae)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4f4d8f9d7f0053ae)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4f4d8f9d7f0053ae)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4f4d8f9d7f0053ae)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4f4d8f9d7f0053ae)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4f4d8f9d7f0053ae)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4f4d8f9d7f0053ae)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4f4d8f9d7f0053ae)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4f4d8f9d7f0053ae)]
    fn reference_4f4d8f9d7f0053ae(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4f4d8f9d7f0053ae"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b8f59533e0bfc87d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_B8F59533E0BFC87D, GROUP_NAME, "count_rust_s_s_b8f59533e0bfc87d")]
    #[bench::empty(args = (0usize), setup = setup_rust_b8f59533e0bfc87d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b8f59533e0bfc87d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b8f59533e0bfc87d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b8f59533e0bfc87d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b8f59533e0bfc87d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b8f59533e0bfc87d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b8f59533e0bfc87d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b8f59533e0bfc87d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b8f59533e0bfc87d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b8f59533e0bfc87d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b8f59533e0bfc87d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b8f59533e0bfc87d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b8f59533e0bfc87d)]
    fn rust_b8f59533e0bfc87d(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b8f59533e0bfc87d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b8f59533e0bfc87d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B8F59533E0BFC87D,
        GROUP_NAME,
        "count_rust_s_s_b8f59533e0bfc87d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b8f59533e0bfc87d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b8f59533e0bfc87d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b8f59533e0bfc87d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b8f59533e0bfc87d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b8f59533e0bfc87d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b8f59533e0bfc87d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b8f59533e0bfc87d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b8f59533e0bfc87d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b8f59533e0bfc87d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b8f59533e0bfc87d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b8f59533e0bfc87d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b8f59533e0bfc87d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b8f59533e0bfc87d)]
    fn reference_b8f59533e0bfc87d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b8f59533e0bfc87d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e26f558ea68635ed(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E26F558EA68635ED,
        GROUP_NAME,
        "count_dotnet_s_region_s_e26f558ea68635ed"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e26f558ea68635ed)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e26f558ea68635ed)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e26f558ea68635ed)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e26f558ea68635ed)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e26f558ea68635ed)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e26f558ea68635ed)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e26f558ea68635ed)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e26f558ea68635ed)]
    #[bench::space_run(args = (8usize), setup = setup_native_e26f558ea68635ed)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e26f558ea68635ed)]
    #[bench::alternating(args = (10usize), setup = setup_native_e26f558ea68635ed)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e26f558ea68635ed)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e26f558ea68635ed)]
    fn native_e26f558ea68635ed(input: support::Input) -> usize {
        let result = native_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e26f558ea68635ed"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e26f558ea68635ed(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E26F558EA68635ED,
        GROUP_NAME,
        "count_rust_s_region_s_e26f558ea68635ed"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e26f558ea68635ed)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e26f558ea68635ed)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e26f558ea68635ed)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e26f558ea68635ed)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e26f558ea68635ed)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e26f558ea68635ed)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e26f558ea68635ed)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e26f558ea68635ed)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e26f558ea68635ed)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e26f558ea68635ed)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e26f558ea68635ed)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e26f558ea68635ed)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e26f558ea68635ed)]
    fn rust_e26f558ea68635ed(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e26f558ea68635ed"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e26f558ea68635ed(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E26F558EA68635ED,
        GROUP_NAME,
        "count_rust_s_region_s_e26f558ea68635ed"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e26f558ea68635ed)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e26f558ea68635ed)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e26f558ea68635ed)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e26f558ea68635ed)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e26f558ea68635ed)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e26f558ea68635ed)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e26f558ea68635ed)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e26f558ea68635ed)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e26f558ea68635ed)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e26f558ea68635ed)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e26f558ea68635ed)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e26f558ea68635ed)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e26f558ea68635ed)]
    fn reference_e26f558ea68635ed(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e26f558ea68635ed"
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
                criterion::BenchmarkId::new(NATIVE_035F7C19E3D112D1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_035f7c19e3d112d1(regime);
                    bencher.iter(|| native_035f7c19e3d112d1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_035F7C19E3D112D1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_035f7c19e3d112d1(regime);
                    bencher.iter(|| rust_035f7c19e3d112d1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_035F7C19E3D112D1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_035f7c19e3d112d1(regime);
                    bencher.iter(|| reference_035f7c19e3d112d1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B0AEDDCFDC47B72E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b0aeddcfdc47b72e(regime);
                    bencher.iter(|| native_b0aeddcfdc47b72e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B0AEDDCFDC47B72E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b0aeddcfdc47b72e(regime);
                    bencher.iter(|| rust_b0aeddcfdc47b72e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B0AEDDCFDC47B72E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b0aeddcfdc47b72e(regime);
                    bencher.iter(|| reference_b0aeddcfdc47b72e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_63993A54553B3C2E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_63993a54553b3c2e(regime);
                    bencher.iter(|| rust_63993a54553b3c2e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_63993A54553B3C2E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_63993a54553b3c2e(regime);
                    bencher.iter(|| reference_63993a54553b3c2e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A1F1EE991E37FCE7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a1f1ee991e37fce7(regime);
                    bencher.iter(|| rust_a1f1ee991e37fce7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A1F1EE991E37FCE7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a1f1ee991e37fce7(regime);
                    bencher.iter(|| reference_a1f1ee991e37fce7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C6F1BE5CCE210A31.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c6f1be5cce210a31(regime);
                    bencher.iter(|| rust_c6f1be5cce210a31(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C6F1BE5CCE210A31.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c6f1be5cce210a31(regime);
                    bencher.iter(|| reference_c6f1be5cce210a31(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_2B6BDD8DE3D13234.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_2b6bdd8de3d13234(regime);
                    bencher.iter(|| native_2b6bdd8de3d13234(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2B6BDD8DE3D13234.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2b6bdd8de3d13234(regime);
                    bencher.iter(|| rust_2b6bdd8de3d13234(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2B6BDD8DE3D13234.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2b6bdd8de3d13234(regime);
                    bencher.iter(|| reference_2b6bdd8de3d13234(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_8D36E1DF54D555B2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_8d36e1df54d555b2(regime);
                    bencher.iter(|| native_8d36e1df54d555b2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8D36E1DF54D555B2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8d36e1df54d555b2(regime);
                    bencher.iter(|| rust_8d36e1df54d555b2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8D36E1DF54D555B2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8d36e1df54d555b2(regime);
                    bencher.iter(|| reference_8d36e1df54d555b2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B4553AA67E910D69.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b4553aa67e910d69(regime);
                    bencher.iter(|| native_b4553aa67e910d69(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B4553AA67E910D69.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b4553aa67e910d69(regime);
                    bencher.iter(|| rust_b4553aa67e910d69(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B4553AA67E910D69.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b4553aa67e910d69(regime);
                    bencher.iter(|| reference_b4553aa67e910d69(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_19D68E1F381FCD25.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_19d68e1f381fcd25(regime);
                    bencher.iter(|| rust_19d68e1f381fcd25(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_19D68E1F381FCD25.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_19d68e1f381fcd25(regime);
                    bencher.iter(|| reference_19d68e1f381fcd25(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_DB1F7E1812E281CC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_db1f7e1812e281cc(regime);
                    bencher.iter(|| native_db1f7e1812e281cc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DB1F7E1812E281CC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_db1f7e1812e281cc(regime);
                    bencher.iter(|| rust_db1f7e1812e281cc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DB1F7E1812E281CC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_db1f7e1812e281cc(regime);
                    bencher.iter(|| reference_db1f7e1812e281cc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5ACD59974BD0FE92.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5acd59974bd0fe92(regime);
                    bencher.iter(|| rust_5acd59974bd0fe92(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5ACD59974BD0FE92.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5acd59974bd0fe92(regime);
                    bencher.iter(|| reference_5acd59974bd0fe92(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_413EB267B49482C7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_413eb267b49482c7(regime);
                    bencher.iter(|| native_413eb267b49482c7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_413EB267B49482C7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_413eb267b49482c7(regime);
                    bencher.iter(|| rust_413eb267b49482c7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_413EB267B49482C7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_413eb267b49482c7(regime);
                    bencher.iter(|| reference_413eb267b49482c7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_8065024E55BE3E88.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_8065024e55be3e88(regime);
                    bencher.iter(|| native_8065024e55be3e88(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8065024E55BE3E88.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8065024e55be3e88(regime);
                    bencher.iter(|| rust_8065024e55be3e88(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8065024E55BE3E88.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8065024e55be3e88(regime);
                    bencher.iter(|| reference_8065024e55be3e88(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_9D8ABDD451E878D5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_9d8abdd451e878d5(regime);
                    bencher.iter(|| native_9d8abdd451e878d5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9D8ABDD451E878D5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9d8abdd451e878d5(regime);
                    bencher.iter(|| rust_9d8abdd451e878d5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9D8ABDD451E878D5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9d8abdd451e878d5(regime);
                    bencher.iter(|| reference_9d8abdd451e878d5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_6F24C5336720965B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_6f24c5336720965b(regime);
                    bencher.iter(|| native_6f24c5336720965b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6F24C5336720965B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6f24c5336720965b(regime);
                    bencher.iter(|| rust_6f24c5336720965b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6F24C5336720965B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6f24c5336720965b(regime);
                    bencher.iter(|| reference_6f24c5336720965b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_86FAC7E8FB1424D8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_86fac7e8fb1424d8(regime);
                    bencher.iter(|| native_86fac7e8fb1424d8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_86FAC7E8FB1424D8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_86fac7e8fb1424d8(regime);
                    bencher.iter(|| rust_86fac7e8fb1424d8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_86FAC7E8FB1424D8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_86fac7e8fb1424d8(regime);
                    bencher.iter(|| reference_86fac7e8fb1424d8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A4451BA9D1023ED7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a4451ba9d1023ed7(regime);
                    bencher.iter(|| native_a4451ba9d1023ed7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A4451BA9D1023ED7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a4451ba9d1023ed7(regime);
                    bencher.iter(|| rust_a4451ba9d1023ed7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A4451BA9D1023ED7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a4451ba9d1023ed7(regime);
                    bencher.iter(|| reference_a4451ba9d1023ed7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_1D4F66F469AA1F4C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_1d4f66f469aa1f4c(regime);
                    bencher.iter(|| native_1d4f66f469aa1f4c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1D4F66F469AA1F4C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1d4f66f469aa1f4c(regime);
                    bencher.iter(|| rust_1d4f66f469aa1f4c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1D4F66F469AA1F4C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1d4f66f469aa1f4c(regime);
                    bencher.iter(|| reference_1d4f66f469aa1f4c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_4311834F6B698BA0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_4311834f6b698ba0(regime);
                    bencher.iter(|| native_4311834f6b698ba0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4311834F6B698BA0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4311834f6b698ba0(regime);
                    bencher.iter(|| rust_4311834f6b698ba0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4311834F6B698BA0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4311834f6b698ba0(regime);
                    bencher.iter(|| reference_4311834f6b698ba0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_86703CA61FF36B48.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_86703ca61ff36b48(regime);
                    bencher.iter(|| rust_86703ca61ff36b48(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_86703CA61FF36B48.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_86703ca61ff36b48(regime);
                    bencher.iter(|| reference_86703ca61ff36b48(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_55F5F4861CA0FA79.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_55f5f4861ca0fa79(regime);
                    bencher.iter(|| native_55f5f4861ca0fa79(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_55F5F4861CA0FA79.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_55f5f4861ca0fa79(regime);
                    bencher.iter(|| rust_55f5f4861ca0fa79(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_55F5F4861CA0FA79.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_55f5f4861ca0fa79(regime);
                    bencher.iter(|| reference_55f5f4861ca0fa79(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_9EE8209C3DAF456B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_9ee8209c3daf456b(regime);
                    bencher.iter(|| native_9ee8209c3daf456b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9EE8209C3DAF456B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9ee8209c3daf456b(regime);
                    bencher.iter(|| rust_9ee8209c3daf456b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9EE8209C3DAF456B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9ee8209c3daf456b(regime);
                    bencher.iter(|| reference_9ee8209c3daf456b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D48B9595778F4394.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d48b9595778f4394(regime);
                    bencher.iter(|| native_d48b9595778f4394(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D48B9595778F4394.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d48b9595778f4394(regime);
                    bencher.iter(|| rust_d48b9595778f4394(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D48B9595778F4394.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d48b9595778f4394(regime);
                    bencher.iter(|| reference_d48b9595778f4394(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_039713F7DA5B3FA3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_039713f7da5b3fa3(regime);
                    bencher.iter(|| native_039713f7da5b3fa3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_039713F7DA5B3FA3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_039713f7da5b3fa3(regime);
                    bencher.iter(|| rust_039713f7da5b3fa3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_039713F7DA5B3FA3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_039713f7da5b3fa3(regime);
                    bencher.iter(|| reference_039713f7da5b3fa3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_FBAB4DED09D3EAC5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_fbab4ded09d3eac5(regime);
                    bencher.iter(|| native_fbab4ded09d3eac5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FBAB4DED09D3EAC5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_fbab4ded09d3eac5(regime);
                    bencher.iter(|| rust_fbab4ded09d3eac5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FBAB4DED09D3EAC5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_fbab4ded09d3eac5(regime);
                    bencher.iter(|| reference_fbab4ded09d3eac5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_4E366A9EE345896C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_4e366a9ee345896c(regime);
                    bencher.iter(|| native_4e366a9ee345896c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4E366A9EE345896C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4e366a9ee345896c(regime);
                    bencher.iter(|| rust_4e366a9ee345896c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4E366A9EE345896C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4e366a9ee345896c(regime);
                    bencher.iter(|| reference_4e366a9ee345896c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_5F7E771D11BD5A8E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_5f7e771d11bd5a8e(regime);
                    bencher.iter(|| native_5f7e771d11bd5a8e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5F7E771D11BD5A8E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5f7e771d11bd5a8e(regime);
                    bencher.iter(|| rust_5f7e771d11bd5a8e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5F7E771D11BD5A8E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5f7e771d11bd5a8e(regime);
                    bencher.iter(|| reference_5f7e771d11bd5a8e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_740D5108259CED12.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_740d5108259ced12(regime);
                    bencher.iter(|| native_740d5108259ced12(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_740D5108259CED12.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_740d5108259ced12(regime);
                    bencher.iter(|| rust_740d5108259ced12(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_740D5108259CED12.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_740d5108259ced12(regime);
                    bencher.iter(|| reference_740d5108259ced12(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E800003D1D211449.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e800003d1d211449(regime);
                    bencher.iter(|| native_e800003d1d211449(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E800003D1D211449.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e800003d1d211449(regime);
                    bencher.iter(|| rust_e800003d1d211449(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E800003D1D211449.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e800003d1d211449(regime);
                    bencher.iter(|| reference_e800003d1d211449(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4F4D8F9D7F0053AE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4f4d8f9d7f0053ae(regime);
                    bencher.iter(|| rust_4f4d8f9d7f0053ae(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4F4D8F9D7F0053AE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4f4d8f9d7f0053ae(regime);
                    bencher.iter(|| reference_4f4d8f9d7f0053ae(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B8F59533E0BFC87D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b8f59533e0bfc87d(regime);
                    bencher.iter(|| rust_b8f59533e0bfc87d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B8F59533E0BFC87D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b8f59533e0bfc87d(regime);
                    bencher.iter(|| reference_b8f59533e0bfc87d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E26F558EA68635ED.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e26f558ea68635ed(regime);
                    bencher.iter(|| native_e26f558ea68635ed(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E26F558EA68635ED.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e26f558ea68635ed(regime);
                    bencher.iter(|| rust_e26f558ea68635ed(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E26F558EA68635ED.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e26f558ea68635ed(regime);
                    bencher.iter(|| reference_e26f558ea68635ed(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_035F7C19E3D112D1 , RUST_035F7C19E3D112D1 , REFERENCE_035F7C19E3D112D1 , NATIVE_B0AEDDCFDC47B72E , RUST_B0AEDDCFDC47B72E , REFERENCE_B0AEDDCFDC47B72E , RUST_63993A54553B3C2E , REFERENCE_63993A54553B3C2E , RUST_A1F1EE991E37FCE7 , REFERENCE_A1F1EE991E37FCE7 , RUST_C6F1BE5CCE210A31 , REFERENCE_C6F1BE5CCE210A31 , NATIVE_2B6BDD8DE3D13234 , RUST_2B6BDD8DE3D13234 , REFERENCE_2B6BDD8DE3D13234 , NATIVE_8D36E1DF54D555B2 , RUST_8D36E1DF54D555B2 , REFERENCE_8D36E1DF54D555B2 , NATIVE_B4553AA67E910D69 , RUST_B4553AA67E910D69 , REFERENCE_B4553AA67E910D69 , RUST_19D68E1F381FCD25 , REFERENCE_19D68E1F381FCD25 , NATIVE_DB1F7E1812E281CC , RUST_DB1F7E1812E281CC , REFERENCE_DB1F7E1812E281CC , RUST_5ACD59974BD0FE92 , REFERENCE_5ACD59974BD0FE92 , NATIVE_413EB267B49482C7 , RUST_413EB267B49482C7 , REFERENCE_413EB267B49482C7 , NATIVE_8065024E55BE3E88 , RUST_8065024E55BE3E88 , REFERENCE_8065024E55BE3E88 , NATIVE_9D8ABDD451E878D5 , RUST_9D8ABDD451E878D5 , REFERENCE_9D8ABDD451E878D5 , NATIVE_6F24C5336720965B , RUST_6F24C5336720965B , REFERENCE_6F24C5336720965B , NATIVE_86FAC7E8FB1424D8 , RUST_86FAC7E8FB1424D8 , REFERENCE_86FAC7E8FB1424D8 , NATIVE_A4451BA9D1023ED7 , RUST_A4451BA9D1023ED7 , REFERENCE_A4451BA9D1023ED7 , NATIVE_1D4F66F469AA1F4C , RUST_1D4F66F469AA1F4C , REFERENCE_1D4F66F469AA1F4C , NATIVE_4311834F6B698BA0 , RUST_4311834F6B698BA0 , REFERENCE_4311834F6B698BA0 , RUST_86703CA61FF36B48 , REFERENCE_86703CA61FF36B48 , NATIVE_55F5F4861CA0FA79 , RUST_55F5F4861CA0FA79 , REFERENCE_55F5F4861CA0FA79 , NATIVE_9EE8209C3DAF456B , RUST_9EE8209C3DAF456B , REFERENCE_9EE8209C3DAF456B , NATIVE_D48B9595778F4394 , RUST_D48B9595778F4394 , REFERENCE_D48B9595778F4394 , NATIVE_039713F7DA5B3FA3 , RUST_039713F7DA5B3FA3 , REFERENCE_039713F7DA5B3FA3 , NATIVE_FBAB4DED09D3EAC5 , RUST_FBAB4DED09D3EAC5 , REFERENCE_FBAB4DED09D3EAC5 , NATIVE_4E366A9EE345896C , RUST_4E366A9EE345896C , REFERENCE_4E366A9EE345896C , NATIVE_5F7E771D11BD5A8E , RUST_5F7E771D11BD5A8E , REFERENCE_5F7E771D11BD5A8E , NATIVE_740D5108259CED12 , RUST_740D5108259CED12 , REFERENCE_740D5108259CED12 , NATIVE_E800003D1D211449 , RUST_E800003D1D211449 , REFERENCE_E800003D1D211449 , RUST_4F4D8F9D7F0053AE , REFERENCE_4F4D8F9D7F0053AE , RUST_B8F59533E0BFC87D , REFERENCE_B8F59533E0BFC87D , NATIVE_E26F558EA68635ED , RUST_E26F558EA68635ED , REFERENCE_E26F558EA68635ED] , } , } ,);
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
