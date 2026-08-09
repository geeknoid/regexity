//! Count workloads for related dotnet expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_dotnet_repeat_ascii_000";
regexity::regex!(Native0, "([a-z]+)([A-Z])", dialect = DotNet);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "([a-z]+)([A-Z])", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(Native1, "([0-9]+)x([0-9]+)", dialect = DotNet);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "([0-9]+)x([0-9]+)", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(Native2, "(\\\\*)\"", dialect = DotNet);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, "(\\\\*)\"", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(Native3, "[a-zA-Z0-9-_]+={0,2}", dialect = DotNet);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Rust3, "[a-zA-Z0-9-_]+={0,2}", dialect = Rust);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(Native4, "[ ]+(?:A\\.K\\.A\\.)[ ]+", dialect = DotNet);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Rust4, "[ ]+(?:A\\.K\\.A\\.)[ ]+", dialect = Rust);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(Native5, "[0-9]{2}[0-9]+[ip]", dialect = DotNet);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Rust5, "[0-9]{2}[0-9]+[ip]", dialect = Rust);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(Native6, "\\(?wolfmax4k\\.com\\)?", dialect = DotNet);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Rust6, "\\(?wolfmax4k\\.com\\)?", dialect = Rust);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(Native7, "SHA-1 hash: ([0-9A-Z]+)", dialect = DotNet);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Rust7, "SHA-1 hash: ([0-9A-Z]+)", dialect = Rust);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(Native8, "torrents\\.php\\?id=([0-9]+)", dialect = DotNet);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Rust8, "torrents\\.php\\?id=([0-9]+)", dialect = Rust);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(Native9, "\\/ch([0-9]+)-?([0-9]*)", dialect = DotNet);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Rust9, "\\/ch([0-9]+)-?([0-9]*)", dialect = Rust);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(
    Native10,
    "(?:\\{)(?<token>[a-z0-9]+)(?:\\})",
    dialect = DotNet
);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Rust10, "(?:\\{)(?<token>[a-z0-9]+)(?:\\})", dialect = Rust);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(
    Native11,
    "resourceGroups/([A-Za-z0-9\\-]+)/",
    dialect = DotNet
);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Rust11, "resourceGroups/([A-Za-z0-9\\-]+)/", dialect = Rust);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(Native12, "%%([a-zA-Z0-9_]+)%%", dialect = DotNet);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Rust12, "%%([a-zA-Z0-9_]+)%%", dialect = Rust);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(
    Native13,
    "torrentleech\\.org/rss/download/[0-9]+/(?<secret>[0-9a-z]+)",
    dialect = DotNet
);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(
    Rust13,
    "torrentleech\\.org/rss/download/[0-9]+/(?<secret>[0-9a-z]+)",
    dialect = Rust
);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(Native14, "&[a-z]+;", dialect = DotNet);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(Rust14, "&[a-z]+;", dialect = Rust);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(Native15, "%[0-9A-F]{2}", dialect = DotNet);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Rust15, "%[0-9A-F]{2}", dialect = Rust);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(
    Native16,
    "(?:sharewood)\\.[a-z]{2,3}/api/(?<secret>[a-z0-9]{16,})/",
    dialect = DotNet
);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(
    Rust16,
    "(?:sharewood)\\.[a-z]{2,3}/api/(?<secret>[a-z0-9]{16,})/",
    dialect = Rust
);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(
    Native17,
    "/fetch/[a-z0-9]{32}/(?<secret>[a-z0-9]{32})",
    dialect = DotNet
);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(
    Rust17,
    "/fetch/[a-z0-9]{32}/(?<secret>[a-z0-9]{32})",
    dialect = Rust
);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(Native18, "\u{1b}\\[[0-9;]*m", dialect = DotNet);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(Rust18, "\u{1b}\\[[0-9;]*m", dialect = Rust);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(
    Native19,
    "\\{[-{ ._\\[(]*Release[- ._]Year[-} ._)\\]]*\\}",
    dialect = DotNet
);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(
    Rust19,
    "\\{[-{ ._\\[(]*Release[- ._]Year[-} ._)\\]]*\\}",
    dialect = Rust
);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(Native20, "\\[REQ(UEST)?\\]", dialect = DotNet);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(Rust20, "\\[REQ(UEST)?\\]", dialect = Rust);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(Native21, "\\[REQUEST(ED)?\\]", dialect = DotNet);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(Rust21, "\\[REQUEST(ED)?\\]", dialect = Rust);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(Native22, "</?DocsFrame>", dialect = DotNet);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(Rust22, "</?DocsFrame>", dialect = Rust);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(Native23, "(\\&|\\:|\\\\|\\/)+", dialect = DotNet);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(Rust23, "(\\&|\\:|\\\\|\\/)+", dialect = Rust);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(Native24, "([-_]){2,}", dialect = DotNet);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(Rust24, "([-_]){2,}", dialect = Rust);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(Native25, "[0-9A-Za-z-]+", dialect = DotNet);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(Rust25, "[0-9A-Za-z-]+", dialect = Rust);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(Native26, "[\\/\\\\]+", dialect = DotNet);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(Rust26, "[\\/\\\\]+", dialect = Rust);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(Native27, "[A-Za-z]+", dialect = DotNet);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(Rust27, "[A-Za-z]+", dialect = Rust);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(Native28, "[ -._]+", dialect = DotNet);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(Rust28, "[ -._]+", dialect = Rust);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(Native29, "\\+{2,}", dialect = DotNet);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(Rust29, "\\+{2,}", dialect = Rust);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(Native30, "[A-Za-z0-9\\-_/:\\.]*", dialect = DotNet);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(Rust30, "[A-Za-z0-9\\-_/:\\.]*", dialect = Rust);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
static ENTRIES: [support::Entry; 31usize] = [
    support::Entry {
        local: 0usize,
        index: 2567usize,
        id: "1494b6db462883e8",
        pattern: "([a-z]+)([A-Z])",
        engine: ".NET Regex",
        url: "https://github.com/Azure/azure-powershell/blob/5545850085d33463c88c22c10b10d92aa20a320a/src/Accounts/Accounts/CommonModule/EventHelper.cs",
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
        index: 2328usize,
        id: "9387e5be8c70c9b7",
        pattern: "([0-9]+)x([0-9]+)",
        engine: ".NET Regex",
        url: "https://github.com/Jackett/Jackett/blob/6fe4926bc50d78b2f09ec4c1b2d6436f82cb65a9/src/Jackett.Common/Indexers/Definitions/DonTorrent.cs",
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
        index: 2695usize,
        id: "5e09f49de9aee598",
        pattern: "(\\\\*)\"",
        engine: ".NET Regex",
        url: "https://github.com/NuGet/NuGet.Client/blob/baf40afdc54efdcf4a0541dc6bbedc91ad52d5eb/src/NuGet.Clients/NuGet.CommandLine/MsBuildUtility.cs",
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
        index: 6153usize,
        id: "6a9b71f40d0952a5",
        pattern: "[a-zA-Z0-9-_]+={0,2}",
        engine: ".NET Regex",
        url: "https://github.com/duplicati/duplicati/blob/19b7cbe239ab1e054d6701b63d6da318bc4f9c36/Duplicati/Library/Main/Volumes/BlockVolumeReader.cs",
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
        index: 5317usize,
        id: "be6ed5b28c6cbc90",
        pattern: "[ ]+(?:A\\.K\\.A\\.)[ ]+",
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
        index: 5497usize,
        id: "e8b8b31d4f3e7563",
        pattern: "[0-9]{2}[0-9]+[ip]",
        engine: ".NET Regex",
        url: "https://github.com/jellyfin/jellyfin/blob/904699ba21be3479f6133f3903f87f8adfe81c53/Emby.Naming/Video/VideoListResolver.cs",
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
        index: 6505usize,
        id: "1091df132aba735c",
        pattern: "\\(?wolfmax4k\\.com\\)?",
        engine: ".NET Regex",
        url: "https://github.com/Jackett/Jackett/blob/6fe4926bc50d78b2f09ec4c1b2d6436f82cb65a9/src/Jackett.Common/Indexers/Definitions/Wolfmax4K.cs",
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
        index: 5131usize,
        id: "05695f75836569af",
        pattern: "SHA-1 hash: ([0-9A-Z]+)",
        engine: ".NET Regex",
        url: "https://github.com/dotnet/aspnetcore/blob/d013315aeca63d9ade8a0e70f7d28b64582b6346/src/Shared/CertificateGeneration/MacOSCertificateManager.cs",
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
        index: 13818usize,
        id: "d78f03e70ebd1ad7",
        pattern: "torrents\\.php\\?id=([0-9]+)",
        engine: ".NET Regex",
        url: "https://github.com/Jackett/Jackett/blob/6fe4926bc50d78b2f09ec4c1b2d6436f82cb65a9/src/Jackett.Common/Indexers/Definitions/Libble.cs",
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
        index: 6881usize,
        id: "1389d30724d2a3ae",
        pattern: "\\/ch([0-9]+)-?([0-9]*)",
        engine: ".NET Regex",
        url: "https://github.com/jellyfin/jellyfin/blob/904699ba21be3479f6133f3903f87f8adfe81c53/src/Jellyfin.LiveTv/TunerHosts/HdHomerun/LegacyHdHomerunChannelCommands.cs",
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
        index: 1026usize,
        id: "36c05a4c48c38d73",
        pattern: "(?:\\{)(?<token>[a-z0-9]+)(?:\\})",
        engine: ".NET Regex",
        url: "https://github.com/Sonarr/Sonarr/blob/022f69e14bc333588bc775b9cab98f5e8f12df0c/src/NzbDrone.Core/Localization/LocalizationService.cs",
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
        index: 13705usize,
        id: "9c19fb0bd9b02398",
        pattern: "resourceGroups/([A-Za-z0-9\\-]+)/",
        engine: ".NET Regex",
        url: "https://github.com/Azure/azure-powershell/blob/5545850085d33463c88c22c10b10d92aa20a320a/src/Compute/Compute/VirtualMachine/VirtualMachineBaseCmdlet.cs",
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
        index: 344usize,
        id: "f0549ec103abc066",
        pattern: "%%([a-zA-Z0-9_]+)%%",
        engine: ".NET Regex",
        url: "https://github.com/dotnet/runtime/blob/cd254340926a9de135f596224d5d4daff12c2395/src/coreclr/tools/cdac-build-tool/ContractDescriptorSourceFileEmitter.cs",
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
        index: 13817usize,
        id: "fb6c2a890d57537e",
        pattern: "torrentleech\\.org/rss/download/[0-9]+/(?<secret>[0-9a-z]+)",
        engine: ".NET Regex",
        url: "https://github.com/Jackett/Jackett/blob/6fe4926bc50d78b2f09ec4c1b2d6436f82cb65a9/src/Jackett.Common/Utils/Logging/CleanseLogMessage.cs",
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
        index: 446usize,
        id: "43afaf50d5b7edbf",
        pattern: "&[a-z]+;",
        engine: ".NET Regex",
        url: "https://github.com/Sonarr/Sonarr/blob/022f69e14bc333588bc775b9cab98f5e8f12df0c/src/NzbDrone.Core/Indexers/RssParser.cs",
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
        index: 393usize,
        id: "615ac7681bd2fa62",
        pattern: "%[0-9A-F]{2}",
        engine: ".NET Regex",
        url: "https://github.com/microsoft/kiota/blob/02a60a87c7c9742bdf2be9fb39f71d37f0b0a464/src/Kiota.Builder/Extensions/OpenApiUrlTreeNodeExtensions.cs",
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
        index: 1112usize,
        id: "ffd8dc56a550d612",
        pattern: "(?:sharewood)\\.[a-z]{2,3}/api/(?<secret>[a-z0-9]{16,})/",
        engine: ".NET Regex",
        url: "https://github.com/Jackett/Jackett/blob/6fe4926bc50d78b2f09ec4c1b2d6436f82cb65a9/src/Jackett.Common/Utils/Logging/CleanseLogMessage.cs",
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
        index: 3632usize,
        id: "9df6fd16d67bd974",
        pattern: "/fetch/[a-z0-9]{32}/(?<secret>[a-z0-9]{32})",
        engine: ".NET Regex",
        url: "https://github.com/Jackett/Jackett/blob/6fe4926bc50d78b2f09ec4c1b2d6436f82cb65a9/src/Jackett.Common/Utils/Logging/CleanseLogMessage.cs",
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
        index: 82usize,
        id: "8b41cfd59c7969e7",
        pattern: "\u{1b}\\[[0-9;]*m",
        engine: ".NET Regex",
        url: "https://github.com/dotnet/aspnetcore/blob/d013315aeca63d9ade8a0e70f7d28b64582b6346/src/Middleware/Spa/SpaServices.Extensions/src/Npm/NodeScriptRunner.cs",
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
        index: 8486usize,
        id: "efb6d5a1718a75e4",
        pattern: "\\{[-{ ._\\[(]*Release[- ._]Year[-} ._)\\]]*\\}",
        engine: ".NET Regex",
        url: "https://github.com/Radarr/Radarr/blob/94ef97b1f1187aeeca20d658a747620df8980238/src/NzbDrone.Core/Organizer/FileNameBuilder.cs",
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
        index: 7392usize,
        id: "0163328cf5d5a40a",
        pattern: "\\[REQ(UEST)?\\]",
        engine: ".NET Regex",
        url: "https://github.com/Jackett/Jackett/blob/6fe4926bc50d78b2f09ec4c1b2d6436f82cb65a9/src/Jackett.Common/Indexers/Definitions/SpeedCD.cs",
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
        index: 7393usize,
        id: "a0f53fe1127d9bb5",
        pattern: "\\[REQUEST(ED)?\\]",
        engine: ".NET Regex",
        url: "https://github.com/Jackett/Jackett/blob/6fe4926bc50d78b2f09ec4c1b2d6436f82cb65a9/src/Jackett.Common/Indexers/Definitions/Abstract/SpeedAppTracker.cs",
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
        index: 4277usize,
        id: "503cb674761ec9fb",
        pattern: "</?DocsFrame>",
        engine: ".NET Regex",
        url: "https://github.com/MudBlazor/MudBlazor/blob/e311c3edf9110b2c5391c1b68f25af1952b5b119/src/MudBlazor.Docs.Compiler/ExamplesMarkup.cs",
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
        index: 2590usize,
        id: "024d4e046224fd44",
        pattern: "(\\&|\\:|\\\\|\\/)+",
        engine: ".NET Regex",
        url: "https://github.com/Radarr/Radarr/blob/94ef97b1f1187aeeca20d658a747620df8980238/src/NzbDrone.Core/Parser/Parser.cs",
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
        index: 2310usize,
        id: "674ed4e5ecee67e4",
        pattern: "([-_]){2,}",
        engine: ".NET Regex",
        url: "https://github.com/Sonarr/Sonarr/blob/022f69e14bc333588bc775b9cab98f5e8f12df0c/src/NzbDrone.Common/Extensions/StringExtensions.cs",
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
        index: 5486usize,
        id: "7d2775fee50f8ebf",
        pattern: "[0-9A-Za-z-]+",
        engine: ".NET Regex",
        url: "https://github.com/fsprojects/FAKE/blob/e8e1cae79e3573167d7421c622b51adc8c536004/src/legacy/FakeLib/SemVerHelper.fs",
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
        index: 5627usize,
        id: "8b48732dd3b5ae5f",
        pattern: "[\\/\\\\]+",
        engine: ".NET Regex",
        url: "https://github.com/microsoft/PowerToys/blob/885459a2f4d63bc9548e3b015490c6e16876ad9a/src/modules/launcher/Plugins/Microsoft.Plugin.Folder/Sources/ShellAction.cs",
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
        index: 5588usize,
        id: "8cdc8f6a3267bf4a",
        pattern: "[A-Za-z]+",
        engine: ".NET Regex",
        url: "https://github.com/dotnet/runtime/blob/cd254340926a9de135f596224d5d4daff12c2395/src/mono/wasm/testassets/EntryPoints/NativeRebuildNewAssembly.cs",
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
        index: 5292usize,
        id: "e435eae84ac690d6",
        pattern: "[ -._]+",
        engine: ".NET Regex",
        url: "https://github.com/Jackett/Jackett/blob/6fe4926bc50d78b2f09ec4c1b2d6436f82cb65a9/src/Jackett.Common/Indexers/Definitions/ImmortalSeed.cs",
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
        index: 6580usize,
        id: "bd22182381786f56",
        pattern: "\\+{2,}",
        engine: ".NET Regex",
        url: "https://github.com/Sonarr/Sonarr/blob/022f69e14bc333588bc775b9cab98f5e8f12df0c/src/NzbDrone.Core/IndexerSearch/Definitions/SearchCriteriaBase.cs",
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
        index: 5582usize,
        id: "9663ab6b3b7d6300",
        pattern: "[A-Za-z0-9\\-_/:\\.]*",
        engine: ".NET Regex",
        url: "https://github.com/duplicati/duplicati/blob/19b7cbe239ab1e054d6701b63d6da318bc4f9c36/Duplicati/Library/Utility/Utility.cs",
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
];
mod measurements {
    use super::*;
    fn setup_native_1494b6db462883e8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_1494B6DB462883E8,
        GROUP_NAME,
        "count_dotnet_a_z_a_z_1494b6db462883e8"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_1494b6db462883e8)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_1494b6db462883e8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_1494b6db462883e8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_1494b6db462883e8)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_1494b6db462883e8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_1494b6db462883e8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_1494b6db462883e8)]
    #[bench::zero_run(args = (7usize), setup = setup_native_1494b6db462883e8)]
    #[bench::space_run(args = (8usize), setup = setup_native_1494b6db462883e8)]
    #[bench::newline_run(args = (9usize), setup = setup_native_1494b6db462883e8)]
    #[bench::alternating(args = (10usize), setup = setup_native_1494b6db462883e8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_1494b6db462883e8)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_1494b6db462883e8)]
    fn native_1494b6db462883e8(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_1494b6db462883e8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1494b6db462883e8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1494B6DB462883E8,
        GROUP_NAME,
        "count_rust_a_z_a_z_1494b6db462883e8"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1494b6db462883e8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1494b6db462883e8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1494b6db462883e8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1494b6db462883e8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1494b6db462883e8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1494b6db462883e8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1494b6db462883e8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1494b6db462883e8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1494b6db462883e8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1494b6db462883e8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1494b6db462883e8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1494b6db462883e8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1494b6db462883e8)]
    fn rust_1494b6db462883e8(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1494b6db462883e8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1494b6db462883e8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1494B6DB462883E8,
        GROUP_NAME,
        "count_rust_a_z_a_z_1494b6db462883e8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1494b6db462883e8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1494b6db462883e8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1494b6db462883e8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1494b6db462883e8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1494b6db462883e8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1494b6db462883e8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1494b6db462883e8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1494b6db462883e8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1494b6db462883e8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1494b6db462883e8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1494b6db462883e8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1494b6db462883e8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1494b6db462883e8)]
    fn reference_1494b6db462883e8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1494b6db462883e8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9387e5be8c70c9b7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9387E5BE8C70C9B7,
        GROUP_NAME,
        "count_rust_0_9_x_0_9387e5be8c70c9b7"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9387e5be8c70c9b7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9387e5be8c70c9b7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9387e5be8c70c9b7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9387e5be8c70c9b7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9387e5be8c70c9b7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9387e5be8c70c9b7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9387e5be8c70c9b7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9387e5be8c70c9b7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9387e5be8c70c9b7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9387e5be8c70c9b7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9387e5be8c70c9b7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9387e5be8c70c9b7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9387e5be8c70c9b7)]
    fn rust_9387e5be8c70c9b7(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9387e5be8c70c9b7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9387e5be8c70c9b7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9387E5BE8C70C9B7,
        GROUP_NAME,
        "count_rust_0_9_x_0_9387e5be8c70c9b7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9387e5be8c70c9b7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9387e5be8c70c9b7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9387e5be8c70c9b7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9387e5be8c70c9b7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9387e5be8c70c9b7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9387e5be8c70c9b7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9387e5be8c70c9b7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9387e5be8c70c9b7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9387e5be8c70c9b7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9387e5be8c70c9b7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9387e5be8c70c9b7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9387e5be8c70c9b7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9387e5be8c70c9b7)]
    fn reference_9387e5be8c70c9b7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9387e5be8c70c9b7"
        );
        std::hint::black_box(result)
    }
    fn setup_native_5e09f49de9aee598(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_5E09F49DE9AEE598,
        GROUP_NAME,
        "count_dotnet_pattern_5e09f49de9aee598"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_5e09f49de9aee598)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_5e09f49de9aee598)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_5e09f49de9aee598)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_5e09f49de9aee598)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_5e09f49de9aee598)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_5e09f49de9aee598)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_5e09f49de9aee598)]
    #[bench::zero_run(args = (7usize), setup = setup_native_5e09f49de9aee598)]
    #[bench::space_run(args = (8usize), setup = setup_native_5e09f49de9aee598)]
    #[bench::newline_run(args = (9usize), setup = setup_native_5e09f49de9aee598)]
    #[bench::alternating(args = (10usize), setup = setup_native_5e09f49de9aee598)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_5e09f49de9aee598)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_5e09f49de9aee598)]
    fn native_5e09f49de9aee598(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_5e09f49de9aee598"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5e09f49de9aee598(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5E09F49DE9AEE598,
        GROUP_NAME,
        "count_rust_pattern_5e09f49de9aee598"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5e09f49de9aee598)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5e09f49de9aee598)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5e09f49de9aee598)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5e09f49de9aee598)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5e09f49de9aee598)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5e09f49de9aee598)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5e09f49de9aee598)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5e09f49de9aee598)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5e09f49de9aee598)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5e09f49de9aee598)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5e09f49de9aee598)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5e09f49de9aee598)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5e09f49de9aee598)]
    fn rust_5e09f49de9aee598(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5e09f49de9aee598"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5e09f49de9aee598(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5E09F49DE9AEE598,
        GROUP_NAME,
        "count_rust_pattern_5e09f49de9aee598"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5e09f49de9aee598)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5e09f49de9aee598)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5e09f49de9aee598)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5e09f49de9aee598)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5e09f49de9aee598)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5e09f49de9aee598)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5e09f49de9aee598)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5e09f49de9aee598)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5e09f49de9aee598)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5e09f49de9aee598)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5e09f49de9aee598)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5e09f49de9aee598)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5e09f49de9aee598)]
    fn reference_5e09f49de9aee598(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5e09f49de9aee598"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6a9b71f40d0952a5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6A9B71F40D0952A5,
        GROUP_NAME,
        "count_rust_a_za_z0_9_6a9b71f40d0952a5"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6a9b71f40d0952a5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6a9b71f40d0952a5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6a9b71f40d0952a5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6a9b71f40d0952a5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6a9b71f40d0952a5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6a9b71f40d0952a5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6a9b71f40d0952a5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6a9b71f40d0952a5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6a9b71f40d0952a5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6a9b71f40d0952a5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6a9b71f40d0952a5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6a9b71f40d0952a5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6a9b71f40d0952a5)]
    fn rust_6a9b71f40d0952a5(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6a9b71f40d0952a5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6a9b71f40d0952a5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6A9B71F40D0952A5,
        GROUP_NAME,
        "count_rust_a_za_z0_9_6a9b71f40d0952a5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6a9b71f40d0952a5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6a9b71f40d0952a5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6a9b71f40d0952a5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6a9b71f40d0952a5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6a9b71f40d0952a5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6a9b71f40d0952a5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6a9b71f40d0952a5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6a9b71f40d0952a5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6a9b71f40d0952a5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6a9b71f40d0952a5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6a9b71f40d0952a5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6a9b71f40d0952a5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6a9b71f40d0952a5)]
    fn reference_6a9b71f40d0952a5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6a9b71f40d0952a5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_be6ed5b28c6cbc90(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_BE6ED5B28C6CBC90, GROUP_NAME, "count_rust_a_k_a_be6ed5b28c6cbc90")]
    #[bench::empty(args = (0usize), setup = setup_rust_be6ed5b28c6cbc90)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_be6ed5b28c6cbc90)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_be6ed5b28c6cbc90)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_be6ed5b28c6cbc90)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_be6ed5b28c6cbc90)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_be6ed5b28c6cbc90)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_be6ed5b28c6cbc90)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_be6ed5b28c6cbc90)]
    #[bench::space_run(args = (8usize), setup = setup_rust_be6ed5b28c6cbc90)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_be6ed5b28c6cbc90)]
    #[bench::alternating(args = (10usize), setup = setup_rust_be6ed5b28c6cbc90)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_be6ed5b28c6cbc90)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_be6ed5b28c6cbc90)]
    fn rust_be6ed5b28c6cbc90(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_be6ed5b28c6cbc90"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_be6ed5b28c6cbc90(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BE6ED5B28C6CBC90,
        GROUP_NAME,
        "count_rust_a_k_a_be6ed5b28c6cbc90"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_be6ed5b28c6cbc90)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_be6ed5b28c6cbc90)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_be6ed5b28c6cbc90)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_be6ed5b28c6cbc90)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_be6ed5b28c6cbc90)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_be6ed5b28c6cbc90)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_be6ed5b28c6cbc90)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_be6ed5b28c6cbc90)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_be6ed5b28c6cbc90)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_be6ed5b28c6cbc90)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_be6ed5b28c6cbc90)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_be6ed5b28c6cbc90)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_be6ed5b28c6cbc90)]
    fn reference_be6ed5b28c6cbc90(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_be6ed5b28c6cbc90"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e8b8b31d4f3e7563(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E8B8B31D4F3E7563,
        GROUP_NAME,
        "count_rust_0_9_2_0_e8b8b31d4f3e7563"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e8b8b31d4f3e7563)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e8b8b31d4f3e7563)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e8b8b31d4f3e7563)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e8b8b31d4f3e7563)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e8b8b31d4f3e7563)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e8b8b31d4f3e7563)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e8b8b31d4f3e7563)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e8b8b31d4f3e7563)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e8b8b31d4f3e7563)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e8b8b31d4f3e7563)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e8b8b31d4f3e7563)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e8b8b31d4f3e7563)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e8b8b31d4f3e7563)]
    fn rust_e8b8b31d4f3e7563(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e8b8b31d4f3e7563"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e8b8b31d4f3e7563(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E8B8B31D4F3E7563,
        GROUP_NAME,
        "count_rust_0_9_2_0_e8b8b31d4f3e7563"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e8b8b31d4f3e7563)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e8b8b31d4f3e7563)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e8b8b31d4f3e7563)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e8b8b31d4f3e7563)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e8b8b31d4f3e7563)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e8b8b31d4f3e7563)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e8b8b31d4f3e7563)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e8b8b31d4f3e7563)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e8b8b31d4f3e7563)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e8b8b31d4f3e7563)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e8b8b31d4f3e7563)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e8b8b31d4f3e7563)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e8b8b31d4f3e7563)]
    fn reference_e8b8b31d4f3e7563(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e8b8b31d4f3e7563"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1091df132aba735c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1091DF132ABA735C,
        GROUP_NAME,
        "count_rust_wolfmax4k_com_1091df132aba735c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1091df132aba735c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1091df132aba735c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1091df132aba735c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1091df132aba735c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1091df132aba735c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1091df132aba735c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1091df132aba735c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1091df132aba735c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1091df132aba735c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1091df132aba735c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1091df132aba735c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1091df132aba735c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1091df132aba735c)]
    fn rust_1091df132aba735c(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1091df132aba735c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1091df132aba735c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1091DF132ABA735C,
        GROUP_NAME,
        "count_rust_wolfmax4k_com_1091df132aba735c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1091df132aba735c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1091df132aba735c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1091df132aba735c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1091df132aba735c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1091df132aba735c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1091df132aba735c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1091df132aba735c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1091df132aba735c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1091df132aba735c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1091df132aba735c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1091df132aba735c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1091df132aba735c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1091df132aba735c)]
    fn reference_1091df132aba735c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1091df132aba735c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_05695f75836569af(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_05695F75836569AF,
        GROUP_NAME,
        "count_rust_sha_1_hash_0_05695f75836569af"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_05695f75836569af)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_05695f75836569af)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_05695f75836569af)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_05695f75836569af)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_05695f75836569af)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_05695f75836569af)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_05695f75836569af)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_05695f75836569af)]
    #[bench::space_run(args = (8usize), setup = setup_rust_05695f75836569af)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_05695f75836569af)]
    #[bench::alternating(args = (10usize), setup = setup_rust_05695f75836569af)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_05695f75836569af)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_05695f75836569af)]
    fn rust_05695f75836569af(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_05695f75836569af"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_05695f75836569af(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_05695F75836569AF,
        GROUP_NAME,
        "count_rust_sha_1_hash_0_05695f75836569af"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_05695f75836569af)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_05695f75836569af)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_05695f75836569af)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_05695f75836569af)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_05695f75836569af)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_05695f75836569af)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_05695f75836569af)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_05695f75836569af)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_05695f75836569af)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_05695f75836569af)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_05695f75836569af)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_05695f75836569af)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_05695f75836569af)]
    fn reference_05695f75836569af(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_05695f75836569af"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d78f03e70ebd1ad7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D78F03E70EBD1AD7,
        GROUP_NAME,
        "count_rust_torrents_php_id_0_d78f03e70ebd1ad7"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d78f03e70ebd1ad7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d78f03e70ebd1ad7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d78f03e70ebd1ad7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d78f03e70ebd1ad7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d78f03e70ebd1ad7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d78f03e70ebd1ad7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d78f03e70ebd1ad7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d78f03e70ebd1ad7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d78f03e70ebd1ad7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d78f03e70ebd1ad7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d78f03e70ebd1ad7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d78f03e70ebd1ad7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d78f03e70ebd1ad7)]
    fn rust_d78f03e70ebd1ad7(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d78f03e70ebd1ad7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d78f03e70ebd1ad7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D78F03E70EBD1AD7,
        GROUP_NAME,
        "count_rust_torrents_php_id_0_d78f03e70ebd1ad7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d78f03e70ebd1ad7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d78f03e70ebd1ad7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d78f03e70ebd1ad7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d78f03e70ebd1ad7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d78f03e70ebd1ad7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d78f03e70ebd1ad7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d78f03e70ebd1ad7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d78f03e70ebd1ad7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d78f03e70ebd1ad7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d78f03e70ebd1ad7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d78f03e70ebd1ad7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d78f03e70ebd1ad7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d78f03e70ebd1ad7)]
    fn reference_d78f03e70ebd1ad7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d78f03e70ebd1ad7"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1389d30724d2a3ae(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1389D30724D2A3AE,
        GROUP_NAME,
        "count_rust_ch_0_9_0_1389d30724d2a3ae"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1389d30724d2a3ae)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1389d30724d2a3ae)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1389d30724d2a3ae)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1389d30724d2a3ae)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1389d30724d2a3ae)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1389d30724d2a3ae)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1389d30724d2a3ae)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1389d30724d2a3ae)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1389d30724d2a3ae)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1389d30724d2a3ae)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1389d30724d2a3ae)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1389d30724d2a3ae)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1389d30724d2a3ae)]
    fn rust_1389d30724d2a3ae(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1389d30724d2a3ae"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1389d30724d2a3ae(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1389D30724D2A3AE,
        GROUP_NAME,
        "count_rust_ch_0_9_0_1389d30724d2a3ae"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1389d30724d2a3ae)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1389d30724d2a3ae)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1389d30724d2a3ae)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1389d30724d2a3ae)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1389d30724d2a3ae)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1389d30724d2a3ae)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1389d30724d2a3ae)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1389d30724d2a3ae)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1389d30724d2a3ae)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1389d30724d2a3ae)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1389d30724d2a3ae)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1389d30724d2a3ae)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1389d30724d2a3ae)]
    fn reference_1389d30724d2a3ae(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1389d30724d2a3ae"
        );
        std::hint::black_box(result)
    }
    fn setup_native_36c05a4c48c38d73(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_36C05A4C48C38D73,
        GROUP_NAME,
        "count_dotnet_token_a_z0_9_36c05a4c48c38d73"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_36c05a4c48c38d73)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_36c05a4c48c38d73)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_36c05a4c48c38d73)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_36c05a4c48c38d73)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_36c05a4c48c38d73)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_36c05a4c48c38d73)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_36c05a4c48c38d73)]
    #[bench::zero_run(args = (7usize), setup = setup_native_36c05a4c48c38d73)]
    #[bench::space_run(args = (8usize), setup = setup_native_36c05a4c48c38d73)]
    #[bench::newline_run(args = (9usize), setup = setup_native_36c05a4c48c38d73)]
    #[bench::alternating(args = (10usize), setup = setup_native_36c05a4c48c38d73)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_36c05a4c48c38d73)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_36c05a4c48c38d73)]
    fn native_36c05a4c48c38d73(input: support::Input) -> usize {
        let result = native_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_36c05a4c48c38d73"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_36c05a4c48c38d73(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_36C05A4C48C38D73,
        GROUP_NAME,
        "count_rust_token_a_z0_9_36c05a4c48c38d73"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_36c05a4c48c38d73)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_36c05a4c48c38d73)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_36c05a4c48c38d73)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_36c05a4c48c38d73)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_36c05a4c48c38d73)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_36c05a4c48c38d73)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_36c05a4c48c38d73)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_36c05a4c48c38d73)]
    #[bench::space_run(args = (8usize), setup = setup_rust_36c05a4c48c38d73)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_36c05a4c48c38d73)]
    #[bench::alternating(args = (10usize), setup = setup_rust_36c05a4c48c38d73)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_36c05a4c48c38d73)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_36c05a4c48c38d73)]
    fn rust_36c05a4c48c38d73(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_36c05a4c48c38d73"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_36c05a4c48c38d73(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_36C05A4C48C38D73,
        GROUP_NAME,
        "count_rust_token_a_z0_9_36c05a4c48c38d73"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_36c05a4c48c38d73)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_36c05a4c48c38d73)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_36c05a4c48c38d73)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_36c05a4c48c38d73)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_36c05a4c48c38d73)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_36c05a4c48c38d73)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_36c05a4c48c38d73)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_36c05a4c48c38d73)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_36c05a4c48c38d73)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_36c05a4c48c38d73)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_36c05a4c48c38d73)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_36c05a4c48c38d73)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_36c05a4c48c38d73)]
    fn reference_36c05a4c48c38d73(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_36c05a4c48c38d73"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9c19fb0bd9b02398(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9C19FB0BD9B02398,
        GROUP_NAME,
        "count_rust_resourcegroups_a_za_z0_9c19fb0bd9b02398"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9c19fb0bd9b02398)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9c19fb0bd9b02398)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9c19fb0bd9b02398)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9c19fb0bd9b02398)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9c19fb0bd9b02398)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9c19fb0bd9b02398)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9c19fb0bd9b02398)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9c19fb0bd9b02398)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9c19fb0bd9b02398)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9c19fb0bd9b02398)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9c19fb0bd9b02398)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9c19fb0bd9b02398)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9c19fb0bd9b02398)]
    fn rust_9c19fb0bd9b02398(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9c19fb0bd9b02398"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9c19fb0bd9b02398(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9C19FB0BD9B02398,
        GROUP_NAME,
        "count_rust_resourcegroups_a_za_z0_9c19fb0bd9b02398"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9c19fb0bd9b02398)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9c19fb0bd9b02398)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9c19fb0bd9b02398)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9c19fb0bd9b02398)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9c19fb0bd9b02398)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9c19fb0bd9b02398)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9c19fb0bd9b02398)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9c19fb0bd9b02398)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9c19fb0bd9b02398)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9c19fb0bd9b02398)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9c19fb0bd9b02398)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9c19fb0bd9b02398)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9c19fb0bd9b02398)]
    fn reference_9c19fb0bd9b02398(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9c19fb0bd9b02398"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f0549ec103abc066(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F0549EC103ABC066,
        GROUP_NAME,
        "count_rust_a_za_z0_9_f0549ec103abc066"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f0549ec103abc066)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f0549ec103abc066)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f0549ec103abc066)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f0549ec103abc066)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f0549ec103abc066)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f0549ec103abc066)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f0549ec103abc066)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f0549ec103abc066)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f0549ec103abc066)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f0549ec103abc066)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f0549ec103abc066)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f0549ec103abc066)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f0549ec103abc066)]
    fn rust_f0549ec103abc066(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f0549ec103abc066"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f0549ec103abc066(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F0549EC103ABC066,
        GROUP_NAME,
        "count_rust_a_za_z0_9_f0549ec103abc066"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f0549ec103abc066)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f0549ec103abc066)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f0549ec103abc066)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f0549ec103abc066)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f0549ec103abc066)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f0549ec103abc066)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f0549ec103abc066)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f0549ec103abc066)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f0549ec103abc066)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f0549ec103abc066)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f0549ec103abc066)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f0549ec103abc066)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f0549ec103abc066)]
    fn reference_f0549ec103abc066(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f0549ec103abc066"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_fb6c2a890d57537e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_FB6C2A890D57537E,
        GROUP_NAME,
        "count_rust_torrentleech_org_rss_downloa_fb6c2a890d57537e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_fb6c2a890d57537e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_fb6c2a890d57537e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_fb6c2a890d57537e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_fb6c2a890d57537e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_fb6c2a890d57537e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_fb6c2a890d57537e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_fb6c2a890d57537e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_fb6c2a890d57537e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_fb6c2a890d57537e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_fb6c2a890d57537e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_fb6c2a890d57537e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_fb6c2a890d57537e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_fb6c2a890d57537e)]
    fn rust_fb6c2a890d57537e(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_fb6c2a890d57537e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_fb6c2a890d57537e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FB6C2A890D57537E,
        GROUP_NAME,
        "count_rust_torrentleech_org_rss_downloa_fb6c2a890d57537e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_fb6c2a890d57537e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_fb6c2a890d57537e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_fb6c2a890d57537e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_fb6c2a890d57537e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_fb6c2a890d57537e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_fb6c2a890d57537e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_fb6c2a890d57537e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_fb6c2a890d57537e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_fb6c2a890d57537e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_fb6c2a890d57537e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_fb6c2a890d57537e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_fb6c2a890d57537e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_fb6c2a890d57537e)]
    fn reference_fb6c2a890d57537e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_fb6c2a890d57537e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_43afaf50d5b7edbf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_43AFAF50D5B7EDBF, GROUP_NAME, "count_rust_a_z_43afaf50d5b7edbf")]
    #[bench::empty(args = (0usize), setup = setup_rust_43afaf50d5b7edbf)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_43afaf50d5b7edbf)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_43afaf50d5b7edbf)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_43afaf50d5b7edbf)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_43afaf50d5b7edbf)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_43afaf50d5b7edbf)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_43afaf50d5b7edbf)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_43afaf50d5b7edbf)]
    #[bench::space_run(args = (8usize), setup = setup_rust_43afaf50d5b7edbf)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_43afaf50d5b7edbf)]
    #[bench::alternating(args = (10usize), setup = setup_rust_43afaf50d5b7edbf)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_43afaf50d5b7edbf)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_43afaf50d5b7edbf)]
    fn rust_43afaf50d5b7edbf(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_43afaf50d5b7edbf"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_43afaf50d5b7edbf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_43AFAF50D5B7EDBF,
        GROUP_NAME,
        "count_rust_a_z_43afaf50d5b7edbf"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_43afaf50d5b7edbf)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_43afaf50d5b7edbf)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_43afaf50d5b7edbf)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_43afaf50d5b7edbf)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_43afaf50d5b7edbf)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_43afaf50d5b7edbf)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_43afaf50d5b7edbf)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_43afaf50d5b7edbf)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_43afaf50d5b7edbf)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_43afaf50d5b7edbf)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_43afaf50d5b7edbf)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_43afaf50d5b7edbf)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_43afaf50d5b7edbf)]
    fn reference_43afaf50d5b7edbf(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_43afaf50d5b7edbf"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_615ac7681bd2fa62(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_615AC7681BD2FA62,
        GROUP_NAME,
        "count_rust_0_9a_f_2_615ac7681bd2fa62"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_615ac7681bd2fa62)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_615ac7681bd2fa62)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_615ac7681bd2fa62)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_615ac7681bd2fa62)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_615ac7681bd2fa62)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_615ac7681bd2fa62)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_615ac7681bd2fa62)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_615ac7681bd2fa62)]
    #[bench::space_run(args = (8usize), setup = setup_rust_615ac7681bd2fa62)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_615ac7681bd2fa62)]
    #[bench::alternating(args = (10usize), setup = setup_rust_615ac7681bd2fa62)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_615ac7681bd2fa62)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_615ac7681bd2fa62)]
    fn rust_615ac7681bd2fa62(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_615ac7681bd2fa62"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_615ac7681bd2fa62(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_615AC7681BD2FA62,
        GROUP_NAME,
        "count_rust_0_9a_f_2_615ac7681bd2fa62"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_615ac7681bd2fa62)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_615ac7681bd2fa62)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_615ac7681bd2fa62)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_615ac7681bd2fa62)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_615ac7681bd2fa62)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_615ac7681bd2fa62)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_615ac7681bd2fa62)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_615ac7681bd2fa62)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_615ac7681bd2fa62)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_615ac7681bd2fa62)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_615ac7681bd2fa62)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_615ac7681bd2fa62)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_615ac7681bd2fa62)]
    fn reference_615ac7681bd2fa62(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_615ac7681bd2fa62"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ffd8dc56a550d612(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_FFD8DC56A550D612,
        GROUP_NAME,
        "count_rust_sharewood_a_z_2_ffd8dc56a550d612"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ffd8dc56a550d612)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ffd8dc56a550d612)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ffd8dc56a550d612)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ffd8dc56a550d612)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ffd8dc56a550d612)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ffd8dc56a550d612)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ffd8dc56a550d612)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ffd8dc56a550d612)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ffd8dc56a550d612)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ffd8dc56a550d612)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ffd8dc56a550d612)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ffd8dc56a550d612)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ffd8dc56a550d612)]
    fn rust_ffd8dc56a550d612(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ffd8dc56a550d612"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ffd8dc56a550d612(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FFD8DC56A550D612,
        GROUP_NAME,
        "count_rust_sharewood_a_z_2_ffd8dc56a550d612"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ffd8dc56a550d612)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ffd8dc56a550d612)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ffd8dc56a550d612)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ffd8dc56a550d612)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ffd8dc56a550d612)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ffd8dc56a550d612)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ffd8dc56a550d612)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ffd8dc56a550d612)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ffd8dc56a550d612)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ffd8dc56a550d612)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ffd8dc56a550d612)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ffd8dc56a550d612)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ffd8dc56a550d612)]
    fn reference_ffd8dc56a550d612(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ffd8dc56a550d612"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9df6fd16d67bd974(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9DF6FD16D67BD974,
        GROUP_NAME,
        "count_rust_fetch_a_z0_9_9df6fd16d67bd974"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9df6fd16d67bd974)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9df6fd16d67bd974)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9df6fd16d67bd974)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9df6fd16d67bd974)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9df6fd16d67bd974)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9df6fd16d67bd974)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9df6fd16d67bd974)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9df6fd16d67bd974)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9df6fd16d67bd974)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9df6fd16d67bd974)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9df6fd16d67bd974)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9df6fd16d67bd974)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9df6fd16d67bd974)]
    fn rust_9df6fd16d67bd974(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9df6fd16d67bd974"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9df6fd16d67bd974(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9DF6FD16D67BD974,
        GROUP_NAME,
        "count_rust_fetch_a_z0_9_9df6fd16d67bd974"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9df6fd16d67bd974)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9df6fd16d67bd974)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9df6fd16d67bd974)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9df6fd16d67bd974)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9df6fd16d67bd974)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9df6fd16d67bd974)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9df6fd16d67bd974)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9df6fd16d67bd974)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9df6fd16d67bd974)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9df6fd16d67bd974)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9df6fd16d67bd974)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9df6fd16d67bd974)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9df6fd16d67bd974)]
    fn reference_9df6fd16d67bd974(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9df6fd16d67bd974"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8b41cfd59c7969e7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_8B41CFD59C7969E7, GROUP_NAME, "count_rust_0_9_m_8b41cfd59c7969e7")]
    #[bench::empty(args = (0usize), setup = setup_rust_8b41cfd59c7969e7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8b41cfd59c7969e7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8b41cfd59c7969e7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8b41cfd59c7969e7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8b41cfd59c7969e7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8b41cfd59c7969e7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8b41cfd59c7969e7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8b41cfd59c7969e7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8b41cfd59c7969e7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8b41cfd59c7969e7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8b41cfd59c7969e7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8b41cfd59c7969e7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8b41cfd59c7969e7)]
    fn rust_8b41cfd59c7969e7(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8b41cfd59c7969e7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8b41cfd59c7969e7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8B41CFD59C7969E7,
        GROUP_NAME,
        "count_rust_0_9_m_8b41cfd59c7969e7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8b41cfd59c7969e7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8b41cfd59c7969e7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8b41cfd59c7969e7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8b41cfd59c7969e7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8b41cfd59c7969e7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8b41cfd59c7969e7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8b41cfd59c7969e7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8b41cfd59c7969e7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8b41cfd59c7969e7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8b41cfd59c7969e7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8b41cfd59c7969e7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8b41cfd59c7969e7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8b41cfd59c7969e7)]
    fn reference_8b41cfd59c7969e7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8b41cfd59c7969e7"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_efb6d5a1718a75e4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_EFB6D5A1718A75E4,
        GROUP_NAME,
        "count_rust_release_year_efb6d5a1718a75e4"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_efb6d5a1718a75e4)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_efb6d5a1718a75e4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_efb6d5a1718a75e4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_efb6d5a1718a75e4)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_efb6d5a1718a75e4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_efb6d5a1718a75e4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_efb6d5a1718a75e4)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_efb6d5a1718a75e4)]
    #[bench::space_run(args = (8usize), setup = setup_rust_efb6d5a1718a75e4)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_efb6d5a1718a75e4)]
    #[bench::alternating(args = (10usize), setup = setup_rust_efb6d5a1718a75e4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_efb6d5a1718a75e4)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_efb6d5a1718a75e4)]
    fn rust_efb6d5a1718a75e4(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_efb6d5a1718a75e4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_efb6d5a1718a75e4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_EFB6D5A1718A75E4,
        GROUP_NAME,
        "count_rust_release_year_efb6d5a1718a75e4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_efb6d5a1718a75e4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_efb6d5a1718a75e4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_efb6d5a1718a75e4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_efb6d5a1718a75e4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_efb6d5a1718a75e4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_efb6d5a1718a75e4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_efb6d5a1718a75e4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_efb6d5a1718a75e4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_efb6d5a1718a75e4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_efb6d5a1718a75e4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_efb6d5a1718a75e4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_efb6d5a1718a75e4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_efb6d5a1718a75e4)]
    fn reference_efb6d5a1718a75e4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_efb6d5a1718a75e4"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0163328cf5d5a40a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0163328CF5D5A40A,
        GROUP_NAME,
        "count_rust_req_uest_0163328cf5d5a40a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0163328cf5d5a40a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0163328cf5d5a40a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0163328cf5d5a40a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0163328cf5d5a40a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0163328cf5d5a40a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0163328cf5d5a40a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0163328cf5d5a40a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0163328cf5d5a40a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0163328cf5d5a40a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0163328cf5d5a40a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0163328cf5d5a40a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0163328cf5d5a40a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0163328cf5d5a40a)]
    fn rust_0163328cf5d5a40a(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0163328cf5d5a40a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0163328cf5d5a40a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0163328CF5D5A40A,
        GROUP_NAME,
        "count_rust_req_uest_0163328cf5d5a40a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0163328cf5d5a40a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0163328cf5d5a40a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0163328cf5d5a40a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0163328cf5d5a40a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0163328cf5d5a40a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0163328cf5d5a40a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0163328cf5d5a40a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0163328cf5d5a40a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0163328cf5d5a40a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0163328cf5d5a40a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0163328cf5d5a40a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0163328cf5d5a40a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0163328cf5d5a40a)]
    fn reference_0163328cf5d5a40a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0163328cf5d5a40a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a0f53fe1127d9bb5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A0F53FE1127D9BB5,
        GROUP_NAME,
        "count_rust_request_ed_a0f53fe1127d9bb5"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a0f53fe1127d9bb5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a0f53fe1127d9bb5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a0f53fe1127d9bb5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a0f53fe1127d9bb5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a0f53fe1127d9bb5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a0f53fe1127d9bb5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a0f53fe1127d9bb5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a0f53fe1127d9bb5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a0f53fe1127d9bb5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a0f53fe1127d9bb5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a0f53fe1127d9bb5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a0f53fe1127d9bb5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a0f53fe1127d9bb5)]
    fn rust_a0f53fe1127d9bb5(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a0f53fe1127d9bb5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a0f53fe1127d9bb5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A0F53FE1127D9BB5,
        GROUP_NAME,
        "count_rust_request_ed_a0f53fe1127d9bb5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a0f53fe1127d9bb5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a0f53fe1127d9bb5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a0f53fe1127d9bb5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a0f53fe1127d9bb5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a0f53fe1127d9bb5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a0f53fe1127d9bb5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a0f53fe1127d9bb5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a0f53fe1127d9bb5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a0f53fe1127d9bb5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a0f53fe1127d9bb5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a0f53fe1127d9bb5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a0f53fe1127d9bb5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a0f53fe1127d9bb5)]
    fn reference_a0f53fe1127d9bb5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a0f53fe1127d9bb5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_503cb674761ec9fb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_503CB674761EC9FB,
        GROUP_NAME,
        "count_rust_docsframe_503cb674761ec9fb"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_503cb674761ec9fb)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_503cb674761ec9fb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_503cb674761ec9fb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_503cb674761ec9fb)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_503cb674761ec9fb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_503cb674761ec9fb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_503cb674761ec9fb)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_503cb674761ec9fb)]
    #[bench::space_run(args = (8usize), setup = setup_rust_503cb674761ec9fb)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_503cb674761ec9fb)]
    #[bench::alternating(args = (10usize), setup = setup_rust_503cb674761ec9fb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_503cb674761ec9fb)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_503cb674761ec9fb)]
    fn rust_503cb674761ec9fb(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_503cb674761ec9fb"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_503cb674761ec9fb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_503CB674761EC9FB,
        GROUP_NAME,
        "count_rust_docsframe_503cb674761ec9fb"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_503cb674761ec9fb)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_503cb674761ec9fb)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_503cb674761ec9fb)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_503cb674761ec9fb)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_503cb674761ec9fb)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_503cb674761ec9fb)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_503cb674761ec9fb)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_503cb674761ec9fb)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_503cb674761ec9fb)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_503cb674761ec9fb)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_503cb674761ec9fb)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_503cb674761ec9fb)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_503cb674761ec9fb)]
    fn reference_503cb674761ec9fb(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_503cb674761ec9fb"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_024d4e046224fd44(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_024D4E046224FD44,
        GROUP_NAME,
        "count_rust_pattern_024d4e046224fd44"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_024d4e046224fd44)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_024d4e046224fd44)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_024d4e046224fd44)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_024d4e046224fd44)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_024d4e046224fd44)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_024d4e046224fd44)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_024d4e046224fd44)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_024d4e046224fd44)]
    #[bench::space_run(args = (8usize), setup = setup_rust_024d4e046224fd44)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_024d4e046224fd44)]
    #[bench::alternating(args = (10usize), setup = setup_rust_024d4e046224fd44)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_024d4e046224fd44)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_024d4e046224fd44)]
    fn rust_024d4e046224fd44(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_024d4e046224fd44"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_024d4e046224fd44(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_024D4E046224FD44,
        GROUP_NAME,
        "count_rust_pattern_024d4e046224fd44"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_024d4e046224fd44)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_024d4e046224fd44)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_024d4e046224fd44)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_024d4e046224fd44)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_024d4e046224fd44)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_024d4e046224fd44)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_024d4e046224fd44)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_024d4e046224fd44)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_024d4e046224fd44)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_024d4e046224fd44)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_024d4e046224fd44)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_024d4e046224fd44)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_024d4e046224fd44)]
    fn reference_024d4e046224fd44(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_024d4e046224fd44"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_674ed4e5ecee67e4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_674ED4E5ECEE67E4, GROUP_NAME, "count_rust_2_674ed4e5ecee67e4")]
    #[bench::empty(args = (0usize), setup = setup_rust_674ed4e5ecee67e4)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_674ed4e5ecee67e4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_674ed4e5ecee67e4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_674ed4e5ecee67e4)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_674ed4e5ecee67e4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_674ed4e5ecee67e4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_674ed4e5ecee67e4)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_674ed4e5ecee67e4)]
    #[bench::space_run(args = (8usize), setup = setup_rust_674ed4e5ecee67e4)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_674ed4e5ecee67e4)]
    #[bench::alternating(args = (10usize), setup = setup_rust_674ed4e5ecee67e4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_674ed4e5ecee67e4)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_674ed4e5ecee67e4)]
    fn rust_674ed4e5ecee67e4(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_674ed4e5ecee67e4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_674ed4e5ecee67e4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_674ED4E5ECEE67E4,
        GROUP_NAME,
        "count_rust_2_674ed4e5ecee67e4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_674ed4e5ecee67e4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_674ed4e5ecee67e4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_674ed4e5ecee67e4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_674ed4e5ecee67e4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_674ed4e5ecee67e4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_674ed4e5ecee67e4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_674ed4e5ecee67e4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_674ed4e5ecee67e4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_674ed4e5ecee67e4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_674ed4e5ecee67e4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_674ed4e5ecee67e4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_674ed4e5ecee67e4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_674ed4e5ecee67e4)]
    fn reference_674ed4e5ecee67e4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_674ed4e5ecee67e4"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7d2775fee50f8ebf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7D2775FEE50F8EBF,
        GROUP_NAME,
        "count_rust_0_9a_za_z_7d2775fee50f8ebf"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7d2775fee50f8ebf)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7d2775fee50f8ebf)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7d2775fee50f8ebf)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7d2775fee50f8ebf)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7d2775fee50f8ebf)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7d2775fee50f8ebf)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7d2775fee50f8ebf)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7d2775fee50f8ebf)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7d2775fee50f8ebf)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7d2775fee50f8ebf)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7d2775fee50f8ebf)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7d2775fee50f8ebf)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7d2775fee50f8ebf)]
    fn rust_7d2775fee50f8ebf(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7d2775fee50f8ebf"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7d2775fee50f8ebf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7D2775FEE50F8EBF,
        GROUP_NAME,
        "count_rust_0_9a_za_z_7d2775fee50f8ebf"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7d2775fee50f8ebf)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7d2775fee50f8ebf)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7d2775fee50f8ebf)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7d2775fee50f8ebf)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7d2775fee50f8ebf)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7d2775fee50f8ebf)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7d2775fee50f8ebf)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7d2775fee50f8ebf)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7d2775fee50f8ebf)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7d2775fee50f8ebf)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7d2775fee50f8ebf)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7d2775fee50f8ebf)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7d2775fee50f8ebf)]
    fn reference_7d2775fee50f8ebf(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7d2775fee50f8ebf"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8b48732dd3b5ae5f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8B48732DD3B5AE5F,
        GROUP_NAME,
        "count_rust_pattern_8b48732dd3b5ae5f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8b48732dd3b5ae5f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8b48732dd3b5ae5f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8b48732dd3b5ae5f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8b48732dd3b5ae5f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8b48732dd3b5ae5f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8b48732dd3b5ae5f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8b48732dd3b5ae5f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8b48732dd3b5ae5f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8b48732dd3b5ae5f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8b48732dd3b5ae5f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8b48732dd3b5ae5f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8b48732dd3b5ae5f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8b48732dd3b5ae5f)]
    fn rust_8b48732dd3b5ae5f(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8b48732dd3b5ae5f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8b48732dd3b5ae5f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8B48732DD3B5AE5F,
        GROUP_NAME,
        "count_rust_pattern_8b48732dd3b5ae5f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8b48732dd3b5ae5f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8b48732dd3b5ae5f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8b48732dd3b5ae5f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8b48732dd3b5ae5f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8b48732dd3b5ae5f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8b48732dd3b5ae5f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8b48732dd3b5ae5f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8b48732dd3b5ae5f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8b48732dd3b5ae5f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8b48732dd3b5ae5f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8b48732dd3b5ae5f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8b48732dd3b5ae5f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8b48732dd3b5ae5f)]
    fn reference_8b48732dd3b5ae5f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8b48732dd3b5ae5f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8cdc8f6a3267bf4a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8CDC8F6A3267BF4A,
        GROUP_NAME,
        "count_rust_a_za_z_8cdc8f6a3267bf4a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8cdc8f6a3267bf4a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8cdc8f6a3267bf4a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8cdc8f6a3267bf4a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8cdc8f6a3267bf4a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8cdc8f6a3267bf4a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8cdc8f6a3267bf4a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8cdc8f6a3267bf4a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8cdc8f6a3267bf4a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8cdc8f6a3267bf4a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8cdc8f6a3267bf4a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8cdc8f6a3267bf4a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8cdc8f6a3267bf4a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8cdc8f6a3267bf4a)]
    fn rust_8cdc8f6a3267bf4a(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8cdc8f6a3267bf4a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8cdc8f6a3267bf4a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8CDC8F6A3267BF4A,
        GROUP_NAME,
        "count_rust_a_za_z_8cdc8f6a3267bf4a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8cdc8f6a3267bf4a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8cdc8f6a3267bf4a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8cdc8f6a3267bf4a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8cdc8f6a3267bf4a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8cdc8f6a3267bf4a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8cdc8f6a3267bf4a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8cdc8f6a3267bf4a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8cdc8f6a3267bf4a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8cdc8f6a3267bf4a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8cdc8f6a3267bf4a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8cdc8f6a3267bf4a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8cdc8f6a3267bf4a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8cdc8f6a3267bf4a)]
    fn reference_8cdc8f6a3267bf4a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8cdc8f6a3267bf4a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e435eae84ac690d6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E435EAE84AC690D6,
        GROUP_NAME,
        "count_rust_pattern_e435eae84ac690d6"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e435eae84ac690d6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e435eae84ac690d6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e435eae84ac690d6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e435eae84ac690d6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e435eae84ac690d6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e435eae84ac690d6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e435eae84ac690d6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e435eae84ac690d6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e435eae84ac690d6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e435eae84ac690d6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e435eae84ac690d6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e435eae84ac690d6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e435eae84ac690d6)]
    fn rust_e435eae84ac690d6(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e435eae84ac690d6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e435eae84ac690d6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E435EAE84AC690D6,
        GROUP_NAME,
        "count_rust_pattern_e435eae84ac690d6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e435eae84ac690d6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e435eae84ac690d6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e435eae84ac690d6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e435eae84ac690d6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e435eae84ac690d6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e435eae84ac690d6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e435eae84ac690d6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e435eae84ac690d6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e435eae84ac690d6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e435eae84ac690d6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e435eae84ac690d6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e435eae84ac690d6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e435eae84ac690d6)]
    fn reference_e435eae84ac690d6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e435eae84ac690d6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_bd22182381786f56(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_BD22182381786F56, GROUP_NAME, "count_rust_2_bd22182381786f56")]
    #[bench::empty(args = (0usize), setup = setup_rust_bd22182381786f56)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_bd22182381786f56)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_bd22182381786f56)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_bd22182381786f56)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_bd22182381786f56)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_bd22182381786f56)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_bd22182381786f56)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_bd22182381786f56)]
    #[bench::space_run(args = (8usize), setup = setup_rust_bd22182381786f56)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_bd22182381786f56)]
    #[bench::alternating(args = (10usize), setup = setup_rust_bd22182381786f56)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_bd22182381786f56)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_bd22182381786f56)]
    fn rust_bd22182381786f56(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_bd22182381786f56"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_bd22182381786f56(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BD22182381786F56,
        GROUP_NAME,
        "count_rust_2_bd22182381786f56"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_bd22182381786f56)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_bd22182381786f56)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_bd22182381786f56)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_bd22182381786f56)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_bd22182381786f56)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_bd22182381786f56)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_bd22182381786f56)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_bd22182381786f56)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_bd22182381786f56)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_bd22182381786f56)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_bd22182381786f56)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_bd22182381786f56)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_bd22182381786f56)]
    fn reference_bd22182381786f56(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_bd22182381786f56"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9663ab6b3b7d6300(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9663AB6B3B7D6300,
        GROUP_NAME,
        "count_rust_a_za_z0_9_9663ab6b3b7d6300"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9663ab6b3b7d6300)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9663ab6b3b7d6300)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9663ab6b3b7d6300)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9663ab6b3b7d6300)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9663ab6b3b7d6300)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9663ab6b3b7d6300)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9663ab6b3b7d6300)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9663ab6b3b7d6300)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9663ab6b3b7d6300)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9663ab6b3b7d6300)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9663ab6b3b7d6300)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9663ab6b3b7d6300)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9663ab6b3b7d6300)]
    fn rust_9663ab6b3b7d6300(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9663ab6b3b7d6300"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9663ab6b3b7d6300(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9663AB6B3B7D6300,
        GROUP_NAME,
        "count_rust_a_za_z0_9_9663ab6b3b7d6300"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9663ab6b3b7d6300)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9663ab6b3b7d6300)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9663ab6b3b7d6300)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9663ab6b3b7d6300)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9663ab6b3b7d6300)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9663ab6b3b7d6300)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9663ab6b3b7d6300)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9663ab6b3b7d6300)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9663ab6b3b7d6300)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9663ab6b3b7d6300)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9663ab6b3b7d6300)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9663ab6b3b7d6300)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9663ab6b3b7d6300)]
    fn reference_9663ab6b3b7d6300(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9663ab6b3b7d6300"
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
                criterion::BenchmarkId::new(NATIVE_1494B6DB462883E8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_1494b6db462883e8(regime);
                    bencher.iter(|| native_1494b6db462883e8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1494B6DB462883E8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1494b6db462883e8(regime);
                    bencher.iter(|| rust_1494b6db462883e8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1494B6DB462883E8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1494b6db462883e8(regime);
                    bencher.iter(|| reference_1494b6db462883e8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9387E5BE8C70C9B7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9387e5be8c70c9b7(regime);
                    bencher.iter(|| rust_9387e5be8c70c9b7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9387E5BE8C70C9B7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9387e5be8c70c9b7(regime);
                    bencher.iter(|| reference_9387e5be8c70c9b7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_5E09F49DE9AEE598.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_5e09f49de9aee598(regime);
                    bencher.iter(|| native_5e09f49de9aee598(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5E09F49DE9AEE598.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5e09f49de9aee598(regime);
                    bencher.iter(|| rust_5e09f49de9aee598(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5E09F49DE9AEE598.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5e09f49de9aee598(regime);
                    bencher.iter(|| reference_5e09f49de9aee598(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6A9B71F40D0952A5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6a9b71f40d0952a5(regime);
                    bencher.iter(|| rust_6a9b71f40d0952a5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6A9B71F40D0952A5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6a9b71f40d0952a5(regime);
                    bencher.iter(|| reference_6a9b71f40d0952a5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BE6ED5B28C6CBC90.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_be6ed5b28c6cbc90(regime);
                    bencher.iter(|| rust_be6ed5b28c6cbc90(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BE6ED5B28C6CBC90.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_be6ed5b28c6cbc90(regime);
                    bencher.iter(|| reference_be6ed5b28c6cbc90(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E8B8B31D4F3E7563.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e8b8b31d4f3e7563(regime);
                    bencher.iter(|| rust_e8b8b31d4f3e7563(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E8B8B31D4F3E7563.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e8b8b31d4f3e7563(regime);
                    bencher.iter(|| reference_e8b8b31d4f3e7563(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1091DF132ABA735C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1091df132aba735c(regime);
                    bencher.iter(|| rust_1091df132aba735c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1091DF132ABA735C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1091df132aba735c(regime);
                    bencher.iter(|| reference_1091df132aba735c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_05695F75836569AF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_05695f75836569af(regime);
                    bencher.iter(|| rust_05695f75836569af(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_05695F75836569AF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_05695f75836569af(regime);
                    bencher.iter(|| reference_05695f75836569af(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D78F03E70EBD1AD7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d78f03e70ebd1ad7(regime);
                    bencher.iter(|| rust_d78f03e70ebd1ad7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D78F03E70EBD1AD7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d78f03e70ebd1ad7(regime);
                    bencher.iter(|| reference_d78f03e70ebd1ad7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1389D30724D2A3AE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1389d30724d2a3ae(regime);
                    bencher.iter(|| rust_1389d30724d2a3ae(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1389D30724D2A3AE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1389d30724d2a3ae(regime);
                    bencher.iter(|| reference_1389d30724d2a3ae(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_36C05A4C48C38D73.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_36c05a4c48c38d73(regime);
                    bencher.iter(|| native_36c05a4c48c38d73(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_36C05A4C48C38D73.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_36c05a4c48c38d73(regime);
                    bencher.iter(|| rust_36c05a4c48c38d73(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_36C05A4C48C38D73.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_36c05a4c48c38d73(regime);
                    bencher.iter(|| reference_36c05a4c48c38d73(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9C19FB0BD9B02398.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9c19fb0bd9b02398(regime);
                    bencher.iter(|| rust_9c19fb0bd9b02398(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9C19FB0BD9B02398.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9c19fb0bd9b02398(regime);
                    bencher.iter(|| reference_9c19fb0bd9b02398(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F0549EC103ABC066.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f0549ec103abc066(regime);
                    bencher.iter(|| rust_f0549ec103abc066(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F0549EC103ABC066.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f0549ec103abc066(regime);
                    bencher.iter(|| reference_f0549ec103abc066(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FB6C2A890D57537E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_fb6c2a890d57537e(regime);
                    bencher.iter(|| rust_fb6c2a890d57537e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FB6C2A890D57537E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_fb6c2a890d57537e(regime);
                    bencher.iter(|| reference_fb6c2a890d57537e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_43AFAF50D5B7EDBF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_43afaf50d5b7edbf(regime);
                    bencher.iter(|| rust_43afaf50d5b7edbf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_43AFAF50D5B7EDBF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_43afaf50d5b7edbf(regime);
                    bencher.iter(|| reference_43afaf50d5b7edbf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_615AC7681BD2FA62.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_615ac7681bd2fa62(regime);
                    bencher.iter(|| rust_615ac7681bd2fa62(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_615AC7681BD2FA62.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_615ac7681bd2fa62(regime);
                    bencher.iter(|| reference_615ac7681bd2fa62(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FFD8DC56A550D612.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ffd8dc56a550d612(regime);
                    bencher.iter(|| rust_ffd8dc56a550d612(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FFD8DC56A550D612.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ffd8dc56a550d612(regime);
                    bencher.iter(|| reference_ffd8dc56a550d612(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9DF6FD16D67BD974.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9df6fd16d67bd974(regime);
                    bencher.iter(|| rust_9df6fd16d67bd974(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9DF6FD16D67BD974.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9df6fd16d67bd974(regime);
                    bencher.iter(|| reference_9df6fd16d67bd974(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8B41CFD59C7969E7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8b41cfd59c7969e7(regime);
                    bencher.iter(|| rust_8b41cfd59c7969e7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8B41CFD59C7969E7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8b41cfd59c7969e7(regime);
                    bencher.iter(|| reference_8b41cfd59c7969e7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_EFB6D5A1718A75E4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_efb6d5a1718a75e4(regime);
                    bencher.iter(|| rust_efb6d5a1718a75e4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_EFB6D5A1718A75E4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_efb6d5a1718a75e4(regime);
                    bencher.iter(|| reference_efb6d5a1718a75e4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0163328CF5D5A40A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0163328cf5d5a40a(regime);
                    bencher.iter(|| rust_0163328cf5d5a40a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0163328CF5D5A40A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0163328cf5d5a40a(regime);
                    bencher.iter(|| reference_0163328cf5d5a40a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A0F53FE1127D9BB5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a0f53fe1127d9bb5(regime);
                    bencher.iter(|| rust_a0f53fe1127d9bb5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A0F53FE1127D9BB5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a0f53fe1127d9bb5(regime);
                    bencher.iter(|| reference_a0f53fe1127d9bb5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_503CB674761EC9FB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_503cb674761ec9fb(regime);
                    bencher.iter(|| rust_503cb674761ec9fb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_503CB674761EC9FB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_503cb674761ec9fb(regime);
                    bencher.iter(|| reference_503cb674761ec9fb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_024D4E046224FD44.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_024d4e046224fd44(regime);
                    bencher.iter(|| rust_024d4e046224fd44(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_024D4E046224FD44.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_024d4e046224fd44(regime);
                    bencher.iter(|| reference_024d4e046224fd44(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_674ED4E5ECEE67E4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_674ed4e5ecee67e4(regime);
                    bencher.iter(|| rust_674ed4e5ecee67e4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_674ED4E5ECEE67E4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_674ed4e5ecee67e4(regime);
                    bencher.iter(|| reference_674ed4e5ecee67e4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7D2775FEE50F8EBF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7d2775fee50f8ebf(regime);
                    bencher.iter(|| rust_7d2775fee50f8ebf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7D2775FEE50F8EBF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7d2775fee50f8ebf(regime);
                    bencher.iter(|| reference_7d2775fee50f8ebf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8B48732DD3B5AE5F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8b48732dd3b5ae5f(regime);
                    bencher.iter(|| rust_8b48732dd3b5ae5f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8B48732DD3B5AE5F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8b48732dd3b5ae5f(regime);
                    bencher.iter(|| reference_8b48732dd3b5ae5f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8CDC8F6A3267BF4A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8cdc8f6a3267bf4a(regime);
                    bencher.iter(|| rust_8cdc8f6a3267bf4a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8CDC8F6A3267BF4A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8cdc8f6a3267bf4a(regime);
                    bencher.iter(|| reference_8cdc8f6a3267bf4a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E435EAE84AC690D6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e435eae84ac690d6(regime);
                    bencher.iter(|| rust_e435eae84ac690d6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E435EAE84AC690D6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e435eae84ac690d6(regime);
                    bencher.iter(|| reference_e435eae84ac690d6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BD22182381786F56.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_bd22182381786f56(regime);
                    bencher.iter(|| rust_bd22182381786f56(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BD22182381786F56.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_bd22182381786f56(regime);
                    bencher.iter(|| reference_bd22182381786f56(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9663AB6B3B7D6300.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9663ab6b3b7d6300(regime);
                    bencher.iter(|| rust_9663ab6b3b7d6300(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9663AB6B3B7D6300.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9663ab6b3b7d6300(regime);
                    bencher.iter(|| reference_9663ab6b3b7d6300(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_1494B6DB462883E8 , RUST_1494B6DB462883E8 , REFERENCE_1494B6DB462883E8 , RUST_9387E5BE8C70C9B7 , REFERENCE_9387E5BE8C70C9B7 , NATIVE_5E09F49DE9AEE598 , RUST_5E09F49DE9AEE598 , REFERENCE_5E09F49DE9AEE598 , RUST_6A9B71F40D0952A5 , REFERENCE_6A9B71F40D0952A5 , RUST_BE6ED5B28C6CBC90 , REFERENCE_BE6ED5B28C6CBC90 , RUST_E8B8B31D4F3E7563 , REFERENCE_E8B8B31D4F3E7563 , RUST_1091DF132ABA735C , REFERENCE_1091DF132ABA735C , RUST_05695F75836569AF , REFERENCE_05695F75836569AF , RUST_D78F03E70EBD1AD7 , REFERENCE_D78F03E70EBD1AD7 , RUST_1389D30724D2A3AE , REFERENCE_1389D30724D2A3AE , NATIVE_36C05A4C48C38D73 , RUST_36C05A4C48C38D73 , REFERENCE_36C05A4C48C38D73 , RUST_9C19FB0BD9B02398 , REFERENCE_9C19FB0BD9B02398 , RUST_F0549EC103ABC066 , REFERENCE_F0549EC103ABC066 , RUST_FB6C2A890D57537E , REFERENCE_FB6C2A890D57537E , RUST_43AFAF50D5B7EDBF , REFERENCE_43AFAF50D5B7EDBF , RUST_615AC7681BD2FA62 , REFERENCE_615AC7681BD2FA62 , RUST_FFD8DC56A550D612 , REFERENCE_FFD8DC56A550D612 , RUST_9DF6FD16D67BD974 , REFERENCE_9DF6FD16D67BD974 , RUST_8B41CFD59C7969E7 , REFERENCE_8B41CFD59C7969E7 , RUST_EFB6D5A1718A75E4 , REFERENCE_EFB6D5A1718A75E4 , RUST_0163328CF5D5A40A , REFERENCE_0163328CF5D5A40A , RUST_A0F53FE1127D9BB5 , REFERENCE_A0F53FE1127D9BB5 , RUST_503CB674761EC9FB , REFERENCE_503CB674761EC9FB , RUST_024D4E046224FD44 , REFERENCE_024D4E046224FD44 , RUST_674ED4E5ECEE67E4 , REFERENCE_674ED4E5ECEE67E4 , RUST_7D2775FEE50F8EBF , REFERENCE_7D2775FEE50F8EBF , RUST_8B48732DD3B5AE5F , REFERENCE_8B48732DD3B5AE5F , RUST_8CDC8F6A3267BF4A , REFERENCE_8CDC8F6A3267BF4A , RUST_E435EAE84AC690D6 , REFERENCE_E435EAE84AC690D6 , RUST_BD22182381786F56 , REFERENCE_BD22182381786F56 , RUST_9663AB6B3B7D6300 , REFERENCE_9663AB6B3B7D6300] , } , } ,);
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
