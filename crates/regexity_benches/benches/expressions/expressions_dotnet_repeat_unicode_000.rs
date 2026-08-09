//! Count workloads for related dotnet expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_dotnet_repeat_unicode_000";
regexity::regex!(
    Native0,
    "((?<name>lib\\w+)\\s+(?<major>[0-9]+)\\.\\s*(?<minor>[0-9]+))",
    dialect = DotNet
);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(
    Rust0,
    "((?<name>lib\\w+)\\s+(?<major>[0-9]+)\\.\\s*(?<minor>[0-9]+))",
    dialect = Rust
);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(Native1, "(\\w+\\s\\S+)", dialect = DotNet);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "(\\w+\\s\\S+)", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(
    Native2,
    "(?<license>#region Disclaimer / License(?<licensebody>.+(?:Free Software Foundation)[^#]+)#endregion)",
    dialect = DotNet
);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(
    Rust2,
    "(?<license>#region Disclaimer / License(?<licensebody>.+(?:Free Software Foundation)[^#]+)#endregion)",
    dialect = Rust
);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(Native3, "(<.+?>)", dialect = DotNet);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Rust3, "(<.+?>)", dialect = Rust);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(Native4, "(?:(0x[\\da-fA-F]+))", dialect = DotNet);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Rust4, "(?:(0x[\\da-fA-F]+))", dialect = Rust);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(
    Native5,
    "(?<license>//\\s+Copyright \\(C\\) \\d{4}, The Duplicati Team.+(?:copyright notice and this permission notice).+IN THE SOFTWARE\\.)",
    dialect = DotNet
);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(
    Rust5,
    "(?<license>//\\s+Copyright \\(C\\) \\d{4}, The Duplicati Team.+(?:copyright notice and this permission notice).+IN THE SOFTWARE\\.)",
    dialect = Rust
);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(
    Native6,
    "(?<license>//\\s+Copyright \\(C\\) \\d{4}, The Duplicati Team.+(?:Free Software Foundation).+Boston,\\s+MA\\s+0211\\d-130\\d\\s+USA)",
    dialect = DotNet
);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(
    Rust6,
    "(?<license>//\\s+Copyright \\(C\\) \\d{4}, The Duplicati Team.+(?:Free Software Foundation).+Boston,\\s+MA\\s+0211\\d-130\\d\\s+USA)",
    dialect = Rust
);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(Native7, "(?<imdbid>tt\\d{7,8})", dialect = DotNet);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Rust7, "(?<imdbid>tt\\d{7,8})", dialect = Rust);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(Native8, "(<\\s*/?\\s*\\w+[^>]*?/?>)", dialect = DotNet);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Rust8, "(<\\s*/?\\s*\\w+[^>]*?/?>)", dialect = Rust);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(Native9, "(</head\\s*>)", dialect = DotNet);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Rust9, "(</head\\s*>)", dialect = Rust);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(Native10, "(xmlns:?[^=]*=[\"][^\"]*[\"])", dialect = DotNet);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Rust10, "(xmlns:?[^=]*=[\"][^\"]*[\"])", dialect = Rust);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(Native11, "(?<id>\\S+)", dialect = DotNet);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Rust11, "(?<id>\\S+)", dialect = Rust);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(Native12, "(?<name>.*)", dialect = DotNet);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Rust12, "(?<name>.*)", dialect = Rust);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(
    Native13,
    "(/providers/Microsoft\\.Management/managementGroups/[^?/]+)\\?api-version",
    dialect = DotNet
);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(
    Rust13,
    "(/providers/Microsoft\\.Management/managementGroups/[^?/]+)\\?api-version",
    dialect = Rust
);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(Native14, "(\\.\\d{7})\\d+", dialect = DotNet);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(Rust14, "(\\.\\d{7})\\d+", dialect = Rust);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(Native15, "([\\?&])api-version=[^&]+", dialect = DotNet);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Rust15, "([\\?&])api-version=[^&]+", dialect = Rust);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(
    Native16,
    "([\\/\\\\])\\{[\\w\\d-]+\\}([\\/\\\\])?",
    dialect = DotNet
);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(
    Rust16,
    "([\\/\\\\])\\{[\\w\\d-]+\\}([\\/\\\\])?",
    dialect = Rust
);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(
    Native17,
    "(?<title>.+?)\\s*\\((?<year>[0-9]{4})\\)",
    dialect = DotNet
);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(
    Rust17,
    "(?<title>.+?)\\s*\\((?<year>[0-9]{4})\\)",
    dialect = Rust
);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(Native18, "(.+?)\\s*=\\s*(.*)", dialect = DotNet);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(Rust18, "(.+?)\\s*=\\s*(.*)", dialect = Rust);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(
    Native19,
    "([a-z0-9\\-_]+)=\\\"([^\"]+)\\\"",
    dialect = DotNet
);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(Rust19, "([a-z0-9\\-_]+)=\\\"([^\"]+)\\\"", dialect = Rust);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(Native20, "(?<id>\\S+)(?<version>.*)", dialect = DotNet);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(Rust20, "(?<id>\\S+)(?<version>.*)", dialect = Rust);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(
    Native21,
    "([^\\(\\)<>@,;:\\\\\"/\\[\\]\\?=\\{\\}\\s]+)=([^,;\\\\\"\\s]+)",
    dialect = DotNet
);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(
    Rust21,
    "([^\\(\\)<>@,;:\\\\\"/\\[\\]\\?=\\{\\}\\s]+)=([^,;\\\\\"\\s]+)",
    dialect = Rust
);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(
    Native22,
    "(?<os>\\w+)-(?<arch>\\w+)-(?<int>\\w+)\\.(?<package>\\w+)",
    dialect = DotNet
);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(
    Rust22,
    "(?<os>\\w+)-(?<arch>\\w+)-(?<int>\\w+)\\.(?<package>\\w+)",
    dialect = Rust
);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(Native23, "(\\d{4}) *\\/ *(\\d{4})", dialect = DotNet);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(Rust23, "(\\d{4}) *\\/ *(\\d{4})", dialect = Rust);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(
    Native24,
    "(.*?)/IotHubs/(?<iothubname>[^\\s/]+)",
    dialect = DotNet
);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(
    Rust24,
    "(.*?)/IotHubs/(?<iothubname>[^\\s/]+)",
    dialect = Rust
);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(
    Native25,
    "(.*?)/galleries/(?<galleryName>[^/]+)",
    dialect = DotNet
);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(
    Rust25,
    "(.*?)/galleries/(?<galleryName>[^/]+)",
    dialect = Rust
);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(
    Native26,
    "(.*?)/certificates/(?<iothubcertificatename>\\S+)",
    dialect = DotNet
);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(
    Rust26,
    "(.*?)/certificates/(?<iothubcertificatename>\\S+)",
    dialect = Rust
);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(
    Native27,
    "(.*?)sb://(?<resourceType>\\S+).servicebus.windows.net(.*?)EntityPath=(?<name>\\S+)",
    dialect = DotNet
);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(
    Rust27,
    "(.*?)sb://(?<resourceType>\\S+).servicebus.windows.net(.*?)EntityPath=(?<name>\\S+)",
    dialect = Rust
);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(
    Native28,
    "(.*?)/galleries/(?<galleryName>[^/]+)/inVMAccessControlProfiles/(?<profileName>[^/]+)",
    dialect = DotNet
);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(
    Rust28,
    "(.*?)/galleries/(?<galleryName>[^/]+)/inVMAccessControlProfiles/(?<profileName>[^/]+)",
    dialect = Rust
);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(
    Native29,
    "(.*?)/galleries/(?<galleryName>[^/]+)/inVMAccessControlProfiles/(?<profileName>[^/]+)/versions/(?<versionName>[^/]+)",
    dialect = DotNet
);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(
    Rust29,
    "(.*?)/galleries/(?<galleryName>[^/]+)/inVMAccessControlProfiles/(?<profileName>[^/]+)/versions/(?<versionName>[^/]+)",
    dialect = Rust
);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(
    Native30,
    "(.*?)/subscriptions/(?<subscriptionid>\\S+)/resourcegroups/(.*?)",
    dialect = DotNet
);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(
    Rust30,
    "(.*?)/subscriptions/(?<subscriptionid>\\S+)/resourcegroups/(.*?)",
    dialect = Rust
);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(
    Native31,
    "(.*?)AccountName=(?<resourceType>\\S+);AccountKey=(.*?)",
    dialect = DotNet
);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(
    Rust31,
    "(.*?)AccountName=(?<resourceType>\\S+);AccountKey=(.*?)",
    dialect = Rust
);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 578usize,
        id: "a639353f3502132f",
        pattern: "((?<name>lib\\w+)\\s+(?<major>[0-9]+)\\.\\s*(?<minor>[0-9]+))",
        engine: ".NET Regex",
        url: "https://github.com/jellyfin/jellyfin/blob/904699ba21be3479f6133f3903f87f8adfe81c53/MediaBrowser.MediaEncoding/Encoder/EncoderValidator.cs",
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
        index: 2868usize,
        id: "7707bfcf58cbe02b",
        pattern: "(\\w+\\s\\S+)",
        engine: ".NET Regex",
        url: "https://github.com/microsoft/PowerToys/blob/885459a2f4d63bc9548e3b015490c6e16876ad9a/src/modules/launcher/Plugins/Community.PowerToys.Run.Plugin.VSCodeWorkspaces/SshConfigParser/SshConfig.cs",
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
        index: 1338usize,
        id: "2fb3ca5dfacc75e2",
        pattern: "(?<license>#region Disclaimer / License(?<licensebody>.+(?:Free Software Foundation)[^#]+)#endregion)",
        engine: ".NET Regex",
        url: "https://github.com/duplicati/duplicati/blob/19b7cbe239ab1e054d6701b63d6da318bc4f9c36/BuildTools/LicenseUpdater/Fragments.cs",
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
        index: 780usize,
        id: "03bab38b1506dc46",
        pattern: "(<.+?>)",
        engine: ".NET Regex",
        url: "https://github.com/dotnet/sdk/blob/dc0c776d17d3d00a98381d32c2ed3b7f8c749823/src/Microsoft.CodeAnalysis.NetAnalyzers/tools/GenerateDocumentationAndConfigFiles/Program.cs",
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
        index: 850usize,
        id: "57d39bc8d3ec07b9",
        pattern: "(?:(0x[\\da-fA-F]+))",
        engine: ".NET Regex",
        url: "https://github.com/microsoft/PowerToys/blob/885459a2f4d63bc9548e3b015490c6e16876ad9a/src/modules/launcher/Plugins/Microsoft.PowerToys.Run.Plugin.Calculator/NumberTranslator.cs",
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
        index: 1340usize,
        id: "0e484d19f7ffe928",
        pattern: "(?<license>//\\s+Copyright \\(C\\) \\d{4}, The Duplicati Team.+(?:copyright notice and this permission notice).+IN THE SOFTWARE\\.)",
        engine: ".NET Regex",
        url: "https://github.com/duplicati/duplicati/blob/19b7cbe239ab1e054d6701b63d6da318bc4f9c36/BuildTools/LicenseUpdater/Fragments.cs",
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
        index: 1339usize,
        id: "fe52d2affff550a9",
        pattern: "(?<license>//\\s+Copyright \\(C\\) \\d{4}, The Duplicati Team.+(?:Free Software Foundation).+Boston,\\s+MA\\s+0211\\d-130\\d\\s+USA)",
        engine: ".NET Regex",
        url: "https://github.com/duplicati/duplicati/blob/19b7cbe239ab1e054d6701b63d6da318bc4f9c36/BuildTools/LicenseUpdater/Fragments.cs",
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
        index: 1331usize,
        id: "3877d89612ee35e1",
        pattern: "(?<imdbid>tt\\d{7,8})",
        engine: ".NET Regex",
        url: "https://github.com/Radarr/Radarr/blob/94ef97b1f1187aeeca20d658a747620df8980238/src/NzbDrone.Core/Parser/Parser.cs",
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
        index: 788usize,
        id: "d5777cfd3a651ac1",
        pattern: "(<\\s*/?\\s*\\w+[^>]*?/?>)",
        engine: ".NET Regex",
        url: "https://github.com/MudBlazor/MudBlazor/blob/e311c3edf9110b2c5391c1b68f25af1952b5b119/src/MudBlazor/Components/Highlighter/Splitter.cs",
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
        index: 783usize,
        id: "a16670bcdf9f24ec",
        pattern: "(</head\\s*>)",
        engine: ".NET Regex",
        url: "https://github.com/duplicati/duplicati/blob/19b7cbe239ab1e054d6701b63d6da318bc4f9c36/Duplicati/WebserverCore/Middlewares/StaticFilesMiddleware.cs",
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
        index: 3247usize,
        id: "31a4f054d7d0b267",
        pattern: "(xmlns:?[^=]*=[\"][^\"]*[\"])",
        engine: ".NET Regex",
        url: "https://github.com/NuGet/NuGet.Client/blob/baf40afdc54efdcf4a0541dc6bbedc91ad52d5eb/src/NuGet.Clients/NuGet.CommandLine/Commands/SpecCommand.cs",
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
        index: 1329usize,
        id: "a5ad20bf267069f8",
        pattern: "(?<id>\\S+)",
        engine: ".NET Regex",
        url: "https://github.com/fsprojects/Paket/blob/21b88e5be90334b8cce3d364ca74965147fa6aff/src/Paket.Core/PaketConfigFiles/TemplateFile.fs",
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
        index: 1344usize,
        id: "58e8abbc95695942",
        pattern: "(?<name>.*)",
        engine: ".NET Regex",
        url: "https://github.com/jellyfin/jellyfin/blob/904699ba21be3479f6133f3903f87f8adfe81c53/Emby.Naming/Book/BookFileNameParser.cs",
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
        index: 739usize,
        id: "5346d2ad0af4d3df",
        pattern: "(/providers/Microsoft\\.Management/managementGroups/[^?/]+)\\?api-version",
        engine: ".NET Regex",
        url: "https://github.com/Azure/azure-sdk-for-net/blob/7e3ea53d6440b00c236e568a6398be0ecbd9b932/common/ManagementTestShared/Redesign/ManagementGroupCleanupPolicy.cs",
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
        index: 2629usize,
        id: "df38c9efab4d0bc2",
        pattern: "(\\.\\d{7})\\d+",
        engine: ".NET Regex",
        url: "https://github.com/jellyfin/jellyfin/blob/904699ba21be3479f6133f3903f87f8adfe81c53/MediaBrowser.MediaEncoding/Probing/ProbeResultNormalizer.cs",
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
        index: 2403usize,
        id: "54538ca68f1e8440",
        pattern: "([\\?&])api-version=[^&]+",
        engine: ".NET Regex",
        url: "https://github.com/Azure/azure-powershell/blob/5545850085d33463c88c22c10b10d92aa20a320a/tools/TestFx/Recorder/PermissiveRecordMatcherWithApiExclusion.cs",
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
        index: 2399usize,
        id: "550efdf9d5a60539",
        pattern: "([\\/\\\\])\\{[\\w\\d-]+\\}([\\/\\\\])?",
        engine: ".NET Regex",
        url: "https://github.com/microsoft/kiota/blob/02a60a87c7c9742bdf2be9fb39f71d37f0b0a464/src/Kiota.Builder/KiotaBuilder.cs",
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
        index: 1367usize,
        id: "31c7b80e73020456",
        pattern: "(?<title>.+?)\\s*\\((?<year>[0-9]{4})\\)",
        engine: ".NET Regex",
        url: "https://github.com/jellyfin/jellyfin/blob/904699ba21be3479f6133f3903f87f8adfe81c53/Emby.Naming/TV/SeriesResolver.cs",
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
        index: 726usize,
        id: "075492b5d8c99b9a",
        pattern: "(.+?)\\s*=\\s*(.*)",
        engine: ".NET Regex",
        url: "https://github.com/microsoft/PowerToys/blob/885459a2f4d63bc9548e3b015490c6e16876ad9a/src/modules/AdvancedPaste/AdvancedPaste/Helpers/JsonHelper.cs",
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
        index: 2540usize,
        id: "928a6b3ee759ed40",
        pattern: "([a-z0-9\\-_]+)=\\\"([^\"]+)\\\"",
        engine: ".NET Regex",
        url: "https://github.com/jellyfin/jellyfin/blob/904699ba21be3479f6133f3903f87f8adfe81c53/src/Jellyfin.LiveTv/TunerHosts/M3uParser.cs",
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
        index: 1330usize,
        id: "569f8331d783377c",
        pattern: "(?<id>\\S+)(?<version>.*)",
        engine: ".NET Regex",
        url: "https://github.com/fsprojects/Paket/blob/21b88e5be90334b8cce3d364ca74965147fa6aff/src/Paket.Core/PaketConfigFiles/TemplateFile.fs",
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
        index: 2507usize,
        id: "b8114e64841dda32",
        pattern: "([^\\(\\)<>@,;:\\\\\"/\\[\\]\\?=\\{\\}\\s]+)=([^,;\\\\\"\\s]+)",
        engine: ".NET Regex",
        url: "https://github.com/Jackett/Jackett/blob/6fe4926bc50d78b2f09ec4c1b2d6436f82cb65a9/src/Jackett.Common/Utils/CookieUtil.cs",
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
        index: 1350usize,
        id: "be2be350a027f81a",
        pattern: "(?<os>\\w+)-(?<arch>\\w+)-(?<int>\\w+)\\.(?<package>\\w+)",
        engine: ".NET Regex",
        url: "https://github.com/duplicati/duplicati/blob/19b7cbe239ab1e054d6701b63d6da318bc4f9c36/ReleaseBuilder/PackageTarget.cs",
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
        index: 2790usize,
        id: "72d2982541a0518c",
        pattern: "(\\d{4}) *\\/ *(\\d{4})",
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
        index: 669usize,
        id: "2bf277568fa3fd2a",
        pattern: "(.*?)/IotHubs/(?<iothubname>[^\\s/]+)",
        engine: ".NET Regex",
        url: "https://github.com/Azure/azure-powershell/blob/5545850085d33463c88c22c10b10d92aa20a320a/src/IotHub/IotHub/Common/IotHubUtils.cs",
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
        index: 671usize,
        id: "4c255322d85d6d6a",
        pattern: "(.*?)/galleries/(?<galleryName>[^/]+)",
        engine: ".NET Regex",
        url: "https://github.com/Azure/azure-powershell/blob/5545850085d33463c88c22c10b10d92aa20a320a/src/Compute/Compute/Generated/ComputeAutomationBaseCmdlet.cs",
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
        index: 670usize,
        id: "74ef1878961dd814",
        pattern: "(.*?)/certificates/(?<iothubcertificatename>\\S+)",
        engine: ".NET Regex",
        url: "https://github.com/Azure/azure-powershell/blob/5545850085d33463c88c22c10b10d92aa20a320a/src/IotHub/IotHub/Common/IotHubUtils.cs",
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
        index: 690usize,
        id: "490f3c061b29974f",
        pattern: "(.*?)sb://(?<resourceType>\\S+).servicebus.windows.net(.*?)EntityPath=(?<name>\\S+)",
        engine: ".NET Regex",
        url: "https://github.com/Azure/azure-powershell/blob/5545850085d33463c88c22c10b10d92aa20a320a/src/IotHub/IotHub/Common/IotHubUtils.cs",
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
        index: 672usize,
        id: "0ef87bf411c8daa7",
        pattern: "(.*?)/galleries/(?<galleryName>[^/]+)/inVMAccessControlProfiles/(?<profileName>[^/]+)",
        engine: ".NET Regex",
        url: "https://github.com/Azure/azure-powershell/blob/5545850085d33463c88c22c10b10d92aa20a320a/src/Compute/Compute/Generated/ComputeAutomationBaseCmdlet.cs",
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
        index: 673usize,
        id: "4aa046fd8b2a2bff",
        pattern: "(.*?)/galleries/(?<galleryName>[^/]+)/inVMAccessControlProfiles/(?<profileName>[^/]+)/versions/(?<versionName>[^/]+)",
        engine: ".NET Regex",
        url: "https://github.com/Azure/azure-powershell/blob/5545850085d33463c88c22c10b10d92aa20a320a/src/Compute/Compute/Generated/ComputeAutomationBaseCmdlet.cs",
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
        index: 679usize,
        id: "651ce99618f4f405",
        pattern: "(.*?)/subscriptions/(?<subscriptionid>\\S+)/resourcegroups/(.*?)",
        engine: ".NET Regex",
        url: "https://github.com/Azure/azure-powershell/blob/5545850085d33463c88c22c10b10d92aa20a320a/src/IotHub/IotHub/Common/IotHubUtils.cs",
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
        index: 681usize,
        id: "8cf7fb378f21d104",
        pattern: "(.*?)AccountName=(?<resourceType>\\S+);AccountKey=(.*?)",
        engine: ".NET Regex",
        url: "https://github.com/Azure/azure-powershell/blob/5545850085d33463c88c22c10b10d92aa20a320a/src/IotHub/IotHub/Common/IotHubUtils.cs",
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
    fn setup_native_a639353f3502132f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A639353F3502132F,
        GROUP_NAME,
        "count_dotnet_name_lib_w_s_a639353f3502132f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a639353f3502132f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a639353f3502132f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a639353f3502132f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a639353f3502132f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a639353f3502132f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a639353f3502132f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a639353f3502132f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a639353f3502132f)]
    #[bench::space_run(args = (8usize), setup = setup_native_a639353f3502132f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a639353f3502132f)]
    #[bench::alternating(args = (10usize), setup = setup_native_a639353f3502132f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a639353f3502132f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a639353f3502132f)]
    fn native_a639353f3502132f(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a639353f3502132f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a639353f3502132f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A639353F3502132F,
        GROUP_NAME,
        "count_rust_name_lib_w_s_a639353f3502132f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a639353f3502132f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a639353f3502132f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a639353f3502132f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a639353f3502132f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a639353f3502132f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a639353f3502132f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a639353f3502132f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a639353f3502132f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a639353f3502132f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a639353f3502132f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a639353f3502132f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a639353f3502132f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a639353f3502132f)]
    fn rust_a639353f3502132f(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a639353f3502132f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a639353f3502132f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A639353F3502132F,
        GROUP_NAME,
        "count_rust_name_lib_w_s_a639353f3502132f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a639353f3502132f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a639353f3502132f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a639353f3502132f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a639353f3502132f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a639353f3502132f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a639353f3502132f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a639353f3502132f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a639353f3502132f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a639353f3502132f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a639353f3502132f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a639353f3502132f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a639353f3502132f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a639353f3502132f)]
    fn reference_a639353f3502132f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a639353f3502132f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_7707bfcf58cbe02b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_7707BFCF58CBE02B,
        GROUP_NAME,
        "count_dotnet_w_s_s_7707bfcf58cbe02b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_7707bfcf58cbe02b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_7707bfcf58cbe02b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_7707bfcf58cbe02b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_7707bfcf58cbe02b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_7707bfcf58cbe02b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_7707bfcf58cbe02b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_7707bfcf58cbe02b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_7707bfcf58cbe02b)]
    #[bench::space_run(args = (8usize), setup = setup_native_7707bfcf58cbe02b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_7707bfcf58cbe02b)]
    #[bench::alternating(args = (10usize), setup = setup_native_7707bfcf58cbe02b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_7707bfcf58cbe02b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_7707bfcf58cbe02b)]
    fn native_7707bfcf58cbe02b(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_7707bfcf58cbe02b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7707bfcf58cbe02b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_7707BFCF58CBE02B, GROUP_NAME, "count_rust_w_s_s_7707bfcf58cbe02b")]
    #[bench::empty(args = (0usize), setup = setup_rust_7707bfcf58cbe02b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7707bfcf58cbe02b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7707bfcf58cbe02b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7707bfcf58cbe02b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7707bfcf58cbe02b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7707bfcf58cbe02b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7707bfcf58cbe02b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7707bfcf58cbe02b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7707bfcf58cbe02b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7707bfcf58cbe02b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7707bfcf58cbe02b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7707bfcf58cbe02b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7707bfcf58cbe02b)]
    fn rust_7707bfcf58cbe02b(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7707bfcf58cbe02b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7707bfcf58cbe02b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7707BFCF58CBE02B,
        GROUP_NAME,
        "count_rust_w_s_s_7707bfcf58cbe02b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7707bfcf58cbe02b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7707bfcf58cbe02b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7707bfcf58cbe02b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7707bfcf58cbe02b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7707bfcf58cbe02b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7707bfcf58cbe02b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7707bfcf58cbe02b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7707bfcf58cbe02b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7707bfcf58cbe02b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7707bfcf58cbe02b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7707bfcf58cbe02b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7707bfcf58cbe02b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7707bfcf58cbe02b)]
    fn reference_7707bfcf58cbe02b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7707bfcf58cbe02b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_2fb3ca5dfacc75e2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_2FB3CA5DFACC75E2,
        GROUP_NAME,
        "count_dotnet_license_region_disclaimer_li_2fb3ca5dfacc75e2"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_2fb3ca5dfacc75e2)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_2fb3ca5dfacc75e2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_2fb3ca5dfacc75e2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_2fb3ca5dfacc75e2)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_2fb3ca5dfacc75e2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_2fb3ca5dfacc75e2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_2fb3ca5dfacc75e2)]
    #[bench::zero_run(args = (7usize), setup = setup_native_2fb3ca5dfacc75e2)]
    #[bench::space_run(args = (8usize), setup = setup_native_2fb3ca5dfacc75e2)]
    #[bench::newline_run(args = (9usize), setup = setup_native_2fb3ca5dfacc75e2)]
    #[bench::alternating(args = (10usize), setup = setup_native_2fb3ca5dfacc75e2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_2fb3ca5dfacc75e2)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_2fb3ca5dfacc75e2)]
    fn native_2fb3ca5dfacc75e2(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_2fb3ca5dfacc75e2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2fb3ca5dfacc75e2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2FB3CA5DFACC75E2,
        GROUP_NAME,
        "count_rust_license_region_disclaimer_li_2fb3ca5dfacc75e2"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2fb3ca5dfacc75e2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2fb3ca5dfacc75e2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2fb3ca5dfacc75e2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2fb3ca5dfacc75e2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2fb3ca5dfacc75e2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2fb3ca5dfacc75e2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2fb3ca5dfacc75e2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2fb3ca5dfacc75e2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2fb3ca5dfacc75e2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2fb3ca5dfacc75e2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2fb3ca5dfacc75e2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2fb3ca5dfacc75e2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2fb3ca5dfacc75e2)]
    fn rust_2fb3ca5dfacc75e2(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2fb3ca5dfacc75e2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2fb3ca5dfacc75e2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2FB3CA5DFACC75E2,
        GROUP_NAME,
        "count_rust_license_region_disclaimer_li_2fb3ca5dfacc75e2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2fb3ca5dfacc75e2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2fb3ca5dfacc75e2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2fb3ca5dfacc75e2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2fb3ca5dfacc75e2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2fb3ca5dfacc75e2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2fb3ca5dfacc75e2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2fb3ca5dfacc75e2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2fb3ca5dfacc75e2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2fb3ca5dfacc75e2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2fb3ca5dfacc75e2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2fb3ca5dfacc75e2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2fb3ca5dfacc75e2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2fb3ca5dfacc75e2)]
    fn reference_2fb3ca5dfacc75e2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2fb3ca5dfacc75e2"
        );
        std::hint::black_box(result)
    }
    fn setup_native_03bab38b1506dc46(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_03BAB38B1506DC46,
        GROUP_NAME,
        "count_dotnet_pattern_03bab38b1506dc46"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_03bab38b1506dc46)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_03bab38b1506dc46)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_03bab38b1506dc46)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_03bab38b1506dc46)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_03bab38b1506dc46)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_03bab38b1506dc46)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_03bab38b1506dc46)]
    #[bench::zero_run(args = (7usize), setup = setup_native_03bab38b1506dc46)]
    #[bench::space_run(args = (8usize), setup = setup_native_03bab38b1506dc46)]
    #[bench::newline_run(args = (9usize), setup = setup_native_03bab38b1506dc46)]
    #[bench::alternating(args = (10usize), setup = setup_native_03bab38b1506dc46)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_03bab38b1506dc46)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_03bab38b1506dc46)]
    fn native_03bab38b1506dc46(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_03bab38b1506dc46"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_03bab38b1506dc46(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_03BAB38B1506DC46,
        GROUP_NAME,
        "count_rust_pattern_03bab38b1506dc46"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_03bab38b1506dc46)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_03bab38b1506dc46)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_03bab38b1506dc46)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_03bab38b1506dc46)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_03bab38b1506dc46)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_03bab38b1506dc46)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_03bab38b1506dc46)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_03bab38b1506dc46)]
    #[bench::space_run(args = (8usize), setup = setup_rust_03bab38b1506dc46)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_03bab38b1506dc46)]
    #[bench::alternating(args = (10usize), setup = setup_rust_03bab38b1506dc46)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_03bab38b1506dc46)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_03bab38b1506dc46)]
    fn rust_03bab38b1506dc46(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_03bab38b1506dc46"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_03bab38b1506dc46(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_03BAB38B1506DC46,
        GROUP_NAME,
        "count_rust_pattern_03bab38b1506dc46"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_03bab38b1506dc46)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_03bab38b1506dc46)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_03bab38b1506dc46)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_03bab38b1506dc46)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_03bab38b1506dc46)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_03bab38b1506dc46)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_03bab38b1506dc46)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_03bab38b1506dc46)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_03bab38b1506dc46)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_03bab38b1506dc46)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_03bab38b1506dc46)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_03bab38b1506dc46)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_03bab38b1506dc46)]
    fn reference_03bab38b1506dc46(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_03bab38b1506dc46"
        );
        std::hint::black_box(result)
    }
    fn setup_native_57d39bc8d3ec07b9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_57D39BC8D3EC07B9,
        GROUP_NAME,
        "count_dotnet_0x_da_fa_f_57d39bc8d3ec07b9"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_57d39bc8d3ec07b9)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_57d39bc8d3ec07b9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_57d39bc8d3ec07b9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_57d39bc8d3ec07b9)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_57d39bc8d3ec07b9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_57d39bc8d3ec07b9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_57d39bc8d3ec07b9)]
    #[bench::zero_run(args = (7usize), setup = setup_native_57d39bc8d3ec07b9)]
    #[bench::space_run(args = (8usize), setup = setup_native_57d39bc8d3ec07b9)]
    #[bench::newline_run(args = (9usize), setup = setup_native_57d39bc8d3ec07b9)]
    #[bench::alternating(args = (10usize), setup = setup_native_57d39bc8d3ec07b9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_57d39bc8d3ec07b9)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_57d39bc8d3ec07b9)]
    fn native_57d39bc8d3ec07b9(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_57d39bc8d3ec07b9"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_57d39bc8d3ec07b9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_57D39BC8D3EC07B9,
        GROUP_NAME,
        "count_rust_0x_da_fa_f_57d39bc8d3ec07b9"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_57d39bc8d3ec07b9)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_57d39bc8d3ec07b9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_57d39bc8d3ec07b9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_57d39bc8d3ec07b9)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_57d39bc8d3ec07b9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_57d39bc8d3ec07b9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_57d39bc8d3ec07b9)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_57d39bc8d3ec07b9)]
    #[bench::space_run(args = (8usize), setup = setup_rust_57d39bc8d3ec07b9)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_57d39bc8d3ec07b9)]
    #[bench::alternating(args = (10usize), setup = setup_rust_57d39bc8d3ec07b9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_57d39bc8d3ec07b9)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_57d39bc8d3ec07b9)]
    fn rust_57d39bc8d3ec07b9(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_57d39bc8d3ec07b9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_57d39bc8d3ec07b9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_57D39BC8D3EC07B9,
        GROUP_NAME,
        "count_rust_0x_da_fa_f_57d39bc8d3ec07b9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_57d39bc8d3ec07b9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_57d39bc8d3ec07b9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_57d39bc8d3ec07b9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_57d39bc8d3ec07b9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_57d39bc8d3ec07b9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_57d39bc8d3ec07b9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_57d39bc8d3ec07b9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_57d39bc8d3ec07b9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_57d39bc8d3ec07b9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_57d39bc8d3ec07b9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_57d39bc8d3ec07b9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_57d39bc8d3ec07b9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_57d39bc8d3ec07b9)]
    fn reference_57d39bc8d3ec07b9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_57d39bc8d3ec07b9"
        );
        std::hint::black_box(result)
    }
    fn setup_native_0e484d19f7ffe928(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_0E484D19F7FFE928,
        GROUP_NAME,
        "count_dotnet_license_s_copyright_c_0e484d19f7ffe928"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_0e484d19f7ffe928)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_0e484d19f7ffe928)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_0e484d19f7ffe928)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_0e484d19f7ffe928)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_0e484d19f7ffe928)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_0e484d19f7ffe928)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_0e484d19f7ffe928)]
    #[bench::zero_run(args = (7usize), setup = setup_native_0e484d19f7ffe928)]
    #[bench::space_run(args = (8usize), setup = setup_native_0e484d19f7ffe928)]
    #[bench::newline_run(args = (9usize), setup = setup_native_0e484d19f7ffe928)]
    #[bench::alternating(args = (10usize), setup = setup_native_0e484d19f7ffe928)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_0e484d19f7ffe928)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_0e484d19f7ffe928)]
    fn native_0e484d19f7ffe928(input: support::Input) -> usize {
        let result = native_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_0e484d19f7ffe928"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0e484d19f7ffe928(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0E484D19F7FFE928,
        GROUP_NAME,
        "count_rust_license_s_copyright_c_0e484d19f7ffe928"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0e484d19f7ffe928)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0e484d19f7ffe928)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0e484d19f7ffe928)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0e484d19f7ffe928)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0e484d19f7ffe928)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0e484d19f7ffe928)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0e484d19f7ffe928)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0e484d19f7ffe928)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0e484d19f7ffe928)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0e484d19f7ffe928)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0e484d19f7ffe928)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0e484d19f7ffe928)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0e484d19f7ffe928)]
    fn rust_0e484d19f7ffe928(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0e484d19f7ffe928"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0e484d19f7ffe928(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0E484D19F7FFE928,
        GROUP_NAME,
        "count_rust_license_s_copyright_c_0e484d19f7ffe928"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0e484d19f7ffe928)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0e484d19f7ffe928)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0e484d19f7ffe928)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0e484d19f7ffe928)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0e484d19f7ffe928)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0e484d19f7ffe928)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0e484d19f7ffe928)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0e484d19f7ffe928)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0e484d19f7ffe928)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0e484d19f7ffe928)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0e484d19f7ffe928)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0e484d19f7ffe928)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0e484d19f7ffe928)]
    fn reference_0e484d19f7ffe928(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0e484d19f7ffe928"
        );
        std::hint::black_box(result)
    }
    fn setup_native_fe52d2affff550a9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_FE52D2AFFFF550A9,
        GROUP_NAME,
        "count_dotnet_license_s_copyright_c_fe52d2affff550a9"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_fe52d2affff550a9)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_fe52d2affff550a9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_fe52d2affff550a9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_fe52d2affff550a9)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_fe52d2affff550a9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_fe52d2affff550a9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_fe52d2affff550a9)]
    #[bench::zero_run(args = (7usize), setup = setup_native_fe52d2affff550a9)]
    #[bench::space_run(args = (8usize), setup = setup_native_fe52d2affff550a9)]
    #[bench::newline_run(args = (9usize), setup = setup_native_fe52d2affff550a9)]
    #[bench::alternating(args = (10usize), setup = setup_native_fe52d2affff550a9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_fe52d2affff550a9)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_fe52d2affff550a9)]
    fn native_fe52d2affff550a9(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_fe52d2affff550a9"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_fe52d2affff550a9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_FE52D2AFFFF550A9,
        GROUP_NAME,
        "count_rust_license_s_copyright_c_fe52d2affff550a9"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_fe52d2affff550a9)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_fe52d2affff550a9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_fe52d2affff550a9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_fe52d2affff550a9)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_fe52d2affff550a9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_fe52d2affff550a9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_fe52d2affff550a9)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_fe52d2affff550a9)]
    #[bench::space_run(args = (8usize), setup = setup_rust_fe52d2affff550a9)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_fe52d2affff550a9)]
    #[bench::alternating(args = (10usize), setup = setup_rust_fe52d2affff550a9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_fe52d2affff550a9)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_fe52d2affff550a9)]
    fn rust_fe52d2affff550a9(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_fe52d2affff550a9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_fe52d2affff550a9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FE52D2AFFFF550A9,
        GROUP_NAME,
        "count_rust_license_s_copyright_c_fe52d2affff550a9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_fe52d2affff550a9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_fe52d2affff550a9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_fe52d2affff550a9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_fe52d2affff550a9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_fe52d2affff550a9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_fe52d2affff550a9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_fe52d2affff550a9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_fe52d2affff550a9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_fe52d2affff550a9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_fe52d2affff550a9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_fe52d2affff550a9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_fe52d2affff550a9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_fe52d2affff550a9)]
    fn reference_fe52d2affff550a9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_fe52d2affff550a9"
        );
        std::hint::black_box(result)
    }
    fn setup_native_3877d89612ee35e1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_3877D89612EE35E1,
        GROUP_NAME,
        "count_dotnet_imdbid_tt_d_7_3877d89612ee35e1"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_3877d89612ee35e1)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_3877d89612ee35e1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_3877d89612ee35e1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_3877d89612ee35e1)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_3877d89612ee35e1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_3877d89612ee35e1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_3877d89612ee35e1)]
    #[bench::zero_run(args = (7usize), setup = setup_native_3877d89612ee35e1)]
    #[bench::space_run(args = (8usize), setup = setup_native_3877d89612ee35e1)]
    #[bench::newline_run(args = (9usize), setup = setup_native_3877d89612ee35e1)]
    #[bench::alternating(args = (10usize), setup = setup_native_3877d89612ee35e1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_3877d89612ee35e1)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_3877d89612ee35e1)]
    fn native_3877d89612ee35e1(input: support::Input) -> usize {
        let result = native_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_3877d89612ee35e1"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3877d89612ee35e1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3877D89612EE35E1,
        GROUP_NAME,
        "count_rust_imdbid_tt_d_7_3877d89612ee35e1"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3877d89612ee35e1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3877d89612ee35e1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3877d89612ee35e1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3877d89612ee35e1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3877d89612ee35e1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3877d89612ee35e1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3877d89612ee35e1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3877d89612ee35e1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3877d89612ee35e1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3877d89612ee35e1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3877d89612ee35e1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3877d89612ee35e1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3877d89612ee35e1)]
    fn rust_3877d89612ee35e1(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3877d89612ee35e1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3877d89612ee35e1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3877D89612EE35E1,
        GROUP_NAME,
        "count_rust_imdbid_tt_d_7_3877d89612ee35e1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3877d89612ee35e1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3877d89612ee35e1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3877d89612ee35e1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3877d89612ee35e1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3877d89612ee35e1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3877d89612ee35e1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3877d89612ee35e1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3877d89612ee35e1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3877d89612ee35e1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3877d89612ee35e1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3877d89612ee35e1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3877d89612ee35e1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3877d89612ee35e1)]
    fn reference_3877d89612ee35e1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3877d89612ee35e1"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d5777cfd3a651ac1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D5777CFD3A651AC1,
        GROUP_NAME,
        "count_dotnet_s_s_w_d5777cfd3a651ac1"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d5777cfd3a651ac1)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d5777cfd3a651ac1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d5777cfd3a651ac1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d5777cfd3a651ac1)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d5777cfd3a651ac1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d5777cfd3a651ac1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d5777cfd3a651ac1)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d5777cfd3a651ac1)]
    #[bench::space_run(args = (8usize), setup = setup_native_d5777cfd3a651ac1)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d5777cfd3a651ac1)]
    #[bench::alternating(args = (10usize), setup = setup_native_d5777cfd3a651ac1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d5777cfd3a651ac1)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d5777cfd3a651ac1)]
    fn native_d5777cfd3a651ac1(input: support::Input) -> usize {
        let result = native_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d5777cfd3a651ac1"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d5777cfd3a651ac1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_D5777CFD3A651AC1, GROUP_NAME, "count_rust_s_s_w_d5777cfd3a651ac1")]
    #[bench::empty(args = (0usize), setup = setup_rust_d5777cfd3a651ac1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d5777cfd3a651ac1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d5777cfd3a651ac1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d5777cfd3a651ac1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d5777cfd3a651ac1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d5777cfd3a651ac1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d5777cfd3a651ac1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d5777cfd3a651ac1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d5777cfd3a651ac1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d5777cfd3a651ac1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d5777cfd3a651ac1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d5777cfd3a651ac1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d5777cfd3a651ac1)]
    fn rust_d5777cfd3a651ac1(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d5777cfd3a651ac1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d5777cfd3a651ac1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D5777CFD3A651AC1,
        GROUP_NAME,
        "count_rust_s_s_w_d5777cfd3a651ac1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d5777cfd3a651ac1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d5777cfd3a651ac1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d5777cfd3a651ac1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d5777cfd3a651ac1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d5777cfd3a651ac1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d5777cfd3a651ac1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d5777cfd3a651ac1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d5777cfd3a651ac1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d5777cfd3a651ac1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d5777cfd3a651ac1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d5777cfd3a651ac1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d5777cfd3a651ac1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d5777cfd3a651ac1)]
    fn reference_d5777cfd3a651ac1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d5777cfd3a651ac1"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a16670bcdf9f24ec(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A16670BCDF9F24EC,
        GROUP_NAME,
        "count_rust_head_s_a16670bcdf9f24ec"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a16670bcdf9f24ec)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a16670bcdf9f24ec)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a16670bcdf9f24ec)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a16670bcdf9f24ec)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a16670bcdf9f24ec)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a16670bcdf9f24ec)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a16670bcdf9f24ec)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a16670bcdf9f24ec)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a16670bcdf9f24ec)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a16670bcdf9f24ec)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a16670bcdf9f24ec)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a16670bcdf9f24ec)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a16670bcdf9f24ec)]
    fn rust_a16670bcdf9f24ec(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a16670bcdf9f24ec"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a16670bcdf9f24ec(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A16670BCDF9F24EC,
        GROUP_NAME,
        "count_rust_head_s_a16670bcdf9f24ec"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a16670bcdf9f24ec)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a16670bcdf9f24ec)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a16670bcdf9f24ec)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a16670bcdf9f24ec)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a16670bcdf9f24ec)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a16670bcdf9f24ec)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a16670bcdf9f24ec)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a16670bcdf9f24ec)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a16670bcdf9f24ec)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a16670bcdf9f24ec)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a16670bcdf9f24ec)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a16670bcdf9f24ec)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a16670bcdf9f24ec)]
    fn reference_a16670bcdf9f24ec(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a16670bcdf9f24ec"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_31a4f054d7d0b267(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_31A4F054D7D0B267, GROUP_NAME, "count_rust_xmlns_31a4f054d7d0b267")]
    #[bench::empty(args = (0usize), setup = setup_rust_31a4f054d7d0b267)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_31a4f054d7d0b267)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_31a4f054d7d0b267)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_31a4f054d7d0b267)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_31a4f054d7d0b267)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_31a4f054d7d0b267)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_31a4f054d7d0b267)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_31a4f054d7d0b267)]
    #[bench::space_run(args = (8usize), setup = setup_rust_31a4f054d7d0b267)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_31a4f054d7d0b267)]
    #[bench::alternating(args = (10usize), setup = setup_rust_31a4f054d7d0b267)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_31a4f054d7d0b267)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_31a4f054d7d0b267)]
    fn rust_31a4f054d7d0b267(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_31a4f054d7d0b267"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_31a4f054d7d0b267(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_31A4F054D7D0B267,
        GROUP_NAME,
        "count_rust_xmlns_31a4f054d7d0b267"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_31a4f054d7d0b267)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_31a4f054d7d0b267)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_31a4f054d7d0b267)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_31a4f054d7d0b267)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_31a4f054d7d0b267)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_31a4f054d7d0b267)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_31a4f054d7d0b267)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_31a4f054d7d0b267)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_31a4f054d7d0b267)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_31a4f054d7d0b267)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_31a4f054d7d0b267)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_31a4f054d7d0b267)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_31a4f054d7d0b267)]
    fn reference_31a4f054d7d0b267(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_31a4f054d7d0b267"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a5ad20bf267069f8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A5AD20BF267069F8,
        GROUP_NAME,
        "count_dotnet_id_s_a5ad20bf267069f8"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a5ad20bf267069f8)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a5ad20bf267069f8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a5ad20bf267069f8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a5ad20bf267069f8)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a5ad20bf267069f8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a5ad20bf267069f8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a5ad20bf267069f8)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a5ad20bf267069f8)]
    #[bench::space_run(args = (8usize), setup = setup_native_a5ad20bf267069f8)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a5ad20bf267069f8)]
    #[bench::alternating(args = (10usize), setup = setup_native_a5ad20bf267069f8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a5ad20bf267069f8)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a5ad20bf267069f8)]
    fn native_a5ad20bf267069f8(input: support::Input) -> usize {
        let result = native_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a5ad20bf267069f8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a5ad20bf267069f8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_A5AD20BF267069F8, GROUP_NAME, "count_rust_id_s_a5ad20bf267069f8")]
    #[bench::empty(args = (0usize), setup = setup_rust_a5ad20bf267069f8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a5ad20bf267069f8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a5ad20bf267069f8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a5ad20bf267069f8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a5ad20bf267069f8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a5ad20bf267069f8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a5ad20bf267069f8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a5ad20bf267069f8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a5ad20bf267069f8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a5ad20bf267069f8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a5ad20bf267069f8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a5ad20bf267069f8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a5ad20bf267069f8)]
    fn rust_a5ad20bf267069f8(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a5ad20bf267069f8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a5ad20bf267069f8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A5AD20BF267069F8,
        GROUP_NAME,
        "count_rust_id_s_a5ad20bf267069f8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a5ad20bf267069f8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a5ad20bf267069f8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a5ad20bf267069f8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a5ad20bf267069f8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a5ad20bf267069f8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a5ad20bf267069f8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a5ad20bf267069f8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a5ad20bf267069f8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a5ad20bf267069f8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a5ad20bf267069f8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a5ad20bf267069f8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a5ad20bf267069f8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a5ad20bf267069f8)]
    fn reference_a5ad20bf267069f8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a5ad20bf267069f8"
        );
        std::hint::black_box(result)
    }
    fn setup_native_58e8abbc95695942(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_58E8ABBC95695942,
        GROUP_NAME,
        "count_dotnet_name_58e8abbc95695942"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_58e8abbc95695942)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_58e8abbc95695942)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_58e8abbc95695942)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_58e8abbc95695942)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_58e8abbc95695942)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_58e8abbc95695942)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_58e8abbc95695942)]
    #[bench::zero_run(args = (7usize), setup = setup_native_58e8abbc95695942)]
    #[bench::space_run(args = (8usize), setup = setup_native_58e8abbc95695942)]
    #[bench::newline_run(args = (9usize), setup = setup_native_58e8abbc95695942)]
    #[bench::alternating(args = (10usize), setup = setup_native_58e8abbc95695942)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_58e8abbc95695942)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_58e8abbc95695942)]
    fn native_58e8abbc95695942(input: support::Input) -> usize {
        let result = native_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_58e8abbc95695942"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_58e8abbc95695942(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_58E8ABBC95695942, GROUP_NAME, "count_rust_name_58e8abbc95695942")]
    #[bench::empty(args = (0usize), setup = setup_rust_58e8abbc95695942)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_58e8abbc95695942)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_58e8abbc95695942)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_58e8abbc95695942)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_58e8abbc95695942)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_58e8abbc95695942)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_58e8abbc95695942)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_58e8abbc95695942)]
    #[bench::space_run(args = (8usize), setup = setup_rust_58e8abbc95695942)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_58e8abbc95695942)]
    #[bench::alternating(args = (10usize), setup = setup_rust_58e8abbc95695942)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_58e8abbc95695942)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_58e8abbc95695942)]
    fn rust_58e8abbc95695942(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_58e8abbc95695942"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_58e8abbc95695942(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_58E8ABBC95695942,
        GROUP_NAME,
        "count_rust_name_58e8abbc95695942"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_58e8abbc95695942)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_58e8abbc95695942)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_58e8abbc95695942)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_58e8abbc95695942)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_58e8abbc95695942)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_58e8abbc95695942)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_58e8abbc95695942)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_58e8abbc95695942)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_58e8abbc95695942)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_58e8abbc95695942)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_58e8abbc95695942)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_58e8abbc95695942)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_58e8abbc95695942)]
    fn reference_58e8abbc95695942(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_58e8abbc95695942"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5346d2ad0af4d3df(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5346D2AD0AF4D3DF,
        GROUP_NAME,
        "count_rust_providers_microsoft_manageme_5346d2ad0af4d3df"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5346d2ad0af4d3df)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5346d2ad0af4d3df)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5346d2ad0af4d3df)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5346d2ad0af4d3df)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5346d2ad0af4d3df)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5346d2ad0af4d3df)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5346d2ad0af4d3df)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5346d2ad0af4d3df)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5346d2ad0af4d3df)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5346d2ad0af4d3df)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5346d2ad0af4d3df)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5346d2ad0af4d3df)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5346d2ad0af4d3df)]
    fn rust_5346d2ad0af4d3df(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5346d2ad0af4d3df"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5346d2ad0af4d3df(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5346D2AD0AF4D3DF,
        GROUP_NAME,
        "count_rust_providers_microsoft_manageme_5346d2ad0af4d3df"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5346d2ad0af4d3df)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5346d2ad0af4d3df)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5346d2ad0af4d3df)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5346d2ad0af4d3df)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5346d2ad0af4d3df)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5346d2ad0af4d3df)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5346d2ad0af4d3df)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5346d2ad0af4d3df)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5346d2ad0af4d3df)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5346d2ad0af4d3df)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5346d2ad0af4d3df)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5346d2ad0af4d3df)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5346d2ad0af4d3df)]
    fn reference_5346d2ad0af4d3df(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5346d2ad0af4d3df"
        );
        std::hint::black_box(result)
    }
    fn setup_native_df38c9efab4d0bc2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_DF38C9EFAB4D0BC2,
        GROUP_NAME,
        "count_dotnet_d_7_d_df38c9efab4d0bc2"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_df38c9efab4d0bc2)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_df38c9efab4d0bc2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_df38c9efab4d0bc2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_df38c9efab4d0bc2)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_df38c9efab4d0bc2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_df38c9efab4d0bc2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_df38c9efab4d0bc2)]
    #[bench::zero_run(args = (7usize), setup = setup_native_df38c9efab4d0bc2)]
    #[bench::space_run(args = (8usize), setup = setup_native_df38c9efab4d0bc2)]
    #[bench::newline_run(args = (9usize), setup = setup_native_df38c9efab4d0bc2)]
    #[bench::alternating(args = (10usize), setup = setup_native_df38c9efab4d0bc2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_df38c9efab4d0bc2)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_df38c9efab4d0bc2)]
    fn native_df38c9efab4d0bc2(input: support::Input) -> usize {
        let result = native_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_df38c9efab4d0bc2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_df38c9efab4d0bc2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_DF38C9EFAB4D0BC2, GROUP_NAME, "count_rust_d_7_d_df38c9efab4d0bc2")]
    #[bench::empty(args = (0usize), setup = setup_rust_df38c9efab4d0bc2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_df38c9efab4d0bc2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_df38c9efab4d0bc2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_df38c9efab4d0bc2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_df38c9efab4d0bc2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_df38c9efab4d0bc2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_df38c9efab4d0bc2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_df38c9efab4d0bc2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_df38c9efab4d0bc2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_df38c9efab4d0bc2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_df38c9efab4d0bc2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_df38c9efab4d0bc2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_df38c9efab4d0bc2)]
    fn rust_df38c9efab4d0bc2(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_df38c9efab4d0bc2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_df38c9efab4d0bc2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DF38C9EFAB4D0BC2,
        GROUP_NAME,
        "count_rust_d_7_d_df38c9efab4d0bc2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_df38c9efab4d0bc2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_df38c9efab4d0bc2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_df38c9efab4d0bc2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_df38c9efab4d0bc2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_df38c9efab4d0bc2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_df38c9efab4d0bc2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_df38c9efab4d0bc2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_df38c9efab4d0bc2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_df38c9efab4d0bc2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_df38c9efab4d0bc2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_df38c9efab4d0bc2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_df38c9efab4d0bc2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_df38c9efab4d0bc2)]
    fn reference_df38c9efab4d0bc2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_df38c9efab4d0bc2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_54538ca68f1e8440(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_54538CA68F1E8440,
        GROUP_NAME,
        "count_rust_api_version_54538ca68f1e8440"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_54538ca68f1e8440)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_54538ca68f1e8440)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_54538ca68f1e8440)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_54538ca68f1e8440)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_54538ca68f1e8440)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_54538ca68f1e8440)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_54538ca68f1e8440)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_54538ca68f1e8440)]
    #[bench::space_run(args = (8usize), setup = setup_rust_54538ca68f1e8440)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_54538ca68f1e8440)]
    #[bench::alternating(args = (10usize), setup = setup_rust_54538ca68f1e8440)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_54538ca68f1e8440)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_54538ca68f1e8440)]
    fn rust_54538ca68f1e8440(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_54538ca68f1e8440"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_54538ca68f1e8440(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_54538CA68F1E8440,
        GROUP_NAME,
        "count_rust_api_version_54538ca68f1e8440"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_54538ca68f1e8440)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_54538ca68f1e8440)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_54538ca68f1e8440)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_54538ca68f1e8440)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_54538ca68f1e8440)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_54538ca68f1e8440)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_54538ca68f1e8440)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_54538ca68f1e8440)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_54538ca68f1e8440)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_54538ca68f1e8440)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_54538ca68f1e8440)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_54538ca68f1e8440)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_54538ca68f1e8440)]
    fn reference_54538ca68f1e8440(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_54538ca68f1e8440"
        );
        std::hint::black_box(result)
    }
    fn setup_native_550efdf9d5a60539(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_550EFDF9D5A60539,
        GROUP_NAME,
        "count_dotnet_w_d_550efdf9d5a60539"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_550efdf9d5a60539)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_550efdf9d5a60539)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_550efdf9d5a60539)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_550efdf9d5a60539)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_550efdf9d5a60539)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_550efdf9d5a60539)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_550efdf9d5a60539)]
    #[bench::zero_run(args = (7usize), setup = setup_native_550efdf9d5a60539)]
    #[bench::space_run(args = (8usize), setup = setup_native_550efdf9d5a60539)]
    #[bench::newline_run(args = (9usize), setup = setup_native_550efdf9d5a60539)]
    #[bench::alternating(args = (10usize), setup = setup_native_550efdf9d5a60539)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_550efdf9d5a60539)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_550efdf9d5a60539)]
    fn native_550efdf9d5a60539(input: support::Input) -> usize {
        let result = native_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_550efdf9d5a60539"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_550efdf9d5a60539(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_550EFDF9D5A60539, GROUP_NAME, "count_rust_w_d_550efdf9d5a60539")]
    #[bench::empty(args = (0usize), setup = setup_rust_550efdf9d5a60539)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_550efdf9d5a60539)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_550efdf9d5a60539)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_550efdf9d5a60539)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_550efdf9d5a60539)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_550efdf9d5a60539)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_550efdf9d5a60539)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_550efdf9d5a60539)]
    #[bench::space_run(args = (8usize), setup = setup_rust_550efdf9d5a60539)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_550efdf9d5a60539)]
    #[bench::alternating(args = (10usize), setup = setup_rust_550efdf9d5a60539)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_550efdf9d5a60539)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_550efdf9d5a60539)]
    fn rust_550efdf9d5a60539(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_550efdf9d5a60539"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_550efdf9d5a60539(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_550EFDF9D5A60539,
        GROUP_NAME,
        "count_rust_w_d_550efdf9d5a60539"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_550efdf9d5a60539)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_550efdf9d5a60539)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_550efdf9d5a60539)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_550efdf9d5a60539)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_550efdf9d5a60539)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_550efdf9d5a60539)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_550efdf9d5a60539)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_550efdf9d5a60539)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_550efdf9d5a60539)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_550efdf9d5a60539)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_550efdf9d5a60539)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_550efdf9d5a60539)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_550efdf9d5a60539)]
    fn reference_550efdf9d5a60539(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_550efdf9d5a60539"
        );
        std::hint::black_box(result)
    }
    fn setup_native_31c7b80e73020456(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_31C7B80E73020456,
        GROUP_NAME,
        "count_dotnet_title_s_year_0_31c7b80e73020456"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_31c7b80e73020456)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_31c7b80e73020456)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_31c7b80e73020456)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_31c7b80e73020456)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_31c7b80e73020456)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_31c7b80e73020456)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_31c7b80e73020456)]
    #[bench::zero_run(args = (7usize), setup = setup_native_31c7b80e73020456)]
    #[bench::space_run(args = (8usize), setup = setup_native_31c7b80e73020456)]
    #[bench::newline_run(args = (9usize), setup = setup_native_31c7b80e73020456)]
    #[bench::alternating(args = (10usize), setup = setup_native_31c7b80e73020456)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_31c7b80e73020456)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_31c7b80e73020456)]
    fn native_31c7b80e73020456(input: support::Input) -> usize {
        let result = native_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_31c7b80e73020456"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_31c7b80e73020456(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_31C7B80E73020456,
        GROUP_NAME,
        "count_rust_title_s_year_0_31c7b80e73020456"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_31c7b80e73020456)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_31c7b80e73020456)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_31c7b80e73020456)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_31c7b80e73020456)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_31c7b80e73020456)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_31c7b80e73020456)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_31c7b80e73020456)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_31c7b80e73020456)]
    #[bench::space_run(args = (8usize), setup = setup_rust_31c7b80e73020456)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_31c7b80e73020456)]
    #[bench::alternating(args = (10usize), setup = setup_rust_31c7b80e73020456)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_31c7b80e73020456)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_31c7b80e73020456)]
    fn rust_31c7b80e73020456(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_31c7b80e73020456"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_31c7b80e73020456(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_31C7B80E73020456,
        GROUP_NAME,
        "count_rust_title_s_year_0_31c7b80e73020456"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_31c7b80e73020456)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_31c7b80e73020456)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_31c7b80e73020456)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_31c7b80e73020456)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_31c7b80e73020456)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_31c7b80e73020456)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_31c7b80e73020456)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_31c7b80e73020456)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_31c7b80e73020456)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_31c7b80e73020456)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_31c7b80e73020456)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_31c7b80e73020456)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_31c7b80e73020456)]
    fn reference_31c7b80e73020456(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_31c7b80e73020456"
        );
        std::hint::black_box(result)
    }
    fn setup_native_075492b5d8c99b9a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_075492B5D8C99B9A,
        GROUP_NAME,
        "count_dotnet_s_s_075492b5d8c99b9a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_075492b5d8c99b9a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_075492b5d8c99b9a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_075492b5d8c99b9a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_075492b5d8c99b9a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_075492b5d8c99b9a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_075492b5d8c99b9a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_075492b5d8c99b9a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_075492b5d8c99b9a)]
    #[bench::space_run(args = (8usize), setup = setup_native_075492b5d8c99b9a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_075492b5d8c99b9a)]
    #[bench::alternating(args = (10usize), setup = setup_native_075492b5d8c99b9a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_075492b5d8c99b9a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_075492b5d8c99b9a)]
    fn native_075492b5d8c99b9a(input: support::Input) -> usize {
        let result = native_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_075492b5d8c99b9a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_075492b5d8c99b9a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_075492B5D8C99B9A, GROUP_NAME, "count_rust_s_s_075492b5d8c99b9a")]
    #[bench::empty(args = (0usize), setup = setup_rust_075492b5d8c99b9a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_075492b5d8c99b9a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_075492b5d8c99b9a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_075492b5d8c99b9a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_075492b5d8c99b9a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_075492b5d8c99b9a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_075492b5d8c99b9a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_075492b5d8c99b9a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_075492b5d8c99b9a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_075492b5d8c99b9a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_075492b5d8c99b9a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_075492b5d8c99b9a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_075492b5d8c99b9a)]
    fn rust_075492b5d8c99b9a(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_075492b5d8c99b9a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_075492b5d8c99b9a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_075492B5D8C99B9A,
        GROUP_NAME,
        "count_rust_s_s_075492b5d8c99b9a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_075492b5d8c99b9a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_075492b5d8c99b9a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_075492b5d8c99b9a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_075492b5d8c99b9a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_075492b5d8c99b9a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_075492b5d8c99b9a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_075492b5d8c99b9a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_075492b5d8c99b9a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_075492b5d8c99b9a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_075492b5d8c99b9a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_075492b5d8c99b9a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_075492b5d8c99b9a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_075492b5d8c99b9a)]
    fn reference_075492b5d8c99b9a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_075492b5d8c99b9a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_928a6b3ee759ed40(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_928A6B3EE759ED40,
        GROUP_NAME,
        "count_dotnet_a_z0_9_928a6b3ee759ed40"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_928a6b3ee759ed40)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_928a6b3ee759ed40)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_928a6b3ee759ed40)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_928a6b3ee759ed40)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_928a6b3ee759ed40)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_928a6b3ee759ed40)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_928a6b3ee759ed40)]
    #[bench::zero_run(args = (7usize), setup = setup_native_928a6b3ee759ed40)]
    #[bench::space_run(args = (8usize), setup = setup_native_928a6b3ee759ed40)]
    #[bench::newline_run(args = (9usize), setup = setup_native_928a6b3ee759ed40)]
    #[bench::alternating(args = (10usize), setup = setup_native_928a6b3ee759ed40)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_928a6b3ee759ed40)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_928a6b3ee759ed40)]
    fn native_928a6b3ee759ed40(input: support::Input) -> usize {
        let result = native_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_928a6b3ee759ed40"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_928a6b3ee759ed40(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_928A6B3EE759ED40,
        GROUP_NAME,
        "count_rust_a_z0_9_928a6b3ee759ed40"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_928a6b3ee759ed40)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_928a6b3ee759ed40)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_928a6b3ee759ed40)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_928a6b3ee759ed40)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_928a6b3ee759ed40)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_928a6b3ee759ed40)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_928a6b3ee759ed40)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_928a6b3ee759ed40)]
    #[bench::space_run(args = (8usize), setup = setup_rust_928a6b3ee759ed40)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_928a6b3ee759ed40)]
    #[bench::alternating(args = (10usize), setup = setup_rust_928a6b3ee759ed40)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_928a6b3ee759ed40)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_928a6b3ee759ed40)]
    fn rust_928a6b3ee759ed40(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_928a6b3ee759ed40"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_928a6b3ee759ed40(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_928A6B3EE759ED40,
        GROUP_NAME,
        "count_rust_a_z0_9_928a6b3ee759ed40"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_928a6b3ee759ed40)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_928a6b3ee759ed40)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_928a6b3ee759ed40)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_928a6b3ee759ed40)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_928a6b3ee759ed40)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_928a6b3ee759ed40)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_928a6b3ee759ed40)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_928a6b3ee759ed40)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_928a6b3ee759ed40)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_928a6b3ee759ed40)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_928a6b3ee759ed40)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_928a6b3ee759ed40)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_928a6b3ee759ed40)]
    fn reference_928a6b3ee759ed40(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_928a6b3ee759ed40"
        );
        std::hint::black_box(result)
    }
    fn setup_native_569f8331d783377c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_569F8331D783377C,
        GROUP_NAME,
        "count_dotnet_id_s_version_569f8331d783377c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_569f8331d783377c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_569f8331d783377c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_569f8331d783377c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_569f8331d783377c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_569f8331d783377c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_569f8331d783377c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_569f8331d783377c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_569f8331d783377c)]
    #[bench::space_run(args = (8usize), setup = setup_native_569f8331d783377c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_569f8331d783377c)]
    #[bench::alternating(args = (10usize), setup = setup_native_569f8331d783377c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_569f8331d783377c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_569f8331d783377c)]
    fn native_569f8331d783377c(input: support::Input) -> usize {
        let result = native_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_569f8331d783377c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_569f8331d783377c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_569F8331D783377C,
        GROUP_NAME,
        "count_rust_id_s_version_569f8331d783377c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_569f8331d783377c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_569f8331d783377c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_569f8331d783377c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_569f8331d783377c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_569f8331d783377c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_569f8331d783377c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_569f8331d783377c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_569f8331d783377c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_569f8331d783377c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_569f8331d783377c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_569f8331d783377c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_569f8331d783377c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_569f8331d783377c)]
    fn rust_569f8331d783377c(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_569f8331d783377c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_569f8331d783377c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_569F8331D783377C,
        GROUP_NAME,
        "count_rust_id_s_version_569f8331d783377c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_569f8331d783377c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_569f8331d783377c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_569f8331d783377c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_569f8331d783377c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_569f8331d783377c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_569f8331d783377c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_569f8331d783377c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_569f8331d783377c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_569f8331d783377c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_569f8331d783377c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_569f8331d783377c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_569f8331d783377c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_569f8331d783377c)]
    fn reference_569f8331d783377c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_569f8331d783377c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b8114e64841dda32(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B8114E64841DDA32,
        GROUP_NAME,
        "count_dotnet_s_s_b8114e64841dda32"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b8114e64841dda32)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b8114e64841dda32)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b8114e64841dda32)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b8114e64841dda32)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b8114e64841dda32)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b8114e64841dda32)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b8114e64841dda32)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b8114e64841dda32)]
    #[bench::space_run(args = (8usize), setup = setup_native_b8114e64841dda32)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b8114e64841dda32)]
    #[bench::alternating(args = (10usize), setup = setup_native_b8114e64841dda32)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b8114e64841dda32)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b8114e64841dda32)]
    fn native_b8114e64841dda32(input: support::Input) -> usize {
        let result = native_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b8114e64841dda32"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b8114e64841dda32(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_B8114E64841DDA32, GROUP_NAME, "count_rust_s_s_b8114e64841dda32")]
    #[bench::empty(args = (0usize), setup = setup_rust_b8114e64841dda32)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b8114e64841dda32)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b8114e64841dda32)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b8114e64841dda32)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b8114e64841dda32)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b8114e64841dda32)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b8114e64841dda32)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b8114e64841dda32)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b8114e64841dda32)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b8114e64841dda32)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b8114e64841dda32)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b8114e64841dda32)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b8114e64841dda32)]
    fn rust_b8114e64841dda32(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b8114e64841dda32"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b8114e64841dda32(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B8114E64841DDA32,
        GROUP_NAME,
        "count_rust_s_s_b8114e64841dda32"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b8114e64841dda32)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b8114e64841dda32)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b8114e64841dda32)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b8114e64841dda32)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b8114e64841dda32)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b8114e64841dda32)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b8114e64841dda32)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b8114e64841dda32)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b8114e64841dda32)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b8114e64841dda32)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b8114e64841dda32)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b8114e64841dda32)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b8114e64841dda32)]
    fn reference_b8114e64841dda32(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b8114e64841dda32"
        );
        std::hint::black_box(result)
    }
    fn setup_native_be2be350a027f81a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_BE2BE350A027F81A,
        GROUP_NAME,
        "count_dotnet_os_w_arch_w_be2be350a027f81a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_be2be350a027f81a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_be2be350a027f81a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_be2be350a027f81a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_be2be350a027f81a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_be2be350a027f81a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_be2be350a027f81a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_be2be350a027f81a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_be2be350a027f81a)]
    #[bench::space_run(args = (8usize), setup = setup_native_be2be350a027f81a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_be2be350a027f81a)]
    #[bench::alternating(args = (10usize), setup = setup_native_be2be350a027f81a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_be2be350a027f81a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_be2be350a027f81a)]
    fn native_be2be350a027f81a(input: support::Input) -> usize {
        let result = native_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_be2be350a027f81a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_be2be350a027f81a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_BE2BE350A027F81A,
        GROUP_NAME,
        "count_rust_os_w_arch_w_be2be350a027f81a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_be2be350a027f81a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_be2be350a027f81a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_be2be350a027f81a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_be2be350a027f81a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_be2be350a027f81a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_be2be350a027f81a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_be2be350a027f81a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_be2be350a027f81a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_be2be350a027f81a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_be2be350a027f81a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_be2be350a027f81a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_be2be350a027f81a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_be2be350a027f81a)]
    fn rust_be2be350a027f81a(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_be2be350a027f81a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_be2be350a027f81a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BE2BE350A027F81A,
        GROUP_NAME,
        "count_rust_os_w_arch_w_be2be350a027f81a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_be2be350a027f81a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_be2be350a027f81a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_be2be350a027f81a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_be2be350a027f81a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_be2be350a027f81a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_be2be350a027f81a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_be2be350a027f81a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_be2be350a027f81a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_be2be350a027f81a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_be2be350a027f81a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_be2be350a027f81a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_be2be350a027f81a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_be2be350a027f81a)]
    fn reference_be2be350a027f81a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_be2be350a027f81a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_72d2982541a0518c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_72D2982541A0518C,
        GROUP_NAME,
        "count_dotnet_d_4_d_4_72d2982541a0518c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_72d2982541a0518c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_72d2982541a0518c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_72d2982541a0518c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_72d2982541a0518c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_72d2982541a0518c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_72d2982541a0518c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_72d2982541a0518c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_72d2982541a0518c)]
    #[bench::space_run(args = (8usize), setup = setup_native_72d2982541a0518c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_72d2982541a0518c)]
    #[bench::alternating(args = (10usize), setup = setup_native_72d2982541a0518c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_72d2982541a0518c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_72d2982541a0518c)]
    fn native_72d2982541a0518c(input: support::Input) -> usize {
        let result = native_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_72d2982541a0518c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_72d2982541a0518c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_72D2982541A0518C,
        GROUP_NAME,
        "count_rust_d_4_d_4_72d2982541a0518c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_72d2982541a0518c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_72d2982541a0518c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_72d2982541a0518c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_72d2982541a0518c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_72d2982541a0518c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_72d2982541a0518c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_72d2982541a0518c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_72d2982541a0518c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_72d2982541a0518c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_72d2982541a0518c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_72d2982541a0518c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_72d2982541a0518c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_72d2982541a0518c)]
    fn rust_72d2982541a0518c(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_72d2982541a0518c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_72d2982541a0518c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_72D2982541A0518C,
        GROUP_NAME,
        "count_rust_d_4_d_4_72d2982541a0518c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_72d2982541a0518c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_72d2982541a0518c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_72d2982541a0518c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_72d2982541a0518c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_72d2982541a0518c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_72d2982541a0518c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_72d2982541a0518c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_72d2982541a0518c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_72d2982541a0518c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_72d2982541a0518c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_72d2982541a0518c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_72d2982541a0518c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_72d2982541a0518c)]
    fn reference_72d2982541a0518c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_72d2982541a0518c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_2bf277568fa3fd2a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_2BF277568FA3FD2A,
        GROUP_NAME,
        "count_dotnet_iothubs_iothubname_s_2bf277568fa3fd2a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_2bf277568fa3fd2a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_2bf277568fa3fd2a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_2bf277568fa3fd2a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_2bf277568fa3fd2a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_2bf277568fa3fd2a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_2bf277568fa3fd2a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_2bf277568fa3fd2a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_2bf277568fa3fd2a)]
    #[bench::space_run(args = (8usize), setup = setup_native_2bf277568fa3fd2a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_2bf277568fa3fd2a)]
    #[bench::alternating(args = (10usize), setup = setup_native_2bf277568fa3fd2a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_2bf277568fa3fd2a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_2bf277568fa3fd2a)]
    fn native_2bf277568fa3fd2a(input: support::Input) -> usize {
        let result = native_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_2bf277568fa3fd2a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2bf277568fa3fd2a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2BF277568FA3FD2A,
        GROUP_NAME,
        "count_rust_iothubs_iothubname_s_2bf277568fa3fd2a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2bf277568fa3fd2a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2bf277568fa3fd2a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2bf277568fa3fd2a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2bf277568fa3fd2a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2bf277568fa3fd2a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2bf277568fa3fd2a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2bf277568fa3fd2a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2bf277568fa3fd2a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2bf277568fa3fd2a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2bf277568fa3fd2a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2bf277568fa3fd2a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2bf277568fa3fd2a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2bf277568fa3fd2a)]
    fn rust_2bf277568fa3fd2a(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2bf277568fa3fd2a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2bf277568fa3fd2a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2BF277568FA3FD2A,
        GROUP_NAME,
        "count_rust_iothubs_iothubname_s_2bf277568fa3fd2a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2bf277568fa3fd2a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2bf277568fa3fd2a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2bf277568fa3fd2a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2bf277568fa3fd2a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2bf277568fa3fd2a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2bf277568fa3fd2a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2bf277568fa3fd2a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2bf277568fa3fd2a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2bf277568fa3fd2a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2bf277568fa3fd2a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2bf277568fa3fd2a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2bf277568fa3fd2a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2bf277568fa3fd2a)]
    fn reference_2bf277568fa3fd2a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2bf277568fa3fd2a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_4c255322d85d6d6a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_4C255322D85D6D6A,
        GROUP_NAME,
        "count_dotnet_galleries_galleryname_4c255322d85d6d6a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_4c255322d85d6d6a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_4c255322d85d6d6a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_4c255322d85d6d6a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_4c255322d85d6d6a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_4c255322d85d6d6a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_4c255322d85d6d6a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_4c255322d85d6d6a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_4c255322d85d6d6a)]
    #[bench::space_run(args = (8usize), setup = setup_native_4c255322d85d6d6a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_4c255322d85d6d6a)]
    #[bench::alternating(args = (10usize), setup = setup_native_4c255322d85d6d6a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_4c255322d85d6d6a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_4c255322d85d6d6a)]
    fn native_4c255322d85d6d6a(input: support::Input) -> usize {
        let result = native_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_4c255322d85d6d6a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4c255322d85d6d6a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4C255322D85D6D6A,
        GROUP_NAME,
        "count_rust_galleries_galleryname_4c255322d85d6d6a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4c255322d85d6d6a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4c255322d85d6d6a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4c255322d85d6d6a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4c255322d85d6d6a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4c255322d85d6d6a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4c255322d85d6d6a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4c255322d85d6d6a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4c255322d85d6d6a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4c255322d85d6d6a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4c255322d85d6d6a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4c255322d85d6d6a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4c255322d85d6d6a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4c255322d85d6d6a)]
    fn rust_4c255322d85d6d6a(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4c255322d85d6d6a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4c255322d85d6d6a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4C255322D85D6D6A,
        GROUP_NAME,
        "count_rust_galleries_galleryname_4c255322d85d6d6a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4c255322d85d6d6a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4c255322d85d6d6a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4c255322d85d6d6a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4c255322d85d6d6a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4c255322d85d6d6a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4c255322d85d6d6a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4c255322d85d6d6a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4c255322d85d6d6a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4c255322d85d6d6a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4c255322d85d6d6a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4c255322d85d6d6a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4c255322d85d6d6a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4c255322d85d6d6a)]
    fn reference_4c255322d85d6d6a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4c255322d85d6d6a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_74ef1878961dd814(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_74EF1878961DD814,
        GROUP_NAME,
        "count_dotnet_certificates_iothubcertifica_74ef1878961dd814"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_74ef1878961dd814)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_74ef1878961dd814)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_74ef1878961dd814)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_74ef1878961dd814)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_74ef1878961dd814)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_74ef1878961dd814)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_74ef1878961dd814)]
    #[bench::zero_run(args = (7usize), setup = setup_native_74ef1878961dd814)]
    #[bench::space_run(args = (8usize), setup = setup_native_74ef1878961dd814)]
    #[bench::newline_run(args = (9usize), setup = setup_native_74ef1878961dd814)]
    #[bench::alternating(args = (10usize), setup = setup_native_74ef1878961dd814)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_74ef1878961dd814)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_74ef1878961dd814)]
    fn native_74ef1878961dd814(input: support::Input) -> usize {
        let result = native_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_74ef1878961dd814"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_74ef1878961dd814(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_74EF1878961DD814,
        GROUP_NAME,
        "count_rust_certificates_iothubcertifica_74ef1878961dd814"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_74ef1878961dd814)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_74ef1878961dd814)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_74ef1878961dd814)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_74ef1878961dd814)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_74ef1878961dd814)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_74ef1878961dd814)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_74ef1878961dd814)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_74ef1878961dd814)]
    #[bench::space_run(args = (8usize), setup = setup_rust_74ef1878961dd814)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_74ef1878961dd814)]
    #[bench::alternating(args = (10usize), setup = setup_rust_74ef1878961dd814)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_74ef1878961dd814)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_74ef1878961dd814)]
    fn rust_74ef1878961dd814(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_74ef1878961dd814"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_74ef1878961dd814(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_74EF1878961DD814,
        GROUP_NAME,
        "count_rust_certificates_iothubcertifica_74ef1878961dd814"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_74ef1878961dd814)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_74ef1878961dd814)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_74ef1878961dd814)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_74ef1878961dd814)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_74ef1878961dd814)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_74ef1878961dd814)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_74ef1878961dd814)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_74ef1878961dd814)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_74ef1878961dd814)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_74ef1878961dd814)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_74ef1878961dd814)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_74ef1878961dd814)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_74ef1878961dd814)]
    fn reference_74ef1878961dd814(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_74ef1878961dd814"
        );
        std::hint::black_box(result)
    }
    fn setup_native_490f3c061b29974f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_490F3C061B29974F,
        GROUP_NAME,
        "count_dotnet_sb_resourcetype_s_servicebus_490f3c061b29974f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_490f3c061b29974f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_490f3c061b29974f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_490f3c061b29974f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_490f3c061b29974f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_490f3c061b29974f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_490f3c061b29974f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_490f3c061b29974f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_490f3c061b29974f)]
    #[bench::space_run(args = (8usize), setup = setup_native_490f3c061b29974f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_490f3c061b29974f)]
    #[bench::alternating(args = (10usize), setup = setup_native_490f3c061b29974f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_490f3c061b29974f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_490f3c061b29974f)]
    fn native_490f3c061b29974f(input: support::Input) -> usize {
        let result = native_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_490f3c061b29974f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_490f3c061b29974f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_490F3C061B29974F,
        GROUP_NAME,
        "count_rust_sb_resourcetype_s_servicebus_490f3c061b29974f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_490f3c061b29974f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_490f3c061b29974f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_490f3c061b29974f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_490f3c061b29974f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_490f3c061b29974f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_490f3c061b29974f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_490f3c061b29974f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_490f3c061b29974f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_490f3c061b29974f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_490f3c061b29974f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_490f3c061b29974f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_490f3c061b29974f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_490f3c061b29974f)]
    fn rust_490f3c061b29974f(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_490f3c061b29974f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_490f3c061b29974f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_490F3C061B29974F,
        GROUP_NAME,
        "count_rust_sb_resourcetype_s_servicebus_490f3c061b29974f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_490f3c061b29974f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_490f3c061b29974f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_490f3c061b29974f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_490f3c061b29974f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_490f3c061b29974f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_490f3c061b29974f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_490f3c061b29974f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_490f3c061b29974f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_490f3c061b29974f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_490f3c061b29974f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_490f3c061b29974f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_490f3c061b29974f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_490f3c061b29974f)]
    fn reference_490f3c061b29974f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_490f3c061b29974f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_0ef87bf411c8daa7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_0EF87BF411C8DAA7,
        GROUP_NAME,
        "count_dotnet_galleries_galleryname_invmac_0ef87bf411c8daa7"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_0ef87bf411c8daa7)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_0ef87bf411c8daa7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_0ef87bf411c8daa7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_0ef87bf411c8daa7)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_0ef87bf411c8daa7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_0ef87bf411c8daa7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_0ef87bf411c8daa7)]
    #[bench::zero_run(args = (7usize), setup = setup_native_0ef87bf411c8daa7)]
    #[bench::space_run(args = (8usize), setup = setup_native_0ef87bf411c8daa7)]
    #[bench::newline_run(args = (9usize), setup = setup_native_0ef87bf411c8daa7)]
    #[bench::alternating(args = (10usize), setup = setup_native_0ef87bf411c8daa7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_0ef87bf411c8daa7)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_0ef87bf411c8daa7)]
    fn native_0ef87bf411c8daa7(input: support::Input) -> usize {
        let result = native_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_0ef87bf411c8daa7"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0ef87bf411c8daa7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0EF87BF411C8DAA7,
        GROUP_NAME,
        "count_rust_galleries_galleryname_invmac_0ef87bf411c8daa7"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0ef87bf411c8daa7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0ef87bf411c8daa7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0ef87bf411c8daa7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0ef87bf411c8daa7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0ef87bf411c8daa7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0ef87bf411c8daa7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0ef87bf411c8daa7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0ef87bf411c8daa7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0ef87bf411c8daa7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0ef87bf411c8daa7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0ef87bf411c8daa7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0ef87bf411c8daa7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0ef87bf411c8daa7)]
    fn rust_0ef87bf411c8daa7(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0ef87bf411c8daa7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0ef87bf411c8daa7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0EF87BF411C8DAA7,
        GROUP_NAME,
        "count_rust_galleries_galleryname_invmac_0ef87bf411c8daa7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0ef87bf411c8daa7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0ef87bf411c8daa7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0ef87bf411c8daa7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0ef87bf411c8daa7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0ef87bf411c8daa7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0ef87bf411c8daa7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0ef87bf411c8daa7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0ef87bf411c8daa7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0ef87bf411c8daa7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0ef87bf411c8daa7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0ef87bf411c8daa7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0ef87bf411c8daa7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0ef87bf411c8daa7)]
    fn reference_0ef87bf411c8daa7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0ef87bf411c8daa7"
        );
        std::hint::black_box(result)
    }
    fn setup_native_4aa046fd8b2a2bff(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_4AA046FD8B2A2BFF,
        GROUP_NAME,
        "count_dotnet_galleries_galleryname_invmac_4aa046fd8b2a2bff"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_4aa046fd8b2a2bff)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_4aa046fd8b2a2bff)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_4aa046fd8b2a2bff)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_4aa046fd8b2a2bff)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_4aa046fd8b2a2bff)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_4aa046fd8b2a2bff)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_4aa046fd8b2a2bff)]
    #[bench::zero_run(args = (7usize), setup = setup_native_4aa046fd8b2a2bff)]
    #[bench::space_run(args = (8usize), setup = setup_native_4aa046fd8b2a2bff)]
    #[bench::newline_run(args = (9usize), setup = setup_native_4aa046fd8b2a2bff)]
    #[bench::alternating(args = (10usize), setup = setup_native_4aa046fd8b2a2bff)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_4aa046fd8b2a2bff)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_4aa046fd8b2a2bff)]
    fn native_4aa046fd8b2a2bff(input: support::Input) -> usize {
        let result = native_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_4aa046fd8b2a2bff"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4aa046fd8b2a2bff(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4AA046FD8B2A2BFF,
        GROUP_NAME,
        "count_rust_galleries_galleryname_invmac_4aa046fd8b2a2bff"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4aa046fd8b2a2bff)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4aa046fd8b2a2bff)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4aa046fd8b2a2bff)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4aa046fd8b2a2bff)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4aa046fd8b2a2bff)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4aa046fd8b2a2bff)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4aa046fd8b2a2bff)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4aa046fd8b2a2bff)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4aa046fd8b2a2bff)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4aa046fd8b2a2bff)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4aa046fd8b2a2bff)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4aa046fd8b2a2bff)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4aa046fd8b2a2bff)]
    fn rust_4aa046fd8b2a2bff(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4aa046fd8b2a2bff"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4aa046fd8b2a2bff(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4AA046FD8B2A2BFF,
        GROUP_NAME,
        "count_rust_galleries_galleryname_invmac_4aa046fd8b2a2bff"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4aa046fd8b2a2bff)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4aa046fd8b2a2bff)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4aa046fd8b2a2bff)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4aa046fd8b2a2bff)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4aa046fd8b2a2bff)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4aa046fd8b2a2bff)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4aa046fd8b2a2bff)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4aa046fd8b2a2bff)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4aa046fd8b2a2bff)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4aa046fd8b2a2bff)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4aa046fd8b2a2bff)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4aa046fd8b2a2bff)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4aa046fd8b2a2bff)]
    fn reference_4aa046fd8b2a2bff(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4aa046fd8b2a2bff"
        );
        std::hint::black_box(result)
    }
    fn setup_native_651ce99618f4f405(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_651CE99618F4F405,
        GROUP_NAME,
        "count_dotnet_subscriptions_subscriptionid_651ce99618f4f405"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_651ce99618f4f405)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_651ce99618f4f405)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_651ce99618f4f405)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_651ce99618f4f405)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_651ce99618f4f405)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_651ce99618f4f405)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_651ce99618f4f405)]
    #[bench::zero_run(args = (7usize), setup = setup_native_651ce99618f4f405)]
    #[bench::space_run(args = (8usize), setup = setup_native_651ce99618f4f405)]
    #[bench::newline_run(args = (9usize), setup = setup_native_651ce99618f4f405)]
    #[bench::alternating(args = (10usize), setup = setup_native_651ce99618f4f405)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_651ce99618f4f405)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_651ce99618f4f405)]
    fn native_651ce99618f4f405(input: support::Input) -> usize {
        let result = native_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_651ce99618f4f405"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_651ce99618f4f405(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_651CE99618F4F405,
        GROUP_NAME,
        "count_rust_subscriptions_subscriptionid_651ce99618f4f405"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_651ce99618f4f405)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_651ce99618f4f405)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_651ce99618f4f405)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_651ce99618f4f405)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_651ce99618f4f405)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_651ce99618f4f405)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_651ce99618f4f405)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_651ce99618f4f405)]
    #[bench::space_run(args = (8usize), setup = setup_rust_651ce99618f4f405)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_651ce99618f4f405)]
    #[bench::alternating(args = (10usize), setup = setup_rust_651ce99618f4f405)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_651ce99618f4f405)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_651ce99618f4f405)]
    fn rust_651ce99618f4f405(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_651ce99618f4f405"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_651ce99618f4f405(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_651CE99618F4F405,
        GROUP_NAME,
        "count_rust_subscriptions_subscriptionid_651ce99618f4f405"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_651ce99618f4f405)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_651ce99618f4f405)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_651ce99618f4f405)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_651ce99618f4f405)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_651ce99618f4f405)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_651ce99618f4f405)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_651ce99618f4f405)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_651ce99618f4f405)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_651ce99618f4f405)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_651ce99618f4f405)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_651ce99618f4f405)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_651ce99618f4f405)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_651ce99618f4f405)]
    fn reference_651ce99618f4f405(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_651ce99618f4f405"
        );
        std::hint::black_box(result)
    }
    fn setup_native_8cf7fb378f21d104(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_8CF7FB378F21D104,
        GROUP_NAME,
        "count_dotnet_accountname_resourcetype_s_a_8cf7fb378f21d104"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_8cf7fb378f21d104)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_8cf7fb378f21d104)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_8cf7fb378f21d104)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_8cf7fb378f21d104)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_8cf7fb378f21d104)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_8cf7fb378f21d104)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_8cf7fb378f21d104)]
    #[bench::zero_run(args = (7usize), setup = setup_native_8cf7fb378f21d104)]
    #[bench::space_run(args = (8usize), setup = setup_native_8cf7fb378f21d104)]
    #[bench::newline_run(args = (9usize), setup = setup_native_8cf7fb378f21d104)]
    #[bench::alternating(args = (10usize), setup = setup_native_8cf7fb378f21d104)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_8cf7fb378f21d104)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_8cf7fb378f21d104)]
    fn native_8cf7fb378f21d104(input: support::Input) -> usize {
        let result = native_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_8cf7fb378f21d104"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8cf7fb378f21d104(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8CF7FB378F21D104,
        GROUP_NAME,
        "count_rust_accountname_resourcetype_s_a_8cf7fb378f21d104"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8cf7fb378f21d104)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8cf7fb378f21d104)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8cf7fb378f21d104)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8cf7fb378f21d104)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8cf7fb378f21d104)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8cf7fb378f21d104)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8cf7fb378f21d104)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8cf7fb378f21d104)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8cf7fb378f21d104)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8cf7fb378f21d104)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8cf7fb378f21d104)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8cf7fb378f21d104)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8cf7fb378f21d104)]
    fn rust_8cf7fb378f21d104(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8cf7fb378f21d104"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8cf7fb378f21d104(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8CF7FB378F21D104,
        GROUP_NAME,
        "count_rust_accountname_resourcetype_s_a_8cf7fb378f21d104"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8cf7fb378f21d104)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8cf7fb378f21d104)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8cf7fb378f21d104)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8cf7fb378f21d104)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8cf7fb378f21d104)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8cf7fb378f21d104)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8cf7fb378f21d104)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8cf7fb378f21d104)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8cf7fb378f21d104)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8cf7fb378f21d104)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8cf7fb378f21d104)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8cf7fb378f21d104)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8cf7fb378f21d104)]
    fn reference_8cf7fb378f21d104(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8cf7fb378f21d104"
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
                criterion::BenchmarkId::new(NATIVE_A639353F3502132F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a639353f3502132f(regime);
                    bencher.iter(|| native_a639353f3502132f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A639353F3502132F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a639353f3502132f(regime);
                    bencher.iter(|| rust_a639353f3502132f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A639353F3502132F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a639353f3502132f(regime);
                    bencher.iter(|| reference_a639353f3502132f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_7707BFCF58CBE02B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_7707bfcf58cbe02b(regime);
                    bencher.iter(|| native_7707bfcf58cbe02b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7707BFCF58CBE02B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7707bfcf58cbe02b(regime);
                    bencher.iter(|| rust_7707bfcf58cbe02b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7707BFCF58CBE02B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7707bfcf58cbe02b(regime);
                    bencher.iter(|| reference_7707bfcf58cbe02b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_2FB3CA5DFACC75E2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_2fb3ca5dfacc75e2(regime);
                    bencher.iter(|| native_2fb3ca5dfacc75e2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2FB3CA5DFACC75E2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2fb3ca5dfacc75e2(regime);
                    bencher.iter(|| rust_2fb3ca5dfacc75e2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2FB3CA5DFACC75E2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2fb3ca5dfacc75e2(regime);
                    bencher.iter(|| reference_2fb3ca5dfacc75e2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_03BAB38B1506DC46.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_03bab38b1506dc46(regime);
                    bencher.iter(|| native_03bab38b1506dc46(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_03BAB38B1506DC46.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_03bab38b1506dc46(regime);
                    bencher.iter(|| rust_03bab38b1506dc46(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_03BAB38B1506DC46.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_03bab38b1506dc46(regime);
                    bencher.iter(|| reference_03bab38b1506dc46(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_57D39BC8D3EC07B9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_57d39bc8d3ec07b9(regime);
                    bencher.iter(|| native_57d39bc8d3ec07b9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_57D39BC8D3EC07B9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_57d39bc8d3ec07b9(regime);
                    bencher.iter(|| rust_57d39bc8d3ec07b9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_57D39BC8D3EC07B9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_57d39bc8d3ec07b9(regime);
                    bencher.iter(|| reference_57d39bc8d3ec07b9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_0E484D19F7FFE928.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_0e484d19f7ffe928(regime);
                    bencher.iter(|| native_0e484d19f7ffe928(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0E484D19F7FFE928.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0e484d19f7ffe928(regime);
                    bencher.iter(|| rust_0e484d19f7ffe928(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0E484D19F7FFE928.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0e484d19f7ffe928(regime);
                    bencher.iter(|| reference_0e484d19f7ffe928(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_FE52D2AFFFF550A9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_fe52d2affff550a9(regime);
                    bencher.iter(|| native_fe52d2affff550a9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FE52D2AFFFF550A9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_fe52d2affff550a9(regime);
                    bencher.iter(|| rust_fe52d2affff550a9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FE52D2AFFFF550A9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_fe52d2affff550a9(regime);
                    bencher.iter(|| reference_fe52d2affff550a9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_3877D89612EE35E1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_3877d89612ee35e1(regime);
                    bencher.iter(|| native_3877d89612ee35e1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3877D89612EE35E1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3877d89612ee35e1(regime);
                    bencher.iter(|| rust_3877d89612ee35e1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3877D89612EE35E1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3877d89612ee35e1(regime);
                    bencher.iter(|| reference_3877d89612ee35e1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D5777CFD3A651AC1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d5777cfd3a651ac1(regime);
                    bencher.iter(|| native_d5777cfd3a651ac1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D5777CFD3A651AC1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d5777cfd3a651ac1(regime);
                    bencher.iter(|| rust_d5777cfd3a651ac1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D5777CFD3A651AC1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d5777cfd3a651ac1(regime);
                    bencher.iter(|| reference_d5777cfd3a651ac1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A16670BCDF9F24EC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a16670bcdf9f24ec(regime);
                    bencher.iter(|| rust_a16670bcdf9f24ec(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A16670BCDF9F24EC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a16670bcdf9f24ec(regime);
                    bencher.iter(|| reference_a16670bcdf9f24ec(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_31A4F054D7D0B267.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_31a4f054d7d0b267(regime);
                    bencher.iter(|| rust_31a4f054d7d0b267(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_31A4F054D7D0B267.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_31a4f054d7d0b267(regime);
                    bencher.iter(|| reference_31a4f054d7d0b267(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A5AD20BF267069F8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a5ad20bf267069f8(regime);
                    bencher.iter(|| native_a5ad20bf267069f8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A5AD20BF267069F8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a5ad20bf267069f8(regime);
                    bencher.iter(|| rust_a5ad20bf267069f8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A5AD20BF267069F8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a5ad20bf267069f8(regime);
                    bencher.iter(|| reference_a5ad20bf267069f8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_58E8ABBC95695942.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_58e8abbc95695942(regime);
                    bencher.iter(|| native_58e8abbc95695942(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_58E8ABBC95695942.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_58e8abbc95695942(regime);
                    bencher.iter(|| rust_58e8abbc95695942(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_58E8ABBC95695942.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_58e8abbc95695942(regime);
                    bencher.iter(|| reference_58e8abbc95695942(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5346D2AD0AF4D3DF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5346d2ad0af4d3df(regime);
                    bencher.iter(|| rust_5346d2ad0af4d3df(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5346D2AD0AF4D3DF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5346d2ad0af4d3df(regime);
                    bencher.iter(|| reference_5346d2ad0af4d3df(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_DF38C9EFAB4D0BC2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_df38c9efab4d0bc2(regime);
                    bencher.iter(|| native_df38c9efab4d0bc2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DF38C9EFAB4D0BC2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_df38c9efab4d0bc2(regime);
                    bencher.iter(|| rust_df38c9efab4d0bc2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DF38C9EFAB4D0BC2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_df38c9efab4d0bc2(regime);
                    bencher.iter(|| reference_df38c9efab4d0bc2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_54538CA68F1E8440.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_54538ca68f1e8440(regime);
                    bencher.iter(|| rust_54538ca68f1e8440(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_54538CA68F1E8440.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_54538ca68f1e8440(regime);
                    bencher.iter(|| reference_54538ca68f1e8440(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_550EFDF9D5A60539.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_550efdf9d5a60539(regime);
                    bencher.iter(|| native_550efdf9d5a60539(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_550EFDF9D5A60539.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_550efdf9d5a60539(regime);
                    bencher.iter(|| rust_550efdf9d5a60539(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_550EFDF9D5A60539.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_550efdf9d5a60539(regime);
                    bencher.iter(|| reference_550efdf9d5a60539(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_31C7B80E73020456.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_31c7b80e73020456(regime);
                    bencher.iter(|| native_31c7b80e73020456(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_31C7B80E73020456.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_31c7b80e73020456(regime);
                    bencher.iter(|| rust_31c7b80e73020456(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_31C7B80E73020456.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_31c7b80e73020456(regime);
                    bencher.iter(|| reference_31c7b80e73020456(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_075492B5D8C99B9A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_075492b5d8c99b9a(regime);
                    bencher.iter(|| native_075492b5d8c99b9a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_075492B5D8C99B9A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_075492b5d8c99b9a(regime);
                    bencher.iter(|| rust_075492b5d8c99b9a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_075492B5D8C99B9A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_075492b5d8c99b9a(regime);
                    bencher.iter(|| reference_075492b5d8c99b9a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_928A6B3EE759ED40.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_928a6b3ee759ed40(regime);
                    bencher.iter(|| native_928a6b3ee759ed40(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_928A6B3EE759ED40.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_928a6b3ee759ed40(regime);
                    bencher.iter(|| rust_928a6b3ee759ed40(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_928A6B3EE759ED40.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_928a6b3ee759ed40(regime);
                    bencher.iter(|| reference_928a6b3ee759ed40(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_569F8331D783377C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_569f8331d783377c(regime);
                    bencher.iter(|| native_569f8331d783377c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_569F8331D783377C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_569f8331d783377c(regime);
                    bencher.iter(|| rust_569f8331d783377c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_569F8331D783377C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_569f8331d783377c(regime);
                    bencher.iter(|| reference_569f8331d783377c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B8114E64841DDA32.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b8114e64841dda32(regime);
                    bencher.iter(|| native_b8114e64841dda32(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B8114E64841DDA32.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b8114e64841dda32(regime);
                    bencher.iter(|| rust_b8114e64841dda32(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B8114E64841DDA32.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b8114e64841dda32(regime);
                    bencher.iter(|| reference_b8114e64841dda32(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_BE2BE350A027F81A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_be2be350a027f81a(regime);
                    bencher.iter(|| native_be2be350a027f81a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BE2BE350A027F81A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_be2be350a027f81a(regime);
                    bencher.iter(|| rust_be2be350a027f81a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BE2BE350A027F81A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_be2be350a027f81a(regime);
                    bencher.iter(|| reference_be2be350a027f81a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_72D2982541A0518C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_72d2982541a0518c(regime);
                    bencher.iter(|| native_72d2982541a0518c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_72D2982541A0518C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_72d2982541a0518c(regime);
                    bencher.iter(|| rust_72d2982541a0518c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_72D2982541A0518C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_72d2982541a0518c(regime);
                    bencher.iter(|| reference_72d2982541a0518c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_2BF277568FA3FD2A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_2bf277568fa3fd2a(regime);
                    bencher.iter(|| native_2bf277568fa3fd2a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2BF277568FA3FD2A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2bf277568fa3fd2a(regime);
                    bencher.iter(|| rust_2bf277568fa3fd2a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2BF277568FA3FD2A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2bf277568fa3fd2a(regime);
                    bencher.iter(|| reference_2bf277568fa3fd2a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_4C255322D85D6D6A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_4c255322d85d6d6a(regime);
                    bencher.iter(|| native_4c255322d85d6d6a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4C255322D85D6D6A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4c255322d85d6d6a(regime);
                    bencher.iter(|| rust_4c255322d85d6d6a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4C255322D85D6D6A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4c255322d85d6d6a(regime);
                    bencher.iter(|| reference_4c255322d85d6d6a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_74EF1878961DD814.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_74ef1878961dd814(regime);
                    bencher.iter(|| native_74ef1878961dd814(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_74EF1878961DD814.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_74ef1878961dd814(regime);
                    bencher.iter(|| rust_74ef1878961dd814(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_74EF1878961DD814.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_74ef1878961dd814(regime);
                    bencher.iter(|| reference_74ef1878961dd814(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_490F3C061B29974F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_490f3c061b29974f(regime);
                    bencher.iter(|| native_490f3c061b29974f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_490F3C061B29974F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_490f3c061b29974f(regime);
                    bencher.iter(|| rust_490f3c061b29974f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_490F3C061B29974F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_490f3c061b29974f(regime);
                    bencher.iter(|| reference_490f3c061b29974f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_0EF87BF411C8DAA7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_0ef87bf411c8daa7(regime);
                    bencher.iter(|| native_0ef87bf411c8daa7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0EF87BF411C8DAA7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0ef87bf411c8daa7(regime);
                    bencher.iter(|| rust_0ef87bf411c8daa7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0EF87BF411C8DAA7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0ef87bf411c8daa7(regime);
                    bencher.iter(|| reference_0ef87bf411c8daa7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_4AA046FD8B2A2BFF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_4aa046fd8b2a2bff(regime);
                    bencher.iter(|| native_4aa046fd8b2a2bff(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4AA046FD8B2A2BFF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4aa046fd8b2a2bff(regime);
                    bencher.iter(|| rust_4aa046fd8b2a2bff(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4AA046FD8B2A2BFF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4aa046fd8b2a2bff(regime);
                    bencher.iter(|| reference_4aa046fd8b2a2bff(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_651CE99618F4F405.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_651ce99618f4f405(regime);
                    bencher.iter(|| native_651ce99618f4f405(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_651CE99618F4F405.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_651ce99618f4f405(regime);
                    bencher.iter(|| rust_651ce99618f4f405(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_651CE99618F4F405.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_651ce99618f4f405(regime);
                    bencher.iter(|| reference_651ce99618f4f405(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_8CF7FB378F21D104.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_8cf7fb378f21d104(regime);
                    bencher.iter(|| native_8cf7fb378f21d104(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8CF7FB378F21D104.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8cf7fb378f21d104(regime);
                    bencher.iter(|| rust_8cf7fb378f21d104(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8CF7FB378F21D104.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8cf7fb378f21d104(regime);
                    bencher.iter(|| reference_8cf7fb378f21d104(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_A639353F3502132F , RUST_A639353F3502132F , REFERENCE_A639353F3502132F , NATIVE_7707BFCF58CBE02B , RUST_7707BFCF58CBE02B , REFERENCE_7707BFCF58CBE02B , NATIVE_2FB3CA5DFACC75E2 , RUST_2FB3CA5DFACC75E2 , REFERENCE_2FB3CA5DFACC75E2 , NATIVE_03BAB38B1506DC46 , RUST_03BAB38B1506DC46 , REFERENCE_03BAB38B1506DC46 , NATIVE_57D39BC8D3EC07B9 , RUST_57D39BC8D3EC07B9 , REFERENCE_57D39BC8D3EC07B9 , NATIVE_0E484D19F7FFE928 , RUST_0E484D19F7FFE928 , REFERENCE_0E484D19F7FFE928 , NATIVE_FE52D2AFFFF550A9 , RUST_FE52D2AFFFF550A9 , REFERENCE_FE52D2AFFFF550A9 , NATIVE_3877D89612EE35E1 , RUST_3877D89612EE35E1 , REFERENCE_3877D89612EE35E1 , NATIVE_D5777CFD3A651AC1 , RUST_D5777CFD3A651AC1 , REFERENCE_D5777CFD3A651AC1 , RUST_A16670BCDF9F24EC , REFERENCE_A16670BCDF9F24EC , RUST_31A4F054D7D0B267 , REFERENCE_31A4F054D7D0B267 , NATIVE_A5AD20BF267069F8 , RUST_A5AD20BF267069F8 , REFERENCE_A5AD20BF267069F8 , NATIVE_58E8ABBC95695942 , RUST_58E8ABBC95695942 , REFERENCE_58E8ABBC95695942 , RUST_5346D2AD0AF4D3DF , REFERENCE_5346D2AD0AF4D3DF , NATIVE_DF38C9EFAB4D0BC2 , RUST_DF38C9EFAB4D0BC2 , REFERENCE_DF38C9EFAB4D0BC2 , RUST_54538CA68F1E8440 , REFERENCE_54538CA68F1E8440 , NATIVE_550EFDF9D5A60539 , RUST_550EFDF9D5A60539 , REFERENCE_550EFDF9D5A60539 , NATIVE_31C7B80E73020456 , RUST_31C7B80E73020456 , REFERENCE_31C7B80E73020456 , NATIVE_075492B5D8C99B9A , RUST_075492B5D8C99B9A , REFERENCE_075492B5D8C99B9A , NATIVE_928A6B3EE759ED40 , RUST_928A6B3EE759ED40 , REFERENCE_928A6B3EE759ED40 , NATIVE_569F8331D783377C , RUST_569F8331D783377C , REFERENCE_569F8331D783377C , NATIVE_B8114E64841DDA32 , RUST_B8114E64841DDA32 , REFERENCE_B8114E64841DDA32 , NATIVE_BE2BE350A027F81A , RUST_BE2BE350A027F81A , REFERENCE_BE2BE350A027F81A , NATIVE_72D2982541A0518C , RUST_72D2982541A0518C , REFERENCE_72D2982541A0518C , NATIVE_2BF277568FA3FD2A , RUST_2BF277568FA3FD2A , REFERENCE_2BF277568FA3FD2A , NATIVE_4C255322D85D6D6A , RUST_4C255322D85D6D6A , REFERENCE_4C255322D85D6D6A , NATIVE_74EF1878961DD814 , RUST_74EF1878961DD814 , REFERENCE_74EF1878961DD814 , NATIVE_490F3C061B29974F , RUST_490F3C061B29974F , REFERENCE_490F3C061B29974F , NATIVE_0EF87BF411C8DAA7 , RUST_0EF87BF411C8DAA7 , REFERENCE_0EF87BF411C8DAA7 , NATIVE_4AA046FD8B2A2BFF , RUST_4AA046FD8B2A2BFF , REFERENCE_4AA046FD8B2A2BFF , NATIVE_651CE99618F4F405 , RUST_651CE99618F4F405 , REFERENCE_651CE99618F4F405 , NATIVE_8CF7FB378F21D104 , RUST_8CF7FB378F21D104 , REFERENCE_8CF7FB378F21D104] , } , } ,);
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
