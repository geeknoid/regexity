//! Count workloads for related dotnet expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_dotnet_repeat_unicode_anchored_000";
regexity::regex!(Native0, "(([0-9]+)x([0-9]+)[^0-9]*)$", dialect = DotNet);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "(([0-9]+)x([0-9]+)[^0-9]*)$", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(
    Native1,
    "(?<SDKSIMPLENAME>^[^,]*),\\s*Version=(?<SDKVERSION>.*)",
    dialect = DotNet
);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(
    Rust1,
    "(?<SDKSIMPLENAME>^[^,]*),\\s*Version=(?<SDKVERSION>.*)",
    dialect = Rust
);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(
    Native2,
    "(?<PLATFORMIDENTITY>^[^,]*),\\s*Version=(?<PLATFORMVERSION>.*)",
    dialect = DotNet
);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(
    Rust2,
    "(?<PLATFORMIDENTITY>^[^,]*),\\s*Version=(?<PLATFORMVERSION>.*)",
    dialect = Rust
);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(Native3, "(?<name>.*)Property$", dialect = DotNet);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Rust3, "(?<name>.*)Property$", dialect = Rust);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(
    Native4,
    "^(\\d{1,2}\\s+\\w{3})\\s+(\\d{1,2}\\:\\d{1,2}.*)$",
    dialect = DotNet
);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(
    Rust4,
    "^(\\d{1,2}\\s+\\w{3})\\s+(\\d{1,2}\\:\\d{1,2}.*)$",
    dialect = Rust
);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(Native5, "^(.*\\s.*?)(\\\\*)$", dialect = DotNet);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Rust5, "^(.*\\s.*?)(\\\\*)$", dialect = Rust);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(
    Native6,
    "^(?<type>R|S|M|E|L|C|I|G)__(?<value>.*)$",
    dialect = DotNet
);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(
    Rust6,
    "^(?<type>R|S|M|E|L|C|I|G)__(?<value>.*)$",
    dialect = Rust
);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(
    Native7,
    "^(?<title>.+?)[-_. ]+?[\\(\\[]?(?<year>\\d{4})[\\]\\)]?",
    dialect = DotNet
);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(
    Rust7,
    "^(?<title>.+?)[-_. ]+?[\\(\\[]?(?<year>\\d{4})[\\]\\)]?",
    dialect = Rust
);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(Native8, "^(.+?)/(.+)$", dialect = DotNet);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Rust8, "^(.+?)/(.+)$", dialect = Rust);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(
    Native9,
    "^(?<name>[a-zA-Z]+)(?<number>\\d*)$",
    dialect = DotNet
);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Rust9, "^(?<name>[a-zA-Z]+)(?<number>\\d*)$", dialect = Rust);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(Native10, "^([0-9]+)x([0-9]+)(.*)$", dialect = DotNet);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Rust10, "^([0-9]+)x([0-9]+)(.*)$", dialect = Rust);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(
    Native11,
    "^([0-9]+)x([0-9]+)[^0-9]+([0-9]+)[.]?$",
    dialect = DotNet
);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(
    Rust11,
    "^([0-9]+)x([0-9]+)[^0-9]+([0-9]+)[.]?$",
    dialect = Rust
);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(
    Native12,
    "^([0-9A-F]+);\\s([0-9A-F]+);\\s([ocn])",
    dialect = DotNet
);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(
    Rust12,
    "^([0-9A-F]+);\\s([0-9A-F]+);\\s([ocn])",
    dialect = Rust
);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(Native13, "^(?<number>\\d+)", dialect = DotNet);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(Rust13, "^(?<number>\\d+)", dialect = Rust);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(Native14, "^(\\S+)\\s+(\\S.*)", dialect = DotNet);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(Rust14, "^(\\S+)\\s+(\\S.*)", dialect = Rust);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(Native15, "^(\\S+)\\s*$", dialect = DotNet);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Rust15, "^(\\S+)\\s*$", dialect = Rust);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(
    Native16,
    "^(?<siteName>[^\\(]+)/(?<slotName>[^\\)]+)$",
    dialect = DotNet
);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(
    Rust16,
    "^(?<siteName>[^\\(]+)/(?<slotName>[^\\)]+)$",
    dialect = Rust
);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(
    Native17,
    "^(?<entity>.+)``(?<typars>\\d+)$",
    dialect = DotNet
);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(Rust17, "^(?<entity>.+)``(?<typars>\\d+)$", dialect = Rust);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(Native18, "^(\\d+) - (\\d+)x(\\d+)$", dialect = DotNet);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(Rust18, "^(\\d+) - (\\d+)x(\\d+)$", dialect = Rust);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(Native19, "^(.+) \\((\\d+)\\)$", dialect = DotNet);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(Rust19, "^(.+) \\((\\d+)\\)$", dialect = Rust);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(
    Native20,
    "^([.\\d]+)_([^_]*)_([a-fA-F\\d]{16})$",
    dialect = DotNet
);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(
    Rust20,
    "^([.\\d]+)_([^_]*)_([a-fA-F\\d]{16})$",
    dialect = Rust
);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(Native21, "^([^:]+)://([^/]*)/(.*)$", dialect = DotNet);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(Rust21, "^([^:]+)://([^/]*)/(.*)$", dialect = Rust);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(Native22, "^(\\S+):", dialect = DotNet);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(Rust22, "^(\\S+):", dialect = Rust);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(
    Native23,
    "^(?<startCode>[0-9A-F]{4})\\.\\.(?<endCode>[0-9A-F]{4}); (?<blockName>.+)$",
    dialect = DotNet
);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(
    Rust23,
    "^(?<startCode>[0-9A-F]{4})\\.\\.(?<endCode>[0-9A-F]{4}); (?<blockName>.+)$",
    dialect = Rust
);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(
    Native24,
    "^(?<code>.*?)\r?\n\r?\n(?<remarks>.*)$",
    dialect = DotNet
);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(
    Rust24,
    "^(?<code>.*?)\r?\n\r?\n(?<remarks>.*)$",
    dialect = Rust
);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(
    Native25,
    "^(?<name>.*?).(?<version>d.*).nupkg$",
    dialect = DotNet
);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(
    Rust25,
    "^(?<name>.*?).(?<version>d.*).nupkg$",
    dialect = Rust
);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(Native26, "^(.*?)\\.\\d.*\\.nupkg$", dialect = DotNet);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(Rust26, "^(.*?)\\.\\d.*\\.nupkg$", dialect = Rust);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(
    Native27,
    "^(?<PROPERTYNAME>[^=]*)\\s*=\\s*(?<PROPERTYVALUE>.*)$",
    dialect = DotNet
);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(
    Rust27,
    "^(?<PROPERTYNAME>[^=]*)\\s*=\\s*(?<PROPERTYVALUE>.*)$",
    dialect = Rust
);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(Native28, "^(.*)\\[(.*)\\](.*)$", dialect = DotNet);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(Rust28, "^(.*)\\[(.*)\\](.*)$", dialect = Rust);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(Native29, "^(.*)%%(.*)%%", dialect = DotNet);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(Rust29, "^(.*)%%(.*)%%", dialect = Rust);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(Native30, "^(\\s*)&gt;", dialect = DotNet);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(Rust30, "^(\\s*)&gt;", dialect = Rust);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(Native31, "^[a-zA-Z_][\\w]*", dialect = DotNet);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(Rust31, "^[a-zA-Z_][\\w]*", dialect = Rust);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 582usize,
        id: "7cd86f21a5b269dc",
        pattern: "(([0-9]+)x([0-9]+)[^0-9]*)$",
        engine: ".NET Regex",
        url: "https://github.com/Jackett/Jackett/blob/6fe4926bc50d78b2f09ec4c1b2d6436f82cb65a9/src/Jackett.Common/Indexers/Definitions/DivxTotal.cs",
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
        index: 1311usize,
        id: "6766162d2852b55e",
        pattern: "(?<SDKSIMPLENAME>^[^,]*),\\s*Version=(?<SDKVERSION>.*)",
        engine: ".NET Regex",
        url: "https://github.com/dotnet/msbuild/blob/b75ae9ed59e4e35f38950070c886d20019fe7afd/src/Tasks/ResolveSDKReference.cs",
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
        index: 1310usize,
        id: "7c7a91a7e2a69155",
        pattern: "(?<PLATFORMIDENTITY>^[^,]*),\\s*Version=(?<PLATFORMVERSION>.*)",
        engine: ".NET Regex",
        url: "https://github.com/dotnet/msbuild/blob/b75ae9ed59e4e35f38950070c886d20019fe7afd/src/Tasks/FindInvalidProjectReferences.cs",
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
        index: 1346usize,
        id: "54be0ce5d8dfee89",
        pattern: "(?<name>.*)Property$",
        engine: ".NET Regex",
        url: "https://github.com/AvaloniaUI/Avalonia/blob/27667c71d0cf90b38bb185f11173788a614d9dd3/src/tools/Avalonia.Analyzers.CSharp/AvaloniaPropertyAnalyzer.CompileAnalyzer.cs",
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
        index: 10001usize,
        id: "fd125c06f89acadc",
        pattern: "^(\\d{1,2}\\s+\\w{3})\\s+(\\d{1,2}\\:\\d{1,2}.*)$",
        engine: ".NET Regex",
        url: "https://github.com/Jackett/Jackett/blob/6fe4926bc50d78b2f09ec4c1b2d6436f82cb65a9/src/Jackett.Common/Utils/DateTimeUtil.cs",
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
        index: 8903usize,
        id: "d36b0318c3209105",
        pattern: "^(.*\\s.*?)(\\\\*)$",
        engine: ".NET Regex",
        url: "https://github.com/NuGet/NuGet.Client/blob/baf40afdc54efdcf4a0541dc6bbedc91ad52d5eb/src/NuGet.Clients/NuGet.CommandLine/MsBuildUtility.cs",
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
        index: 9452usize,
        id: "817cdeb90f8a69d2",
        pattern: "^(?<type>R|S|M|E|L|C|I|G)__(?<value>.*)$",
        engine: ".NET Regex",
        url: "https://github.com/Radarr/Radarr/blob/94ef97b1f1187aeeca20d658a747620df8980238/src/NzbDrone.Core/Datastore/Migration/150_fix_format_tags_double_underscore.cs",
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
        index: 9439usize,
        id: "384ad8c434d5fadd",
        pattern: "^(?<title>.+?)[-_. ]+?[\\(\\[]?(?<year>\\d{4})[\\]\\)]?",
        engine: ".NET Regex",
        url: "https://github.com/Sonarr/Sonarr/blob/022f69e14bc333588bc775b9cab98f5e8f12df0c/src/NzbDrone.Core/Parser/Parser.cs",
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
        index: 8934usize,
        id: "eedcad96777969e5",
        pattern: "^(.+?)/(.+)$",
        engine: ".NET Regex",
        url: "https://github.com/MudBlazor/MudBlazor/blob/e311c3edf9110b2c5391c1b68f25af1952b5b119/src/MudBlazor/Components/Icon/MudIcon.razor.cs",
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
        index: 9362usize,
        id: "24e97b6647442206",
        pattern: "^(?<name>[a-zA-Z]+)(?<number>\\d*)$",
        engine: ".NET Regex",
        url: "https://github.com/fsprojects/Paket/blob/21b88e5be90334b8cce3d364ca74965147fa6aff/src/Paket.Bootstrapper/SemVer.cs",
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
        index: 9668usize,
        id: "fd17a1cd80e6b7f8",
        pattern: "^([0-9]+)x([0-9]+)(.*)$",
        engine: ".NET Regex",
        url: "https://github.com/Jackett/Jackett/blob/6fe4926bc50d78b2f09ec4c1b2d6436f82cb65a9/src/Jackett.Common/Indexers/Definitions/DonTorrent.cs",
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
        index: 9669usize,
        id: "d7fd56621879b5fb",
        pattern: "^([0-9]+)x([0-9]+)[^0-9]+([0-9]+)[.]?$",
        engine: ".NET Regex",
        url: "https://github.com/Jackett/Jackett/blob/6fe4926bc50d78b2f09ec4c1b2d6436f82cb65a9/src/Jackett.Common/Indexers/Definitions/DonTorrent.cs",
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
        index: 9652usize,
        id: "dc6c8a0caac9d14e",
        pattern: "^([0-9A-F]+);\\s([0-9A-F]+);\\s([ocn])",
        engine: ".NET Regex",
        url: "https://github.com/AvaloniaUI/Avalonia/blob/27667c71d0cf90b38bb185f11173788a614d9dd3/src/tools/Avalonia.UnicodeTrieGenerator/UnicodeDataGenerator.cs",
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
        index: 9364usize,
        id: "3485463bab5f7649",
        pattern: "^(?<number>\\d+)",
        engine: ".NET Regex",
        url: "https://github.com/microsoft/kiota/blob/02a60a87c7c9742bdf2be9fb39f71d37f0b0a464/src/Kiota.Builder/Extensions/StringExtensions.cs",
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
        index: 9928usize,
        id: "139371d16ad0d144",
        pattern: "^(\\S+)\\s+(\\S.*)",
        engine: ".NET Regex",
        url: "https://github.com/fsprojects/Paket/blob/21b88e5be90334b8cce3d364ca74965147fa6aff/src/Paket.Core/PaketConfigFiles/TemplateFile.fs",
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
        index: 9926usize,
        id: "489200db57ff69f9",
        pattern: "^(\\S+)\\s*$",
        engine: ".NET Regex",
        url: "https://github.com/fsprojects/Paket/blob/21b88e5be90334b8cce3d364ca74965147fa6aff/src/Paket.Core/PaketConfigFiles/TemplateFile.fs",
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
        index: 9384usize,
        id: "52cf10f4bbb8c02a",
        pattern: "^(?<siteName>[^\\(]+)/(?<slotName>[^\\)]+)$",
        engine: ".NET Regex",
        url: "https://github.com/Azure/azure-powershell/blob/5545850085d33463c88c22c10b10d92aa20a320a/src/Websites/Websites/Utilities/CmdletHelpers.cs",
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
        index: 9341usize,
        id: "e4daf9086054c44b",
        pattern: "^(?<entity>.+)``(?<typars>\\d+)$",
        engine: ".NET Regex",
        url: "https://github.com/dotnet/fsharp/blob/c251d06dc38db89fa6df30b0b17a233e0ffe403d/src/Compiler/Symbols/XmlDocSigParser.fs",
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
        index: 9951usize,
        id: "ff1cc53c17104960",
        pattern: "^(\\d+) - (\\d+)x(\\d+)$",
        engine: ".NET Regex",
        url: "https://github.com/jellyfin/jellyfin/blob/904699ba21be3479f6133f3903f87f8adfe81c53/Jellyfin.Server.Implementations/Trickplay/TrickplayManager.cs",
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
        index: 8907usize,
        id: "aece12476652b378",
        pattern: "^(.+) \\((\\d+)\\)$",
        engine: ".NET Regex",
        url: "https://github.com/ShareX/ShareX/blob/20048db1370f59cf26d6aa86fa7bee4ee8ec49aa/ShareX.HelpersLib/Helpers/FileHelpers.cs",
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
        index: 9646usize,
        id: "627499d1c8b89c41",
        pattern: "^([.\\d]+)_([^_]*)_([a-fA-F\\d]{16})$",
        engine: ".NET Regex",
        url: "https://github.com/dotnet/msbuild/blob/b75ae9ed59e4e35f38950070c886d20019fe7afd/src/Tasks/NativeMethods.cs",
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
        index: 9788usize,
        id: "49856fbe9907c719",
        pattern: "^([^:]+)://([^/]*)/(.*)$",
        engine: ".NET Regex",
        url: "https://github.com/mono/mono/blob/0f53e9e151d92944cacab3e24ac359410c606df6/mcs/class/RabbitMQ.Client/src/client/api/PublicationAddress.cs",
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
        index: 9923usize,
        id: "edc65db7d4edd3a4",
        pattern: "^(\\S+):",
        engine: ".NET Regex",
        url: "https://github.com/duplicati/duplicati/blob/19b7cbe239ab1e054d6701b63d6da318bc4f9c36/Duplicati/UnitTest/DiskImage/Helpers/LinuxDiskImageHelper.cs",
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
        index: 9385usize,
        id: "90813fa3b04590c8",
        pattern: "^(?<startCode>[0-9A-F]{4})\\.\\.(?<endCode>[0-9A-F]{4}); (?<blockName>.+)$",
        engine: ".NET Regex",
        url: "https://github.com/dotnet/runtime/blob/cd254340926a9de135f596224d5d4daff12c2395/src/libraries/System.Text.RegularExpressions/tools/GenRegexNamedBlocks/Program.cs",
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
        index: 9339usize,
        id: "84c793032434d89c",
        pattern: "^(?<code>.*?)\r?\n\r?\n(?<remarks>.*)$",
        engine: ".NET Regex",
        url: "https://github.com/PowerShell/PowerShell/blob/5e7d60bac8b5cfe798e92188882a774d19cf1642/src/System.Management.Automation/help/HelpCommentsParser.cs",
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
        index: 9356usize,
        id: "71307e879e29db30",
        pattern: "^(?<name>.*?).(?<version>d.*).nupkg$",
        engine: ".NET Regex",
        url: "https://github.com/fsprojects/Paket/blob/21b88e5be90334b8cce3d364ca74965147fa6aff/src/Paket.Core/Dependencies/NuGetCache.fs",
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
        index: 8892usize,
        id: "6ef8fb3f815f2114",
        pattern: "^(.*?)\\.\\d.*\\.nupkg$",
        engine: ".NET Regex",
        url: "https://github.com/dotnet/roslyn/blob/db9d3ac1849fe38e93508992e76309063da6ed4c/src/Tools/BuildBoss/SharedUtil.cs",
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
        index: 9334usize,
        id: "e2d499ec1e78f97f",
        pattern: "^(?<PROPERTYNAME>[^=]*)\\s*=\\s*(?<PROPERTYVALUE>.*)$",
        engine: ".NET Regex",
        url: "https://github.com/dotnet/msbuild/blob/b75ae9ed59e4e35f38950070c886d20019fe7afd/src/Build/Construction/Solution/SolutionFile.cs",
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
        index: 8866usize,
        id: "c89008ab459bfb34",
        pattern: "^(.*)\\[(.*)\\](.*)$",
        engine: ".NET Regex",
        url: "https://github.com/dotnet/roslyn/blob/db9d3ac1849fe38e93508992e76309063da6ed4c/src/EditorFeatures/Core/QuickInfo/OnTheFlyDocsView.xaml.cs",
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
        index: 8842usize,
        id: "34a79378b77cb085",
        pattern: "^(.*)%%(.*)%%",
        engine: ".NET Regex",
        url: "https://github.com/dotnet/runtime/blob/cd254340926a9de135f596224d5d4daff12c2395/src/coreclr/ilasm/GrammarExtractor/Program.cs",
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
        index: 10028usize,
        id: "1f1f518f5e6b76ad",
        pattern: "^(\\s*)&gt;",
        engine: ".NET Regex",
        url: "https://github.com/dotnet/docfx/blob/99467658e2303a46aa238e330e8172c341d586de/src/Docfx.Dotnet/Parsers/XmlComment.cs",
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
        index: 11605usize,
        id: "2b060f31e3addaa9",
        pattern: "^[a-zA-Z_][\\w]*",
        engine: ".NET Regex",
        url: "https://github.com/microsoft/kiota/blob/02a60a87c7c9742bdf2be9fb39f71d37f0b0a464/src/kiota/KiotaHost.cs",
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
    fn setup_native_7cd86f21a5b269dc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_7CD86F21A5B269DC,
        GROUP_NAME,
        "count_dotnet_0_9_x_0_7cd86f21a5b269dc"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_7cd86f21a5b269dc)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_7cd86f21a5b269dc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_7cd86f21a5b269dc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_7cd86f21a5b269dc)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_7cd86f21a5b269dc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_7cd86f21a5b269dc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_7cd86f21a5b269dc)]
    #[bench::zero_run(args = (7usize), setup = setup_native_7cd86f21a5b269dc)]
    #[bench::space_run(args = (8usize), setup = setup_native_7cd86f21a5b269dc)]
    #[bench::newline_run(args = (9usize), setup = setup_native_7cd86f21a5b269dc)]
    #[bench::alternating(args = (10usize), setup = setup_native_7cd86f21a5b269dc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_7cd86f21a5b269dc)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_7cd86f21a5b269dc)]
    fn native_7cd86f21a5b269dc(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_7cd86f21a5b269dc"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7cd86f21a5b269dc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7CD86F21A5B269DC,
        GROUP_NAME,
        "count_rust_0_9_x_0_7cd86f21a5b269dc"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7cd86f21a5b269dc)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7cd86f21a5b269dc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7cd86f21a5b269dc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7cd86f21a5b269dc)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7cd86f21a5b269dc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7cd86f21a5b269dc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7cd86f21a5b269dc)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7cd86f21a5b269dc)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7cd86f21a5b269dc)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7cd86f21a5b269dc)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7cd86f21a5b269dc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7cd86f21a5b269dc)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7cd86f21a5b269dc)]
    fn rust_7cd86f21a5b269dc(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7cd86f21a5b269dc"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7cd86f21a5b269dc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7CD86F21A5B269DC,
        GROUP_NAME,
        "count_rust_0_9_x_0_7cd86f21a5b269dc"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7cd86f21a5b269dc)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7cd86f21a5b269dc)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7cd86f21a5b269dc)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7cd86f21a5b269dc)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7cd86f21a5b269dc)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7cd86f21a5b269dc)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7cd86f21a5b269dc)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7cd86f21a5b269dc)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7cd86f21a5b269dc)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7cd86f21a5b269dc)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7cd86f21a5b269dc)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7cd86f21a5b269dc)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7cd86f21a5b269dc)]
    fn reference_7cd86f21a5b269dc(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7cd86f21a5b269dc"
        );
        std::hint::black_box(result)
    }
    fn setup_native_6766162d2852b55e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_6766162D2852B55E,
        GROUP_NAME,
        "count_dotnet_sdksimplename_s_version_sdkv_6766162d2852b55e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_6766162d2852b55e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_6766162d2852b55e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_6766162d2852b55e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_6766162d2852b55e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_6766162d2852b55e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_6766162d2852b55e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_6766162d2852b55e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_6766162d2852b55e)]
    #[bench::space_run(args = (8usize), setup = setup_native_6766162d2852b55e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_6766162d2852b55e)]
    #[bench::alternating(args = (10usize), setup = setup_native_6766162d2852b55e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_6766162d2852b55e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_6766162d2852b55e)]
    fn native_6766162d2852b55e(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_6766162d2852b55e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6766162d2852b55e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6766162D2852B55E,
        GROUP_NAME,
        "count_rust_sdksimplename_s_version_sdkv_6766162d2852b55e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6766162d2852b55e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6766162d2852b55e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6766162d2852b55e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6766162d2852b55e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6766162d2852b55e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6766162d2852b55e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6766162d2852b55e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6766162d2852b55e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6766162d2852b55e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6766162d2852b55e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6766162d2852b55e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6766162d2852b55e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6766162d2852b55e)]
    fn rust_6766162d2852b55e(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6766162d2852b55e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6766162d2852b55e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6766162D2852B55E,
        GROUP_NAME,
        "count_rust_sdksimplename_s_version_sdkv_6766162d2852b55e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6766162d2852b55e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6766162d2852b55e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6766162d2852b55e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6766162d2852b55e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6766162d2852b55e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6766162d2852b55e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6766162d2852b55e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6766162d2852b55e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6766162d2852b55e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6766162d2852b55e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6766162d2852b55e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6766162d2852b55e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6766162d2852b55e)]
    fn reference_6766162d2852b55e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6766162d2852b55e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_7c7a91a7e2a69155(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_7C7A91A7E2A69155,
        GROUP_NAME,
        "count_dotnet_platformidentity_s_version_p_7c7a91a7e2a69155"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_7c7a91a7e2a69155)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_7c7a91a7e2a69155)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_7c7a91a7e2a69155)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_7c7a91a7e2a69155)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_7c7a91a7e2a69155)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_7c7a91a7e2a69155)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_7c7a91a7e2a69155)]
    #[bench::zero_run(args = (7usize), setup = setup_native_7c7a91a7e2a69155)]
    #[bench::space_run(args = (8usize), setup = setup_native_7c7a91a7e2a69155)]
    #[bench::newline_run(args = (9usize), setup = setup_native_7c7a91a7e2a69155)]
    #[bench::alternating(args = (10usize), setup = setup_native_7c7a91a7e2a69155)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_7c7a91a7e2a69155)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_7c7a91a7e2a69155)]
    fn native_7c7a91a7e2a69155(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_7c7a91a7e2a69155"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7c7a91a7e2a69155(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7C7A91A7E2A69155,
        GROUP_NAME,
        "count_rust_platformidentity_s_version_p_7c7a91a7e2a69155"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7c7a91a7e2a69155)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7c7a91a7e2a69155)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7c7a91a7e2a69155)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7c7a91a7e2a69155)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7c7a91a7e2a69155)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7c7a91a7e2a69155)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7c7a91a7e2a69155)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7c7a91a7e2a69155)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7c7a91a7e2a69155)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7c7a91a7e2a69155)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7c7a91a7e2a69155)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7c7a91a7e2a69155)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7c7a91a7e2a69155)]
    fn rust_7c7a91a7e2a69155(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7c7a91a7e2a69155"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7c7a91a7e2a69155(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7C7A91A7E2A69155,
        GROUP_NAME,
        "count_rust_platformidentity_s_version_p_7c7a91a7e2a69155"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7c7a91a7e2a69155)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7c7a91a7e2a69155)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7c7a91a7e2a69155)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7c7a91a7e2a69155)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7c7a91a7e2a69155)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7c7a91a7e2a69155)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7c7a91a7e2a69155)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7c7a91a7e2a69155)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7c7a91a7e2a69155)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7c7a91a7e2a69155)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7c7a91a7e2a69155)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7c7a91a7e2a69155)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7c7a91a7e2a69155)]
    fn reference_7c7a91a7e2a69155(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7c7a91a7e2a69155"
        );
        std::hint::black_box(result)
    }
    fn setup_native_54be0ce5d8dfee89(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_54BE0CE5D8DFEE89,
        GROUP_NAME,
        "count_dotnet_name_property_54be0ce5d8dfee89"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_54be0ce5d8dfee89)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_54be0ce5d8dfee89)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_54be0ce5d8dfee89)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_54be0ce5d8dfee89)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_54be0ce5d8dfee89)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_54be0ce5d8dfee89)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_54be0ce5d8dfee89)]
    #[bench::zero_run(args = (7usize), setup = setup_native_54be0ce5d8dfee89)]
    #[bench::space_run(args = (8usize), setup = setup_native_54be0ce5d8dfee89)]
    #[bench::newline_run(args = (9usize), setup = setup_native_54be0ce5d8dfee89)]
    #[bench::alternating(args = (10usize), setup = setup_native_54be0ce5d8dfee89)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_54be0ce5d8dfee89)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_54be0ce5d8dfee89)]
    fn native_54be0ce5d8dfee89(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_54be0ce5d8dfee89"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_54be0ce5d8dfee89(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_54BE0CE5D8DFEE89,
        GROUP_NAME,
        "count_rust_name_property_54be0ce5d8dfee89"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_54be0ce5d8dfee89)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_54be0ce5d8dfee89)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_54be0ce5d8dfee89)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_54be0ce5d8dfee89)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_54be0ce5d8dfee89)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_54be0ce5d8dfee89)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_54be0ce5d8dfee89)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_54be0ce5d8dfee89)]
    #[bench::space_run(args = (8usize), setup = setup_rust_54be0ce5d8dfee89)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_54be0ce5d8dfee89)]
    #[bench::alternating(args = (10usize), setup = setup_rust_54be0ce5d8dfee89)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_54be0ce5d8dfee89)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_54be0ce5d8dfee89)]
    fn rust_54be0ce5d8dfee89(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_54be0ce5d8dfee89"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_54be0ce5d8dfee89(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_54BE0CE5D8DFEE89,
        GROUP_NAME,
        "count_rust_name_property_54be0ce5d8dfee89"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_54be0ce5d8dfee89)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_54be0ce5d8dfee89)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_54be0ce5d8dfee89)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_54be0ce5d8dfee89)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_54be0ce5d8dfee89)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_54be0ce5d8dfee89)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_54be0ce5d8dfee89)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_54be0ce5d8dfee89)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_54be0ce5d8dfee89)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_54be0ce5d8dfee89)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_54be0ce5d8dfee89)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_54be0ce5d8dfee89)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_54be0ce5d8dfee89)]
    fn reference_54be0ce5d8dfee89(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_54be0ce5d8dfee89"
        );
        std::hint::black_box(result)
    }
    fn setup_native_fd125c06f89acadc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_FD125C06F89ACADC,
        GROUP_NAME,
        "count_dotnet_d_1_2_s_fd125c06f89acadc"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_fd125c06f89acadc)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_fd125c06f89acadc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_fd125c06f89acadc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_fd125c06f89acadc)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_fd125c06f89acadc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_fd125c06f89acadc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_fd125c06f89acadc)]
    #[bench::zero_run(args = (7usize), setup = setup_native_fd125c06f89acadc)]
    #[bench::space_run(args = (8usize), setup = setup_native_fd125c06f89acadc)]
    #[bench::newline_run(args = (9usize), setup = setup_native_fd125c06f89acadc)]
    #[bench::alternating(args = (10usize), setup = setup_native_fd125c06f89acadc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_fd125c06f89acadc)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_fd125c06f89acadc)]
    fn native_fd125c06f89acadc(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_fd125c06f89acadc"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_fd125c06f89acadc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_FD125C06F89ACADC,
        GROUP_NAME,
        "count_rust_d_1_2_s_fd125c06f89acadc"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_fd125c06f89acadc)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_fd125c06f89acadc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_fd125c06f89acadc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_fd125c06f89acadc)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_fd125c06f89acadc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_fd125c06f89acadc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_fd125c06f89acadc)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_fd125c06f89acadc)]
    #[bench::space_run(args = (8usize), setup = setup_rust_fd125c06f89acadc)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_fd125c06f89acadc)]
    #[bench::alternating(args = (10usize), setup = setup_rust_fd125c06f89acadc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_fd125c06f89acadc)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_fd125c06f89acadc)]
    fn rust_fd125c06f89acadc(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_fd125c06f89acadc"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_fd125c06f89acadc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FD125C06F89ACADC,
        GROUP_NAME,
        "count_rust_d_1_2_s_fd125c06f89acadc"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_fd125c06f89acadc)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_fd125c06f89acadc)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_fd125c06f89acadc)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_fd125c06f89acadc)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_fd125c06f89acadc)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_fd125c06f89acadc)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_fd125c06f89acadc)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_fd125c06f89acadc)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_fd125c06f89acadc)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_fd125c06f89acadc)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_fd125c06f89acadc)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_fd125c06f89acadc)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_fd125c06f89acadc)]
    fn reference_fd125c06f89acadc(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_fd125c06f89acadc"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d36b0318c3209105(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_D36B0318C3209105, GROUP_NAME, "count_dotnet_s_d36b0318c3209105")]
    #[bench::empty(args = (0usize), setup = setup_native_d36b0318c3209105)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d36b0318c3209105)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d36b0318c3209105)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d36b0318c3209105)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d36b0318c3209105)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d36b0318c3209105)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d36b0318c3209105)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d36b0318c3209105)]
    #[bench::space_run(args = (8usize), setup = setup_native_d36b0318c3209105)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d36b0318c3209105)]
    #[bench::alternating(args = (10usize), setup = setup_native_d36b0318c3209105)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d36b0318c3209105)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d36b0318c3209105)]
    fn native_d36b0318c3209105(input: support::Input) -> usize {
        let result = native_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d36b0318c3209105"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d36b0318c3209105(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_D36B0318C3209105, GROUP_NAME, "count_rust_s_d36b0318c3209105")]
    #[bench::empty(args = (0usize), setup = setup_rust_d36b0318c3209105)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d36b0318c3209105)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d36b0318c3209105)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d36b0318c3209105)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d36b0318c3209105)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d36b0318c3209105)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d36b0318c3209105)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d36b0318c3209105)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d36b0318c3209105)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d36b0318c3209105)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d36b0318c3209105)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d36b0318c3209105)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d36b0318c3209105)]
    fn rust_d36b0318c3209105(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d36b0318c3209105"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d36b0318c3209105(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D36B0318C3209105,
        GROUP_NAME,
        "count_rust_s_d36b0318c3209105"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d36b0318c3209105)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d36b0318c3209105)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d36b0318c3209105)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d36b0318c3209105)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d36b0318c3209105)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d36b0318c3209105)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d36b0318c3209105)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d36b0318c3209105)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d36b0318c3209105)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d36b0318c3209105)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d36b0318c3209105)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d36b0318c3209105)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d36b0318c3209105)]
    fn reference_d36b0318c3209105(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d36b0318c3209105"
        );
        std::hint::black_box(result)
    }
    fn setup_native_817cdeb90f8a69d2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_817CDEB90F8A69D2,
        GROUP_NAME,
        "count_dotnet_type_r_s_m_817cdeb90f8a69d2"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_817cdeb90f8a69d2)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_817cdeb90f8a69d2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_817cdeb90f8a69d2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_817cdeb90f8a69d2)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_817cdeb90f8a69d2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_817cdeb90f8a69d2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_817cdeb90f8a69d2)]
    #[bench::zero_run(args = (7usize), setup = setup_native_817cdeb90f8a69d2)]
    #[bench::space_run(args = (8usize), setup = setup_native_817cdeb90f8a69d2)]
    #[bench::newline_run(args = (9usize), setup = setup_native_817cdeb90f8a69d2)]
    #[bench::alternating(args = (10usize), setup = setup_native_817cdeb90f8a69d2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_817cdeb90f8a69d2)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_817cdeb90f8a69d2)]
    fn native_817cdeb90f8a69d2(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_817cdeb90f8a69d2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_817cdeb90f8a69d2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_817CDEB90F8A69D2,
        GROUP_NAME,
        "count_rust_type_r_s_m_817cdeb90f8a69d2"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_817cdeb90f8a69d2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_817cdeb90f8a69d2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_817cdeb90f8a69d2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_817cdeb90f8a69d2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_817cdeb90f8a69d2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_817cdeb90f8a69d2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_817cdeb90f8a69d2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_817cdeb90f8a69d2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_817cdeb90f8a69d2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_817cdeb90f8a69d2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_817cdeb90f8a69d2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_817cdeb90f8a69d2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_817cdeb90f8a69d2)]
    fn rust_817cdeb90f8a69d2(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_817cdeb90f8a69d2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_817cdeb90f8a69d2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_817CDEB90F8A69D2,
        GROUP_NAME,
        "count_rust_type_r_s_m_817cdeb90f8a69d2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_817cdeb90f8a69d2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_817cdeb90f8a69d2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_817cdeb90f8a69d2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_817cdeb90f8a69d2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_817cdeb90f8a69d2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_817cdeb90f8a69d2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_817cdeb90f8a69d2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_817cdeb90f8a69d2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_817cdeb90f8a69d2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_817cdeb90f8a69d2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_817cdeb90f8a69d2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_817cdeb90f8a69d2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_817cdeb90f8a69d2)]
    fn reference_817cdeb90f8a69d2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_817cdeb90f8a69d2"
        );
        std::hint::black_box(result)
    }
    fn setup_native_384ad8c434d5fadd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_384AD8C434D5FADD,
        GROUP_NAME,
        "count_dotnet_title_year_d_4_384ad8c434d5fadd"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_384ad8c434d5fadd)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_384ad8c434d5fadd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_384ad8c434d5fadd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_384ad8c434d5fadd)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_384ad8c434d5fadd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_384ad8c434d5fadd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_384ad8c434d5fadd)]
    #[bench::zero_run(args = (7usize), setup = setup_native_384ad8c434d5fadd)]
    #[bench::space_run(args = (8usize), setup = setup_native_384ad8c434d5fadd)]
    #[bench::newline_run(args = (9usize), setup = setup_native_384ad8c434d5fadd)]
    #[bench::alternating(args = (10usize), setup = setup_native_384ad8c434d5fadd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_384ad8c434d5fadd)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_384ad8c434d5fadd)]
    fn native_384ad8c434d5fadd(input: support::Input) -> usize {
        let result = native_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_384ad8c434d5fadd"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_384ad8c434d5fadd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_384AD8C434D5FADD,
        GROUP_NAME,
        "count_rust_title_year_d_4_384ad8c434d5fadd"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_384ad8c434d5fadd)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_384ad8c434d5fadd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_384ad8c434d5fadd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_384ad8c434d5fadd)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_384ad8c434d5fadd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_384ad8c434d5fadd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_384ad8c434d5fadd)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_384ad8c434d5fadd)]
    #[bench::space_run(args = (8usize), setup = setup_rust_384ad8c434d5fadd)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_384ad8c434d5fadd)]
    #[bench::alternating(args = (10usize), setup = setup_rust_384ad8c434d5fadd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_384ad8c434d5fadd)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_384ad8c434d5fadd)]
    fn rust_384ad8c434d5fadd(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_384ad8c434d5fadd"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_384ad8c434d5fadd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_384AD8C434D5FADD,
        GROUP_NAME,
        "count_rust_title_year_d_4_384ad8c434d5fadd"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_384ad8c434d5fadd)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_384ad8c434d5fadd)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_384ad8c434d5fadd)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_384ad8c434d5fadd)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_384ad8c434d5fadd)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_384ad8c434d5fadd)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_384ad8c434d5fadd)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_384ad8c434d5fadd)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_384ad8c434d5fadd)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_384ad8c434d5fadd)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_384ad8c434d5fadd)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_384ad8c434d5fadd)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_384ad8c434d5fadd)]
    fn reference_384ad8c434d5fadd(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_384ad8c434d5fadd"
        );
        std::hint::black_box(result)
    }
    fn setup_native_eedcad96777969e5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_EEDCAD96777969E5,
        GROUP_NAME,
        "count_dotnet_pattern_eedcad96777969e5"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_eedcad96777969e5)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_eedcad96777969e5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_eedcad96777969e5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_eedcad96777969e5)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_eedcad96777969e5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_eedcad96777969e5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_eedcad96777969e5)]
    #[bench::zero_run(args = (7usize), setup = setup_native_eedcad96777969e5)]
    #[bench::space_run(args = (8usize), setup = setup_native_eedcad96777969e5)]
    #[bench::newline_run(args = (9usize), setup = setup_native_eedcad96777969e5)]
    #[bench::alternating(args = (10usize), setup = setup_native_eedcad96777969e5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_eedcad96777969e5)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_eedcad96777969e5)]
    fn native_eedcad96777969e5(input: support::Input) -> usize {
        let result = native_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_eedcad96777969e5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_eedcad96777969e5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_EEDCAD96777969E5,
        GROUP_NAME,
        "count_rust_pattern_eedcad96777969e5"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_eedcad96777969e5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_eedcad96777969e5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_eedcad96777969e5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_eedcad96777969e5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_eedcad96777969e5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_eedcad96777969e5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_eedcad96777969e5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_eedcad96777969e5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_eedcad96777969e5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_eedcad96777969e5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_eedcad96777969e5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_eedcad96777969e5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_eedcad96777969e5)]
    fn rust_eedcad96777969e5(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_eedcad96777969e5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_eedcad96777969e5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_EEDCAD96777969E5,
        GROUP_NAME,
        "count_rust_pattern_eedcad96777969e5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_eedcad96777969e5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_eedcad96777969e5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_eedcad96777969e5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_eedcad96777969e5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_eedcad96777969e5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_eedcad96777969e5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_eedcad96777969e5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_eedcad96777969e5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_eedcad96777969e5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_eedcad96777969e5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_eedcad96777969e5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_eedcad96777969e5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_eedcad96777969e5)]
    fn reference_eedcad96777969e5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_eedcad96777969e5"
        );
        std::hint::black_box(result)
    }
    fn setup_native_24e97b6647442206(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_24E97B6647442206,
        GROUP_NAME,
        "count_dotnet_name_a_za_z_24e97b6647442206"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_24e97b6647442206)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_24e97b6647442206)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_24e97b6647442206)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_24e97b6647442206)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_24e97b6647442206)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_24e97b6647442206)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_24e97b6647442206)]
    #[bench::zero_run(args = (7usize), setup = setup_native_24e97b6647442206)]
    #[bench::space_run(args = (8usize), setup = setup_native_24e97b6647442206)]
    #[bench::newline_run(args = (9usize), setup = setup_native_24e97b6647442206)]
    #[bench::alternating(args = (10usize), setup = setup_native_24e97b6647442206)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_24e97b6647442206)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_24e97b6647442206)]
    fn native_24e97b6647442206(input: support::Input) -> usize {
        let result = native_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_24e97b6647442206"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_24e97b6647442206(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_24E97B6647442206,
        GROUP_NAME,
        "count_rust_name_a_za_z_24e97b6647442206"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_24e97b6647442206)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_24e97b6647442206)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_24e97b6647442206)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_24e97b6647442206)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_24e97b6647442206)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_24e97b6647442206)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_24e97b6647442206)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_24e97b6647442206)]
    #[bench::space_run(args = (8usize), setup = setup_rust_24e97b6647442206)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_24e97b6647442206)]
    #[bench::alternating(args = (10usize), setup = setup_rust_24e97b6647442206)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_24e97b6647442206)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_24e97b6647442206)]
    fn rust_24e97b6647442206(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_24e97b6647442206"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_24e97b6647442206(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_24E97B6647442206,
        GROUP_NAME,
        "count_rust_name_a_za_z_24e97b6647442206"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_24e97b6647442206)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_24e97b6647442206)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_24e97b6647442206)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_24e97b6647442206)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_24e97b6647442206)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_24e97b6647442206)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_24e97b6647442206)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_24e97b6647442206)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_24e97b6647442206)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_24e97b6647442206)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_24e97b6647442206)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_24e97b6647442206)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_24e97b6647442206)]
    fn reference_24e97b6647442206(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_24e97b6647442206"
        );
        std::hint::black_box(result)
    }
    fn setup_native_fd17a1cd80e6b7f8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_FD17A1CD80E6B7F8,
        GROUP_NAME,
        "count_dotnet_0_9_x_0_fd17a1cd80e6b7f8"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_fd17a1cd80e6b7f8)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_fd17a1cd80e6b7f8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_fd17a1cd80e6b7f8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_fd17a1cd80e6b7f8)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_fd17a1cd80e6b7f8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_fd17a1cd80e6b7f8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_fd17a1cd80e6b7f8)]
    #[bench::zero_run(args = (7usize), setup = setup_native_fd17a1cd80e6b7f8)]
    #[bench::space_run(args = (8usize), setup = setup_native_fd17a1cd80e6b7f8)]
    #[bench::newline_run(args = (9usize), setup = setup_native_fd17a1cd80e6b7f8)]
    #[bench::alternating(args = (10usize), setup = setup_native_fd17a1cd80e6b7f8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_fd17a1cd80e6b7f8)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_fd17a1cd80e6b7f8)]
    fn native_fd17a1cd80e6b7f8(input: support::Input) -> usize {
        let result = native_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_fd17a1cd80e6b7f8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_fd17a1cd80e6b7f8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_FD17A1CD80E6B7F8,
        GROUP_NAME,
        "count_rust_0_9_x_0_fd17a1cd80e6b7f8"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_fd17a1cd80e6b7f8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_fd17a1cd80e6b7f8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_fd17a1cd80e6b7f8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_fd17a1cd80e6b7f8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_fd17a1cd80e6b7f8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_fd17a1cd80e6b7f8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_fd17a1cd80e6b7f8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_fd17a1cd80e6b7f8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_fd17a1cd80e6b7f8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_fd17a1cd80e6b7f8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_fd17a1cd80e6b7f8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_fd17a1cd80e6b7f8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_fd17a1cd80e6b7f8)]
    fn rust_fd17a1cd80e6b7f8(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_fd17a1cd80e6b7f8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_fd17a1cd80e6b7f8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FD17A1CD80E6B7F8,
        GROUP_NAME,
        "count_rust_0_9_x_0_fd17a1cd80e6b7f8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_fd17a1cd80e6b7f8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_fd17a1cd80e6b7f8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_fd17a1cd80e6b7f8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_fd17a1cd80e6b7f8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_fd17a1cd80e6b7f8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_fd17a1cd80e6b7f8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_fd17a1cd80e6b7f8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_fd17a1cd80e6b7f8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_fd17a1cd80e6b7f8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_fd17a1cd80e6b7f8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_fd17a1cd80e6b7f8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_fd17a1cd80e6b7f8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_fd17a1cd80e6b7f8)]
    fn reference_fd17a1cd80e6b7f8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_fd17a1cd80e6b7f8"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d7fd56621879b5fb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D7FD56621879B5FB,
        GROUP_NAME,
        "count_dotnet_0_9_x_0_d7fd56621879b5fb"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d7fd56621879b5fb)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d7fd56621879b5fb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d7fd56621879b5fb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d7fd56621879b5fb)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d7fd56621879b5fb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d7fd56621879b5fb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d7fd56621879b5fb)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d7fd56621879b5fb)]
    #[bench::space_run(args = (8usize), setup = setup_native_d7fd56621879b5fb)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d7fd56621879b5fb)]
    #[bench::alternating(args = (10usize), setup = setup_native_d7fd56621879b5fb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d7fd56621879b5fb)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d7fd56621879b5fb)]
    fn native_d7fd56621879b5fb(input: support::Input) -> usize {
        let result = native_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d7fd56621879b5fb"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d7fd56621879b5fb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D7FD56621879B5FB,
        GROUP_NAME,
        "count_rust_0_9_x_0_d7fd56621879b5fb"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d7fd56621879b5fb)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d7fd56621879b5fb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d7fd56621879b5fb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d7fd56621879b5fb)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d7fd56621879b5fb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d7fd56621879b5fb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d7fd56621879b5fb)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d7fd56621879b5fb)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d7fd56621879b5fb)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d7fd56621879b5fb)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d7fd56621879b5fb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d7fd56621879b5fb)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d7fd56621879b5fb)]
    fn rust_d7fd56621879b5fb(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d7fd56621879b5fb"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d7fd56621879b5fb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D7FD56621879B5FB,
        GROUP_NAME,
        "count_rust_0_9_x_0_d7fd56621879b5fb"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d7fd56621879b5fb)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d7fd56621879b5fb)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d7fd56621879b5fb)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d7fd56621879b5fb)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d7fd56621879b5fb)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d7fd56621879b5fb)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d7fd56621879b5fb)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d7fd56621879b5fb)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d7fd56621879b5fb)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d7fd56621879b5fb)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d7fd56621879b5fb)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d7fd56621879b5fb)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d7fd56621879b5fb)]
    fn reference_d7fd56621879b5fb(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d7fd56621879b5fb"
        );
        std::hint::black_box(result)
    }
    fn setup_native_dc6c8a0caac9d14e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_DC6C8A0CAAC9D14E,
        GROUP_NAME,
        "count_dotnet_0_9a_f_s_dc6c8a0caac9d14e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_dc6c8a0caac9d14e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_dc6c8a0caac9d14e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_dc6c8a0caac9d14e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_dc6c8a0caac9d14e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_dc6c8a0caac9d14e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_dc6c8a0caac9d14e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_dc6c8a0caac9d14e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_dc6c8a0caac9d14e)]
    #[bench::space_run(args = (8usize), setup = setup_native_dc6c8a0caac9d14e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_dc6c8a0caac9d14e)]
    #[bench::alternating(args = (10usize), setup = setup_native_dc6c8a0caac9d14e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_dc6c8a0caac9d14e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_dc6c8a0caac9d14e)]
    fn native_dc6c8a0caac9d14e(input: support::Input) -> usize {
        let result = native_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_dc6c8a0caac9d14e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_dc6c8a0caac9d14e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_DC6C8A0CAAC9D14E,
        GROUP_NAME,
        "count_rust_0_9a_f_s_dc6c8a0caac9d14e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_dc6c8a0caac9d14e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_dc6c8a0caac9d14e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_dc6c8a0caac9d14e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_dc6c8a0caac9d14e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_dc6c8a0caac9d14e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_dc6c8a0caac9d14e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_dc6c8a0caac9d14e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_dc6c8a0caac9d14e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_dc6c8a0caac9d14e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_dc6c8a0caac9d14e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_dc6c8a0caac9d14e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_dc6c8a0caac9d14e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_dc6c8a0caac9d14e)]
    fn rust_dc6c8a0caac9d14e(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_dc6c8a0caac9d14e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_dc6c8a0caac9d14e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DC6C8A0CAAC9D14E,
        GROUP_NAME,
        "count_rust_0_9a_f_s_dc6c8a0caac9d14e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_dc6c8a0caac9d14e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_dc6c8a0caac9d14e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_dc6c8a0caac9d14e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_dc6c8a0caac9d14e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_dc6c8a0caac9d14e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_dc6c8a0caac9d14e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_dc6c8a0caac9d14e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_dc6c8a0caac9d14e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_dc6c8a0caac9d14e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_dc6c8a0caac9d14e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_dc6c8a0caac9d14e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_dc6c8a0caac9d14e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_dc6c8a0caac9d14e)]
    fn reference_dc6c8a0caac9d14e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_dc6c8a0caac9d14e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_3485463bab5f7649(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_3485463BAB5F7649,
        GROUP_NAME,
        "count_dotnet_number_d_3485463bab5f7649"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_3485463bab5f7649)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_3485463bab5f7649)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_3485463bab5f7649)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_3485463bab5f7649)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_3485463bab5f7649)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_3485463bab5f7649)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_3485463bab5f7649)]
    #[bench::zero_run(args = (7usize), setup = setup_native_3485463bab5f7649)]
    #[bench::space_run(args = (8usize), setup = setup_native_3485463bab5f7649)]
    #[bench::newline_run(args = (9usize), setup = setup_native_3485463bab5f7649)]
    #[bench::alternating(args = (10usize), setup = setup_native_3485463bab5f7649)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_3485463bab5f7649)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_3485463bab5f7649)]
    fn native_3485463bab5f7649(input: support::Input) -> usize {
        let result = native_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_3485463bab5f7649"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3485463bab5f7649(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3485463BAB5F7649,
        GROUP_NAME,
        "count_rust_number_d_3485463bab5f7649"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3485463bab5f7649)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3485463bab5f7649)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3485463bab5f7649)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3485463bab5f7649)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3485463bab5f7649)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3485463bab5f7649)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3485463bab5f7649)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3485463bab5f7649)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3485463bab5f7649)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3485463bab5f7649)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3485463bab5f7649)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3485463bab5f7649)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3485463bab5f7649)]
    fn rust_3485463bab5f7649(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3485463bab5f7649"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3485463bab5f7649(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3485463BAB5F7649,
        GROUP_NAME,
        "count_rust_number_d_3485463bab5f7649"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3485463bab5f7649)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3485463bab5f7649)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3485463bab5f7649)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3485463bab5f7649)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3485463bab5f7649)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3485463bab5f7649)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3485463bab5f7649)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3485463bab5f7649)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3485463bab5f7649)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3485463bab5f7649)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3485463bab5f7649)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3485463bab5f7649)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3485463bab5f7649)]
    fn reference_3485463bab5f7649(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3485463bab5f7649"
        );
        std::hint::black_box(result)
    }
    fn setup_native_139371d16ad0d144(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_139371D16AD0D144,
        GROUP_NAME,
        "count_dotnet_s_s_s_139371d16ad0d144"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_139371d16ad0d144)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_139371d16ad0d144)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_139371d16ad0d144)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_139371d16ad0d144)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_139371d16ad0d144)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_139371d16ad0d144)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_139371d16ad0d144)]
    #[bench::zero_run(args = (7usize), setup = setup_native_139371d16ad0d144)]
    #[bench::space_run(args = (8usize), setup = setup_native_139371d16ad0d144)]
    #[bench::newline_run(args = (9usize), setup = setup_native_139371d16ad0d144)]
    #[bench::alternating(args = (10usize), setup = setup_native_139371d16ad0d144)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_139371d16ad0d144)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_139371d16ad0d144)]
    fn native_139371d16ad0d144(input: support::Input) -> usize {
        let result = native_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_139371d16ad0d144"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_139371d16ad0d144(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_139371D16AD0D144, GROUP_NAME, "count_rust_s_s_s_139371d16ad0d144")]
    #[bench::empty(args = (0usize), setup = setup_rust_139371d16ad0d144)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_139371d16ad0d144)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_139371d16ad0d144)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_139371d16ad0d144)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_139371d16ad0d144)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_139371d16ad0d144)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_139371d16ad0d144)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_139371d16ad0d144)]
    #[bench::space_run(args = (8usize), setup = setup_rust_139371d16ad0d144)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_139371d16ad0d144)]
    #[bench::alternating(args = (10usize), setup = setup_rust_139371d16ad0d144)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_139371d16ad0d144)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_139371d16ad0d144)]
    fn rust_139371d16ad0d144(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_139371d16ad0d144"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_139371d16ad0d144(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_139371D16AD0D144,
        GROUP_NAME,
        "count_rust_s_s_s_139371d16ad0d144"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_139371d16ad0d144)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_139371d16ad0d144)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_139371d16ad0d144)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_139371d16ad0d144)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_139371d16ad0d144)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_139371d16ad0d144)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_139371d16ad0d144)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_139371d16ad0d144)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_139371d16ad0d144)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_139371d16ad0d144)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_139371d16ad0d144)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_139371d16ad0d144)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_139371d16ad0d144)]
    fn reference_139371d16ad0d144(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_139371d16ad0d144"
        );
        std::hint::black_box(result)
    }
    fn setup_native_489200db57ff69f9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_489200DB57FF69F9,
        GROUP_NAME,
        "count_dotnet_s_s_489200db57ff69f9"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_489200db57ff69f9)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_489200db57ff69f9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_489200db57ff69f9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_489200db57ff69f9)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_489200db57ff69f9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_489200db57ff69f9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_489200db57ff69f9)]
    #[bench::zero_run(args = (7usize), setup = setup_native_489200db57ff69f9)]
    #[bench::space_run(args = (8usize), setup = setup_native_489200db57ff69f9)]
    #[bench::newline_run(args = (9usize), setup = setup_native_489200db57ff69f9)]
    #[bench::alternating(args = (10usize), setup = setup_native_489200db57ff69f9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_489200db57ff69f9)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_489200db57ff69f9)]
    fn native_489200db57ff69f9(input: support::Input) -> usize {
        let result = native_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_489200db57ff69f9"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_489200db57ff69f9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_489200DB57FF69F9, GROUP_NAME, "count_rust_s_s_489200db57ff69f9")]
    #[bench::empty(args = (0usize), setup = setup_rust_489200db57ff69f9)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_489200db57ff69f9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_489200db57ff69f9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_489200db57ff69f9)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_489200db57ff69f9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_489200db57ff69f9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_489200db57ff69f9)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_489200db57ff69f9)]
    #[bench::space_run(args = (8usize), setup = setup_rust_489200db57ff69f9)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_489200db57ff69f9)]
    #[bench::alternating(args = (10usize), setup = setup_rust_489200db57ff69f9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_489200db57ff69f9)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_489200db57ff69f9)]
    fn rust_489200db57ff69f9(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_489200db57ff69f9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_489200db57ff69f9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_489200DB57FF69F9,
        GROUP_NAME,
        "count_rust_s_s_489200db57ff69f9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_489200db57ff69f9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_489200db57ff69f9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_489200db57ff69f9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_489200db57ff69f9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_489200db57ff69f9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_489200db57ff69f9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_489200db57ff69f9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_489200db57ff69f9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_489200db57ff69f9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_489200db57ff69f9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_489200db57ff69f9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_489200db57ff69f9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_489200db57ff69f9)]
    fn reference_489200db57ff69f9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_489200db57ff69f9"
        );
        std::hint::black_box(result)
    }
    fn setup_native_52cf10f4bbb8c02a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_52CF10F4BBB8C02A,
        GROUP_NAME,
        "count_dotnet_sitename_slotname_52cf10f4bbb8c02a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_52cf10f4bbb8c02a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_52cf10f4bbb8c02a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_52cf10f4bbb8c02a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_52cf10f4bbb8c02a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_52cf10f4bbb8c02a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_52cf10f4bbb8c02a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_52cf10f4bbb8c02a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_52cf10f4bbb8c02a)]
    #[bench::space_run(args = (8usize), setup = setup_native_52cf10f4bbb8c02a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_52cf10f4bbb8c02a)]
    #[bench::alternating(args = (10usize), setup = setup_native_52cf10f4bbb8c02a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_52cf10f4bbb8c02a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_52cf10f4bbb8c02a)]
    fn native_52cf10f4bbb8c02a(input: support::Input) -> usize {
        let result = native_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_52cf10f4bbb8c02a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_52cf10f4bbb8c02a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_52CF10F4BBB8C02A,
        GROUP_NAME,
        "count_rust_sitename_slotname_52cf10f4bbb8c02a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_52cf10f4bbb8c02a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_52cf10f4bbb8c02a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_52cf10f4bbb8c02a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_52cf10f4bbb8c02a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_52cf10f4bbb8c02a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_52cf10f4bbb8c02a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_52cf10f4bbb8c02a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_52cf10f4bbb8c02a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_52cf10f4bbb8c02a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_52cf10f4bbb8c02a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_52cf10f4bbb8c02a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_52cf10f4bbb8c02a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_52cf10f4bbb8c02a)]
    fn rust_52cf10f4bbb8c02a(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_52cf10f4bbb8c02a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_52cf10f4bbb8c02a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_52CF10F4BBB8C02A,
        GROUP_NAME,
        "count_rust_sitename_slotname_52cf10f4bbb8c02a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_52cf10f4bbb8c02a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_52cf10f4bbb8c02a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_52cf10f4bbb8c02a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_52cf10f4bbb8c02a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_52cf10f4bbb8c02a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_52cf10f4bbb8c02a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_52cf10f4bbb8c02a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_52cf10f4bbb8c02a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_52cf10f4bbb8c02a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_52cf10f4bbb8c02a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_52cf10f4bbb8c02a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_52cf10f4bbb8c02a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_52cf10f4bbb8c02a)]
    fn reference_52cf10f4bbb8c02a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_52cf10f4bbb8c02a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e4daf9086054c44b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E4DAF9086054C44B,
        GROUP_NAME,
        "count_dotnet_entity_typars_d_e4daf9086054c44b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e4daf9086054c44b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e4daf9086054c44b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e4daf9086054c44b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e4daf9086054c44b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e4daf9086054c44b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e4daf9086054c44b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e4daf9086054c44b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e4daf9086054c44b)]
    #[bench::space_run(args = (8usize), setup = setup_native_e4daf9086054c44b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e4daf9086054c44b)]
    #[bench::alternating(args = (10usize), setup = setup_native_e4daf9086054c44b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e4daf9086054c44b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e4daf9086054c44b)]
    fn native_e4daf9086054c44b(input: support::Input) -> usize {
        let result = native_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e4daf9086054c44b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e4daf9086054c44b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E4DAF9086054C44B,
        GROUP_NAME,
        "count_rust_entity_typars_d_e4daf9086054c44b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e4daf9086054c44b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e4daf9086054c44b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e4daf9086054c44b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e4daf9086054c44b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e4daf9086054c44b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e4daf9086054c44b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e4daf9086054c44b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e4daf9086054c44b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e4daf9086054c44b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e4daf9086054c44b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e4daf9086054c44b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e4daf9086054c44b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e4daf9086054c44b)]
    fn rust_e4daf9086054c44b(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e4daf9086054c44b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e4daf9086054c44b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E4DAF9086054C44B,
        GROUP_NAME,
        "count_rust_entity_typars_d_e4daf9086054c44b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e4daf9086054c44b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e4daf9086054c44b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e4daf9086054c44b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e4daf9086054c44b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e4daf9086054c44b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e4daf9086054c44b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e4daf9086054c44b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e4daf9086054c44b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e4daf9086054c44b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e4daf9086054c44b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e4daf9086054c44b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e4daf9086054c44b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e4daf9086054c44b)]
    fn reference_e4daf9086054c44b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e4daf9086054c44b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ff1cc53c17104960(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_FF1CC53C17104960,
        GROUP_NAME,
        "count_dotnet_d_d_x_d_ff1cc53c17104960"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ff1cc53c17104960)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ff1cc53c17104960)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ff1cc53c17104960)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ff1cc53c17104960)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ff1cc53c17104960)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ff1cc53c17104960)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ff1cc53c17104960)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ff1cc53c17104960)]
    #[bench::space_run(args = (8usize), setup = setup_native_ff1cc53c17104960)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ff1cc53c17104960)]
    #[bench::alternating(args = (10usize), setup = setup_native_ff1cc53c17104960)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ff1cc53c17104960)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ff1cc53c17104960)]
    fn native_ff1cc53c17104960(input: support::Input) -> usize {
        let result = native_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ff1cc53c17104960"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ff1cc53c17104960(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_FF1CC53C17104960,
        GROUP_NAME,
        "count_rust_d_d_x_d_ff1cc53c17104960"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ff1cc53c17104960)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ff1cc53c17104960)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ff1cc53c17104960)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ff1cc53c17104960)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ff1cc53c17104960)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ff1cc53c17104960)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ff1cc53c17104960)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ff1cc53c17104960)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ff1cc53c17104960)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ff1cc53c17104960)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ff1cc53c17104960)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ff1cc53c17104960)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ff1cc53c17104960)]
    fn rust_ff1cc53c17104960(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ff1cc53c17104960"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ff1cc53c17104960(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FF1CC53C17104960,
        GROUP_NAME,
        "count_rust_d_d_x_d_ff1cc53c17104960"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ff1cc53c17104960)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ff1cc53c17104960)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ff1cc53c17104960)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ff1cc53c17104960)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ff1cc53c17104960)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ff1cc53c17104960)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ff1cc53c17104960)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ff1cc53c17104960)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ff1cc53c17104960)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ff1cc53c17104960)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ff1cc53c17104960)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ff1cc53c17104960)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ff1cc53c17104960)]
    fn reference_ff1cc53c17104960(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ff1cc53c17104960"
        );
        std::hint::black_box(result)
    }
    fn setup_native_aece12476652b378(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_AECE12476652B378, GROUP_NAME, "count_dotnet_d_aece12476652b378")]
    #[bench::empty(args = (0usize), setup = setup_native_aece12476652b378)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_aece12476652b378)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_aece12476652b378)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_aece12476652b378)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_aece12476652b378)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_aece12476652b378)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_aece12476652b378)]
    #[bench::zero_run(args = (7usize), setup = setup_native_aece12476652b378)]
    #[bench::space_run(args = (8usize), setup = setup_native_aece12476652b378)]
    #[bench::newline_run(args = (9usize), setup = setup_native_aece12476652b378)]
    #[bench::alternating(args = (10usize), setup = setup_native_aece12476652b378)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_aece12476652b378)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_aece12476652b378)]
    fn native_aece12476652b378(input: support::Input) -> usize {
        let result = native_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_aece12476652b378"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_aece12476652b378(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_AECE12476652B378, GROUP_NAME, "count_rust_d_aece12476652b378")]
    #[bench::empty(args = (0usize), setup = setup_rust_aece12476652b378)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_aece12476652b378)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_aece12476652b378)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_aece12476652b378)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_aece12476652b378)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_aece12476652b378)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_aece12476652b378)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_aece12476652b378)]
    #[bench::space_run(args = (8usize), setup = setup_rust_aece12476652b378)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_aece12476652b378)]
    #[bench::alternating(args = (10usize), setup = setup_rust_aece12476652b378)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_aece12476652b378)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_aece12476652b378)]
    fn rust_aece12476652b378(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_aece12476652b378"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_aece12476652b378(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_AECE12476652B378,
        GROUP_NAME,
        "count_rust_d_aece12476652b378"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_aece12476652b378)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_aece12476652b378)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_aece12476652b378)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_aece12476652b378)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_aece12476652b378)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_aece12476652b378)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_aece12476652b378)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_aece12476652b378)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_aece12476652b378)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_aece12476652b378)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_aece12476652b378)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_aece12476652b378)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_aece12476652b378)]
    fn reference_aece12476652b378(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_aece12476652b378"
        );
        std::hint::black_box(result)
    }
    fn setup_native_627499d1c8b89c41(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_627499D1C8B89C41,
        GROUP_NAME,
        "count_dotnet_d_a_fa_f_627499d1c8b89c41"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_627499d1c8b89c41)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_627499d1c8b89c41)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_627499d1c8b89c41)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_627499d1c8b89c41)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_627499d1c8b89c41)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_627499d1c8b89c41)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_627499d1c8b89c41)]
    #[bench::zero_run(args = (7usize), setup = setup_native_627499d1c8b89c41)]
    #[bench::space_run(args = (8usize), setup = setup_native_627499d1c8b89c41)]
    #[bench::newline_run(args = (9usize), setup = setup_native_627499d1c8b89c41)]
    #[bench::alternating(args = (10usize), setup = setup_native_627499d1c8b89c41)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_627499d1c8b89c41)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_627499d1c8b89c41)]
    fn native_627499d1c8b89c41(input: support::Input) -> usize {
        let result = native_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_627499d1c8b89c41"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_627499d1c8b89c41(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_627499D1C8B89C41,
        GROUP_NAME,
        "count_rust_d_a_fa_f_627499d1c8b89c41"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_627499d1c8b89c41)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_627499d1c8b89c41)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_627499d1c8b89c41)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_627499d1c8b89c41)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_627499d1c8b89c41)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_627499d1c8b89c41)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_627499d1c8b89c41)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_627499d1c8b89c41)]
    #[bench::space_run(args = (8usize), setup = setup_rust_627499d1c8b89c41)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_627499d1c8b89c41)]
    #[bench::alternating(args = (10usize), setup = setup_rust_627499d1c8b89c41)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_627499d1c8b89c41)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_627499d1c8b89c41)]
    fn rust_627499d1c8b89c41(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_627499d1c8b89c41"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_627499d1c8b89c41(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_627499D1C8B89C41,
        GROUP_NAME,
        "count_rust_d_a_fa_f_627499d1c8b89c41"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_627499d1c8b89c41)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_627499d1c8b89c41)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_627499d1c8b89c41)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_627499d1c8b89c41)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_627499d1c8b89c41)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_627499d1c8b89c41)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_627499d1c8b89c41)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_627499d1c8b89c41)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_627499d1c8b89c41)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_627499d1c8b89c41)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_627499d1c8b89c41)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_627499d1c8b89c41)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_627499d1c8b89c41)]
    fn reference_627499d1c8b89c41(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_627499d1c8b89c41"
        );
        std::hint::black_box(result)
    }
    fn setup_native_49856fbe9907c719(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_49856FBE9907C719,
        GROUP_NAME,
        "count_dotnet_pattern_49856fbe9907c719"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_49856fbe9907c719)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_49856fbe9907c719)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_49856fbe9907c719)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_49856fbe9907c719)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_49856fbe9907c719)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_49856fbe9907c719)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_49856fbe9907c719)]
    #[bench::zero_run(args = (7usize), setup = setup_native_49856fbe9907c719)]
    #[bench::space_run(args = (8usize), setup = setup_native_49856fbe9907c719)]
    #[bench::newline_run(args = (9usize), setup = setup_native_49856fbe9907c719)]
    #[bench::alternating(args = (10usize), setup = setup_native_49856fbe9907c719)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_49856fbe9907c719)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_49856fbe9907c719)]
    fn native_49856fbe9907c719(input: support::Input) -> usize {
        let result = native_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_49856fbe9907c719"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_49856fbe9907c719(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_49856FBE9907C719,
        GROUP_NAME,
        "count_rust_pattern_49856fbe9907c719"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_49856fbe9907c719)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_49856fbe9907c719)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_49856fbe9907c719)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_49856fbe9907c719)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_49856fbe9907c719)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_49856fbe9907c719)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_49856fbe9907c719)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_49856fbe9907c719)]
    #[bench::space_run(args = (8usize), setup = setup_rust_49856fbe9907c719)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_49856fbe9907c719)]
    #[bench::alternating(args = (10usize), setup = setup_rust_49856fbe9907c719)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_49856fbe9907c719)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_49856fbe9907c719)]
    fn rust_49856fbe9907c719(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_49856fbe9907c719"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_49856fbe9907c719(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_49856FBE9907C719,
        GROUP_NAME,
        "count_rust_pattern_49856fbe9907c719"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_49856fbe9907c719)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_49856fbe9907c719)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_49856fbe9907c719)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_49856fbe9907c719)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_49856fbe9907c719)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_49856fbe9907c719)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_49856fbe9907c719)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_49856fbe9907c719)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_49856fbe9907c719)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_49856fbe9907c719)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_49856fbe9907c719)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_49856fbe9907c719)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_49856fbe9907c719)]
    fn reference_49856fbe9907c719(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_49856fbe9907c719"
        );
        std::hint::black_box(result)
    }
    fn setup_native_edc65db7d4edd3a4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_EDC65DB7D4EDD3A4, GROUP_NAME, "count_dotnet_s_edc65db7d4edd3a4")]
    #[bench::empty(args = (0usize), setup = setup_native_edc65db7d4edd3a4)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_edc65db7d4edd3a4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_edc65db7d4edd3a4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_edc65db7d4edd3a4)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_edc65db7d4edd3a4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_edc65db7d4edd3a4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_edc65db7d4edd3a4)]
    #[bench::zero_run(args = (7usize), setup = setup_native_edc65db7d4edd3a4)]
    #[bench::space_run(args = (8usize), setup = setup_native_edc65db7d4edd3a4)]
    #[bench::newline_run(args = (9usize), setup = setup_native_edc65db7d4edd3a4)]
    #[bench::alternating(args = (10usize), setup = setup_native_edc65db7d4edd3a4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_edc65db7d4edd3a4)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_edc65db7d4edd3a4)]
    fn native_edc65db7d4edd3a4(input: support::Input) -> usize {
        let result = native_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_edc65db7d4edd3a4"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_edc65db7d4edd3a4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_EDC65DB7D4EDD3A4, GROUP_NAME, "count_rust_s_edc65db7d4edd3a4")]
    #[bench::empty(args = (0usize), setup = setup_rust_edc65db7d4edd3a4)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_edc65db7d4edd3a4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_edc65db7d4edd3a4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_edc65db7d4edd3a4)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_edc65db7d4edd3a4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_edc65db7d4edd3a4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_edc65db7d4edd3a4)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_edc65db7d4edd3a4)]
    #[bench::space_run(args = (8usize), setup = setup_rust_edc65db7d4edd3a4)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_edc65db7d4edd3a4)]
    #[bench::alternating(args = (10usize), setup = setup_rust_edc65db7d4edd3a4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_edc65db7d4edd3a4)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_edc65db7d4edd3a4)]
    fn rust_edc65db7d4edd3a4(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_edc65db7d4edd3a4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_edc65db7d4edd3a4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_EDC65DB7D4EDD3A4,
        GROUP_NAME,
        "count_rust_s_edc65db7d4edd3a4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_edc65db7d4edd3a4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_edc65db7d4edd3a4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_edc65db7d4edd3a4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_edc65db7d4edd3a4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_edc65db7d4edd3a4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_edc65db7d4edd3a4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_edc65db7d4edd3a4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_edc65db7d4edd3a4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_edc65db7d4edd3a4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_edc65db7d4edd3a4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_edc65db7d4edd3a4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_edc65db7d4edd3a4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_edc65db7d4edd3a4)]
    fn reference_edc65db7d4edd3a4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_edc65db7d4edd3a4"
        );
        std::hint::black_box(result)
    }
    fn setup_native_90813fa3b04590c8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_90813FA3B04590C8,
        GROUP_NAME,
        "count_dotnet_startcode_0_9a_f_90813fa3b04590c8"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_90813fa3b04590c8)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_90813fa3b04590c8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_90813fa3b04590c8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_90813fa3b04590c8)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_90813fa3b04590c8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_90813fa3b04590c8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_90813fa3b04590c8)]
    #[bench::zero_run(args = (7usize), setup = setup_native_90813fa3b04590c8)]
    #[bench::space_run(args = (8usize), setup = setup_native_90813fa3b04590c8)]
    #[bench::newline_run(args = (9usize), setup = setup_native_90813fa3b04590c8)]
    #[bench::alternating(args = (10usize), setup = setup_native_90813fa3b04590c8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_90813fa3b04590c8)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_90813fa3b04590c8)]
    fn native_90813fa3b04590c8(input: support::Input) -> usize {
        let result = native_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_90813fa3b04590c8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_90813fa3b04590c8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_90813FA3B04590C8,
        GROUP_NAME,
        "count_rust_startcode_0_9a_f_90813fa3b04590c8"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_90813fa3b04590c8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_90813fa3b04590c8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_90813fa3b04590c8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_90813fa3b04590c8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_90813fa3b04590c8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_90813fa3b04590c8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_90813fa3b04590c8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_90813fa3b04590c8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_90813fa3b04590c8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_90813fa3b04590c8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_90813fa3b04590c8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_90813fa3b04590c8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_90813fa3b04590c8)]
    fn rust_90813fa3b04590c8(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_90813fa3b04590c8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_90813fa3b04590c8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_90813FA3B04590C8,
        GROUP_NAME,
        "count_rust_startcode_0_9a_f_90813fa3b04590c8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_90813fa3b04590c8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_90813fa3b04590c8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_90813fa3b04590c8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_90813fa3b04590c8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_90813fa3b04590c8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_90813fa3b04590c8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_90813fa3b04590c8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_90813fa3b04590c8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_90813fa3b04590c8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_90813fa3b04590c8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_90813fa3b04590c8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_90813fa3b04590c8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_90813fa3b04590c8)]
    fn reference_90813fa3b04590c8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_90813fa3b04590c8"
        );
        std::hint::black_box(result)
    }
    fn setup_native_84c793032434d89c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_84C793032434D89C,
        GROUP_NAME,
        "count_dotnet_code_remarks_84c793032434d89c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_84c793032434d89c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_84c793032434d89c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_84c793032434d89c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_84c793032434d89c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_84c793032434d89c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_84c793032434d89c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_84c793032434d89c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_84c793032434d89c)]
    #[bench::space_run(args = (8usize), setup = setup_native_84c793032434d89c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_84c793032434d89c)]
    #[bench::alternating(args = (10usize), setup = setup_native_84c793032434d89c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_84c793032434d89c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_84c793032434d89c)]
    fn native_84c793032434d89c(input: support::Input) -> usize {
        let result = native_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_84c793032434d89c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_84c793032434d89c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_84C793032434D89C,
        GROUP_NAME,
        "count_rust_code_remarks_84c793032434d89c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_84c793032434d89c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_84c793032434d89c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_84c793032434d89c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_84c793032434d89c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_84c793032434d89c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_84c793032434d89c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_84c793032434d89c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_84c793032434d89c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_84c793032434d89c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_84c793032434d89c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_84c793032434d89c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_84c793032434d89c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_84c793032434d89c)]
    fn rust_84c793032434d89c(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_84c793032434d89c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_84c793032434d89c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_84C793032434D89C,
        GROUP_NAME,
        "count_rust_code_remarks_84c793032434d89c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_84c793032434d89c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_84c793032434d89c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_84c793032434d89c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_84c793032434d89c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_84c793032434d89c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_84c793032434d89c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_84c793032434d89c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_84c793032434d89c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_84c793032434d89c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_84c793032434d89c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_84c793032434d89c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_84c793032434d89c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_84c793032434d89c)]
    fn reference_84c793032434d89c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_84c793032434d89c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_71307e879e29db30(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_71307E879E29DB30,
        GROUP_NAME,
        "count_dotnet_name_version_d_nupkg_71307e879e29db30"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_71307e879e29db30)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_71307e879e29db30)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_71307e879e29db30)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_71307e879e29db30)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_71307e879e29db30)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_71307e879e29db30)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_71307e879e29db30)]
    #[bench::zero_run(args = (7usize), setup = setup_native_71307e879e29db30)]
    #[bench::space_run(args = (8usize), setup = setup_native_71307e879e29db30)]
    #[bench::newline_run(args = (9usize), setup = setup_native_71307e879e29db30)]
    #[bench::alternating(args = (10usize), setup = setup_native_71307e879e29db30)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_71307e879e29db30)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_71307e879e29db30)]
    fn native_71307e879e29db30(input: support::Input) -> usize {
        let result = native_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_71307e879e29db30"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_71307e879e29db30(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_71307E879E29DB30,
        GROUP_NAME,
        "count_rust_name_version_d_nupkg_71307e879e29db30"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_71307e879e29db30)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_71307e879e29db30)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_71307e879e29db30)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_71307e879e29db30)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_71307e879e29db30)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_71307e879e29db30)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_71307e879e29db30)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_71307e879e29db30)]
    #[bench::space_run(args = (8usize), setup = setup_rust_71307e879e29db30)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_71307e879e29db30)]
    #[bench::alternating(args = (10usize), setup = setup_rust_71307e879e29db30)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_71307e879e29db30)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_71307e879e29db30)]
    fn rust_71307e879e29db30(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_71307e879e29db30"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_71307e879e29db30(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_71307E879E29DB30,
        GROUP_NAME,
        "count_rust_name_version_d_nupkg_71307e879e29db30"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_71307e879e29db30)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_71307e879e29db30)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_71307e879e29db30)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_71307e879e29db30)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_71307e879e29db30)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_71307e879e29db30)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_71307e879e29db30)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_71307e879e29db30)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_71307e879e29db30)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_71307e879e29db30)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_71307e879e29db30)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_71307e879e29db30)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_71307e879e29db30)]
    fn reference_71307e879e29db30(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_71307e879e29db30"
        );
        std::hint::black_box(result)
    }
    fn setup_native_6ef8fb3f815f2114(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_6EF8FB3F815F2114,
        GROUP_NAME,
        "count_dotnet_d_nupkg_6ef8fb3f815f2114"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_6ef8fb3f815f2114)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_6ef8fb3f815f2114)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_6ef8fb3f815f2114)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_6ef8fb3f815f2114)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_6ef8fb3f815f2114)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_6ef8fb3f815f2114)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_6ef8fb3f815f2114)]
    #[bench::zero_run(args = (7usize), setup = setup_native_6ef8fb3f815f2114)]
    #[bench::space_run(args = (8usize), setup = setup_native_6ef8fb3f815f2114)]
    #[bench::newline_run(args = (9usize), setup = setup_native_6ef8fb3f815f2114)]
    #[bench::alternating(args = (10usize), setup = setup_native_6ef8fb3f815f2114)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_6ef8fb3f815f2114)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_6ef8fb3f815f2114)]
    fn native_6ef8fb3f815f2114(input: support::Input) -> usize {
        let result = native_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_6ef8fb3f815f2114"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6ef8fb3f815f2114(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6EF8FB3F815F2114,
        GROUP_NAME,
        "count_rust_d_nupkg_6ef8fb3f815f2114"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6ef8fb3f815f2114)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6ef8fb3f815f2114)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6ef8fb3f815f2114)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6ef8fb3f815f2114)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6ef8fb3f815f2114)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6ef8fb3f815f2114)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6ef8fb3f815f2114)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6ef8fb3f815f2114)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6ef8fb3f815f2114)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6ef8fb3f815f2114)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6ef8fb3f815f2114)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6ef8fb3f815f2114)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6ef8fb3f815f2114)]
    fn rust_6ef8fb3f815f2114(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6ef8fb3f815f2114"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6ef8fb3f815f2114(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6EF8FB3F815F2114,
        GROUP_NAME,
        "count_rust_d_nupkg_6ef8fb3f815f2114"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6ef8fb3f815f2114)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6ef8fb3f815f2114)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6ef8fb3f815f2114)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6ef8fb3f815f2114)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6ef8fb3f815f2114)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6ef8fb3f815f2114)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6ef8fb3f815f2114)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6ef8fb3f815f2114)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6ef8fb3f815f2114)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6ef8fb3f815f2114)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6ef8fb3f815f2114)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6ef8fb3f815f2114)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6ef8fb3f815f2114)]
    fn reference_6ef8fb3f815f2114(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6ef8fb3f815f2114"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e2d499ec1e78f97f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E2D499EC1E78F97F,
        GROUP_NAME,
        "count_dotnet_propertyname_s_s_propertyval_e2d499ec1e78f97f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e2d499ec1e78f97f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e2d499ec1e78f97f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e2d499ec1e78f97f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e2d499ec1e78f97f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e2d499ec1e78f97f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e2d499ec1e78f97f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e2d499ec1e78f97f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e2d499ec1e78f97f)]
    #[bench::space_run(args = (8usize), setup = setup_native_e2d499ec1e78f97f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e2d499ec1e78f97f)]
    #[bench::alternating(args = (10usize), setup = setup_native_e2d499ec1e78f97f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e2d499ec1e78f97f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e2d499ec1e78f97f)]
    fn native_e2d499ec1e78f97f(input: support::Input) -> usize {
        let result = native_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e2d499ec1e78f97f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e2d499ec1e78f97f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E2D499EC1E78F97F,
        GROUP_NAME,
        "count_rust_propertyname_s_s_propertyval_e2d499ec1e78f97f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e2d499ec1e78f97f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e2d499ec1e78f97f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e2d499ec1e78f97f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e2d499ec1e78f97f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e2d499ec1e78f97f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e2d499ec1e78f97f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e2d499ec1e78f97f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e2d499ec1e78f97f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e2d499ec1e78f97f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e2d499ec1e78f97f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e2d499ec1e78f97f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e2d499ec1e78f97f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e2d499ec1e78f97f)]
    fn rust_e2d499ec1e78f97f(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e2d499ec1e78f97f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e2d499ec1e78f97f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E2D499EC1E78F97F,
        GROUP_NAME,
        "count_rust_propertyname_s_s_propertyval_e2d499ec1e78f97f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e2d499ec1e78f97f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e2d499ec1e78f97f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e2d499ec1e78f97f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e2d499ec1e78f97f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e2d499ec1e78f97f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e2d499ec1e78f97f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e2d499ec1e78f97f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e2d499ec1e78f97f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e2d499ec1e78f97f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e2d499ec1e78f97f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e2d499ec1e78f97f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e2d499ec1e78f97f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e2d499ec1e78f97f)]
    fn reference_e2d499ec1e78f97f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e2d499ec1e78f97f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c89008ab459bfb34(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_C89008AB459BFB34,
        GROUP_NAME,
        "count_dotnet_pattern_c89008ab459bfb34"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_c89008ab459bfb34)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c89008ab459bfb34)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c89008ab459bfb34)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c89008ab459bfb34)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c89008ab459bfb34)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c89008ab459bfb34)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c89008ab459bfb34)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c89008ab459bfb34)]
    #[bench::space_run(args = (8usize), setup = setup_native_c89008ab459bfb34)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c89008ab459bfb34)]
    #[bench::alternating(args = (10usize), setup = setup_native_c89008ab459bfb34)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c89008ab459bfb34)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c89008ab459bfb34)]
    fn native_c89008ab459bfb34(input: support::Input) -> usize {
        let result = native_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c89008ab459bfb34"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c89008ab459bfb34(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C89008AB459BFB34,
        GROUP_NAME,
        "count_rust_pattern_c89008ab459bfb34"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c89008ab459bfb34)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c89008ab459bfb34)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c89008ab459bfb34)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c89008ab459bfb34)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c89008ab459bfb34)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c89008ab459bfb34)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c89008ab459bfb34)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c89008ab459bfb34)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c89008ab459bfb34)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c89008ab459bfb34)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c89008ab459bfb34)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c89008ab459bfb34)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c89008ab459bfb34)]
    fn rust_c89008ab459bfb34(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c89008ab459bfb34"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c89008ab459bfb34(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C89008AB459BFB34,
        GROUP_NAME,
        "count_rust_pattern_c89008ab459bfb34"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c89008ab459bfb34)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c89008ab459bfb34)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c89008ab459bfb34)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c89008ab459bfb34)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c89008ab459bfb34)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c89008ab459bfb34)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c89008ab459bfb34)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c89008ab459bfb34)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c89008ab459bfb34)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c89008ab459bfb34)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c89008ab459bfb34)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c89008ab459bfb34)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c89008ab459bfb34)]
    fn reference_c89008ab459bfb34(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c89008ab459bfb34"
        );
        std::hint::black_box(result)
    }
    fn setup_native_34a79378b77cb085(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_34A79378B77CB085,
        GROUP_NAME,
        "count_dotnet_pattern_34a79378b77cb085"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_34a79378b77cb085)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_34a79378b77cb085)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_34a79378b77cb085)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_34a79378b77cb085)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_34a79378b77cb085)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_34a79378b77cb085)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_34a79378b77cb085)]
    #[bench::zero_run(args = (7usize), setup = setup_native_34a79378b77cb085)]
    #[bench::space_run(args = (8usize), setup = setup_native_34a79378b77cb085)]
    #[bench::newline_run(args = (9usize), setup = setup_native_34a79378b77cb085)]
    #[bench::alternating(args = (10usize), setup = setup_native_34a79378b77cb085)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_34a79378b77cb085)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_34a79378b77cb085)]
    fn native_34a79378b77cb085(input: support::Input) -> usize {
        let result = native_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_34a79378b77cb085"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_34a79378b77cb085(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_34A79378B77CB085,
        GROUP_NAME,
        "count_rust_pattern_34a79378b77cb085"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_34a79378b77cb085)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_34a79378b77cb085)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_34a79378b77cb085)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_34a79378b77cb085)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_34a79378b77cb085)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_34a79378b77cb085)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_34a79378b77cb085)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_34a79378b77cb085)]
    #[bench::space_run(args = (8usize), setup = setup_rust_34a79378b77cb085)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_34a79378b77cb085)]
    #[bench::alternating(args = (10usize), setup = setup_rust_34a79378b77cb085)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_34a79378b77cb085)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_34a79378b77cb085)]
    fn rust_34a79378b77cb085(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_34a79378b77cb085"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_34a79378b77cb085(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_34A79378B77CB085,
        GROUP_NAME,
        "count_rust_pattern_34a79378b77cb085"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_34a79378b77cb085)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_34a79378b77cb085)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_34a79378b77cb085)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_34a79378b77cb085)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_34a79378b77cb085)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_34a79378b77cb085)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_34a79378b77cb085)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_34a79378b77cb085)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_34a79378b77cb085)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_34a79378b77cb085)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_34a79378b77cb085)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_34a79378b77cb085)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_34a79378b77cb085)]
    fn reference_34a79378b77cb085(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_34a79378b77cb085"
        );
        std::hint::black_box(result)
    }
    fn setup_native_1f1f518f5e6b76ad(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_1F1F518F5E6B76AD,
        GROUP_NAME,
        "count_dotnet_s_gt_1f1f518f5e6b76ad"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_1f1f518f5e6b76ad)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_1f1f518f5e6b76ad)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_1f1f518f5e6b76ad)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_1f1f518f5e6b76ad)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_1f1f518f5e6b76ad)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_1f1f518f5e6b76ad)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_1f1f518f5e6b76ad)]
    #[bench::zero_run(args = (7usize), setup = setup_native_1f1f518f5e6b76ad)]
    #[bench::space_run(args = (8usize), setup = setup_native_1f1f518f5e6b76ad)]
    #[bench::newline_run(args = (9usize), setup = setup_native_1f1f518f5e6b76ad)]
    #[bench::alternating(args = (10usize), setup = setup_native_1f1f518f5e6b76ad)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_1f1f518f5e6b76ad)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_1f1f518f5e6b76ad)]
    fn native_1f1f518f5e6b76ad(input: support::Input) -> usize {
        let result = native_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_1f1f518f5e6b76ad"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1f1f518f5e6b76ad(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_1F1F518F5E6B76AD, GROUP_NAME, "count_rust_s_gt_1f1f518f5e6b76ad")]
    #[bench::empty(args = (0usize), setup = setup_rust_1f1f518f5e6b76ad)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1f1f518f5e6b76ad)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1f1f518f5e6b76ad)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1f1f518f5e6b76ad)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1f1f518f5e6b76ad)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1f1f518f5e6b76ad)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1f1f518f5e6b76ad)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1f1f518f5e6b76ad)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1f1f518f5e6b76ad)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1f1f518f5e6b76ad)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1f1f518f5e6b76ad)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1f1f518f5e6b76ad)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1f1f518f5e6b76ad)]
    fn rust_1f1f518f5e6b76ad(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1f1f518f5e6b76ad"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1f1f518f5e6b76ad(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1F1F518F5E6B76AD,
        GROUP_NAME,
        "count_rust_s_gt_1f1f518f5e6b76ad"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1f1f518f5e6b76ad)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1f1f518f5e6b76ad)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1f1f518f5e6b76ad)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1f1f518f5e6b76ad)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1f1f518f5e6b76ad)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1f1f518f5e6b76ad)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1f1f518f5e6b76ad)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1f1f518f5e6b76ad)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1f1f518f5e6b76ad)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1f1f518f5e6b76ad)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1f1f518f5e6b76ad)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1f1f518f5e6b76ad)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1f1f518f5e6b76ad)]
    fn reference_1f1f518f5e6b76ad(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1f1f518f5e6b76ad"
        );
        std::hint::black_box(result)
    }
    fn setup_native_2b060f31e3addaa9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_2B060F31E3ADDAA9,
        GROUP_NAME,
        "count_dotnet_a_za_z_w_2b060f31e3addaa9"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_2b060f31e3addaa9)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_2b060f31e3addaa9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_2b060f31e3addaa9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_2b060f31e3addaa9)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_2b060f31e3addaa9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_2b060f31e3addaa9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_2b060f31e3addaa9)]
    #[bench::zero_run(args = (7usize), setup = setup_native_2b060f31e3addaa9)]
    #[bench::space_run(args = (8usize), setup = setup_native_2b060f31e3addaa9)]
    #[bench::newline_run(args = (9usize), setup = setup_native_2b060f31e3addaa9)]
    #[bench::alternating(args = (10usize), setup = setup_native_2b060f31e3addaa9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_2b060f31e3addaa9)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_2b060f31e3addaa9)]
    fn native_2b060f31e3addaa9(input: support::Input) -> usize {
        let result = native_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_2b060f31e3addaa9"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2b060f31e3addaa9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2B060F31E3ADDAA9,
        GROUP_NAME,
        "count_rust_a_za_z_w_2b060f31e3addaa9"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2b060f31e3addaa9)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2b060f31e3addaa9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2b060f31e3addaa9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2b060f31e3addaa9)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2b060f31e3addaa9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2b060f31e3addaa9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2b060f31e3addaa9)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2b060f31e3addaa9)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2b060f31e3addaa9)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2b060f31e3addaa9)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2b060f31e3addaa9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2b060f31e3addaa9)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2b060f31e3addaa9)]
    fn rust_2b060f31e3addaa9(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2b060f31e3addaa9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2b060f31e3addaa9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2B060F31E3ADDAA9,
        GROUP_NAME,
        "count_rust_a_za_z_w_2b060f31e3addaa9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2b060f31e3addaa9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2b060f31e3addaa9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2b060f31e3addaa9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2b060f31e3addaa9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2b060f31e3addaa9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2b060f31e3addaa9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2b060f31e3addaa9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2b060f31e3addaa9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2b060f31e3addaa9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2b060f31e3addaa9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2b060f31e3addaa9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2b060f31e3addaa9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2b060f31e3addaa9)]
    fn reference_2b060f31e3addaa9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2b060f31e3addaa9"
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
                criterion::BenchmarkId::new(NATIVE_7CD86F21A5B269DC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_7cd86f21a5b269dc(regime);
                    bencher.iter(|| native_7cd86f21a5b269dc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7CD86F21A5B269DC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7cd86f21a5b269dc(regime);
                    bencher.iter(|| rust_7cd86f21a5b269dc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7CD86F21A5B269DC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7cd86f21a5b269dc(regime);
                    bencher.iter(|| reference_7cd86f21a5b269dc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_6766162D2852B55E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_6766162d2852b55e(regime);
                    bencher.iter(|| native_6766162d2852b55e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6766162D2852B55E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6766162d2852b55e(regime);
                    bencher.iter(|| rust_6766162d2852b55e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6766162D2852B55E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6766162d2852b55e(regime);
                    bencher.iter(|| reference_6766162d2852b55e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_7C7A91A7E2A69155.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_7c7a91a7e2a69155(regime);
                    bencher.iter(|| native_7c7a91a7e2a69155(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7C7A91A7E2A69155.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7c7a91a7e2a69155(regime);
                    bencher.iter(|| rust_7c7a91a7e2a69155(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7C7A91A7E2A69155.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7c7a91a7e2a69155(regime);
                    bencher.iter(|| reference_7c7a91a7e2a69155(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_54BE0CE5D8DFEE89.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_54be0ce5d8dfee89(regime);
                    bencher.iter(|| native_54be0ce5d8dfee89(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_54BE0CE5D8DFEE89.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_54be0ce5d8dfee89(regime);
                    bencher.iter(|| rust_54be0ce5d8dfee89(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_54BE0CE5D8DFEE89.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_54be0ce5d8dfee89(regime);
                    bencher.iter(|| reference_54be0ce5d8dfee89(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_FD125C06F89ACADC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_fd125c06f89acadc(regime);
                    bencher.iter(|| native_fd125c06f89acadc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FD125C06F89ACADC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_fd125c06f89acadc(regime);
                    bencher.iter(|| rust_fd125c06f89acadc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FD125C06F89ACADC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_fd125c06f89acadc(regime);
                    bencher.iter(|| reference_fd125c06f89acadc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D36B0318C3209105.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d36b0318c3209105(regime);
                    bencher.iter(|| native_d36b0318c3209105(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D36B0318C3209105.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d36b0318c3209105(regime);
                    bencher.iter(|| rust_d36b0318c3209105(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D36B0318C3209105.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d36b0318c3209105(regime);
                    bencher.iter(|| reference_d36b0318c3209105(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_817CDEB90F8A69D2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_817cdeb90f8a69d2(regime);
                    bencher.iter(|| native_817cdeb90f8a69d2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_817CDEB90F8A69D2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_817cdeb90f8a69d2(regime);
                    bencher.iter(|| rust_817cdeb90f8a69d2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_817CDEB90F8A69D2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_817cdeb90f8a69d2(regime);
                    bencher.iter(|| reference_817cdeb90f8a69d2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_384AD8C434D5FADD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_384ad8c434d5fadd(regime);
                    bencher.iter(|| native_384ad8c434d5fadd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_384AD8C434D5FADD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_384ad8c434d5fadd(regime);
                    bencher.iter(|| rust_384ad8c434d5fadd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_384AD8C434D5FADD.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_384ad8c434d5fadd(regime);
                    bencher.iter(|| reference_384ad8c434d5fadd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_EEDCAD96777969E5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_eedcad96777969e5(regime);
                    bencher.iter(|| native_eedcad96777969e5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_EEDCAD96777969E5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_eedcad96777969e5(regime);
                    bencher.iter(|| rust_eedcad96777969e5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_EEDCAD96777969E5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_eedcad96777969e5(regime);
                    bencher.iter(|| reference_eedcad96777969e5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_24E97B6647442206.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_24e97b6647442206(regime);
                    bencher.iter(|| native_24e97b6647442206(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_24E97B6647442206.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_24e97b6647442206(regime);
                    bencher.iter(|| rust_24e97b6647442206(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_24E97B6647442206.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_24e97b6647442206(regime);
                    bencher.iter(|| reference_24e97b6647442206(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_FD17A1CD80E6B7F8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_fd17a1cd80e6b7f8(regime);
                    bencher.iter(|| native_fd17a1cd80e6b7f8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FD17A1CD80E6B7F8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_fd17a1cd80e6b7f8(regime);
                    bencher.iter(|| rust_fd17a1cd80e6b7f8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FD17A1CD80E6B7F8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_fd17a1cd80e6b7f8(regime);
                    bencher.iter(|| reference_fd17a1cd80e6b7f8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D7FD56621879B5FB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d7fd56621879b5fb(regime);
                    bencher.iter(|| native_d7fd56621879b5fb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D7FD56621879B5FB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d7fd56621879b5fb(regime);
                    bencher.iter(|| rust_d7fd56621879b5fb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D7FD56621879B5FB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d7fd56621879b5fb(regime);
                    bencher.iter(|| reference_d7fd56621879b5fb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_DC6C8A0CAAC9D14E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_dc6c8a0caac9d14e(regime);
                    bencher.iter(|| native_dc6c8a0caac9d14e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DC6C8A0CAAC9D14E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_dc6c8a0caac9d14e(regime);
                    bencher.iter(|| rust_dc6c8a0caac9d14e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DC6C8A0CAAC9D14E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_dc6c8a0caac9d14e(regime);
                    bencher.iter(|| reference_dc6c8a0caac9d14e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_3485463BAB5F7649.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_3485463bab5f7649(regime);
                    bencher.iter(|| native_3485463bab5f7649(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3485463BAB5F7649.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3485463bab5f7649(regime);
                    bencher.iter(|| rust_3485463bab5f7649(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3485463BAB5F7649.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3485463bab5f7649(regime);
                    bencher.iter(|| reference_3485463bab5f7649(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_139371D16AD0D144.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_139371d16ad0d144(regime);
                    bencher.iter(|| native_139371d16ad0d144(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_139371D16AD0D144.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_139371d16ad0d144(regime);
                    bencher.iter(|| rust_139371d16ad0d144(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_139371D16AD0D144.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_139371d16ad0d144(regime);
                    bencher.iter(|| reference_139371d16ad0d144(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_489200DB57FF69F9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_489200db57ff69f9(regime);
                    bencher.iter(|| native_489200db57ff69f9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_489200DB57FF69F9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_489200db57ff69f9(regime);
                    bencher.iter(|| rust_489200db57ff69f9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_489200DB57FF69F9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_489200db57ff69f9(regime);
                    bencher.iter(|| reference_489200db57ff69f9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_52CF10F4BBB8C02A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_52cf10f4bbb8c02a(regime);
                    bencher.iter(|| native_52cf10f4bbb8c02a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_52CF10F4BBB8C02A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_52cf10f4bbb8c02a(regime);
                    bencher.iter(|| rust_52cf10f4bbb8c02a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_52CF10F4BBB8C02A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_52cf10f4bbb8c02a(regime);
                    bencher.iter(|| reference_52cf10f4bbb8c02a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E4DAF9086054C44B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e4daf9086054c44b(regime);
                    bencher.iter(|| native_e4daf9086054c44b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E4DAF9086054C44B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e4daf9086054c44b(regime);
                    bencher.iter(|| rust_e4daf9086054c44b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E4DAF9086054C44B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e4daf9086054c44b(regime);
                    bencher.iter(|| reference_e4daf9086054c44b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_FF1CC53C17104960.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ff1cc53c17104960(regime);
                    bencher.iter(|| native_ff1cc53c17104960(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FF1CC53C17104960.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ff1cc53c17104960(regime);
                    bencher.iter(|| rust_ff1cc53c17104960(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FF1CC53C17104960.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ff1cc53c17104960(regime);
                    bencher.iter(|| reference_ff1cc53c17104960(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_AECE12476652B378.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_aece12476652b378(regime);
                    bencher.iter(|| native_aece12476652b378(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_AECE12476652B378.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_aece12476652b378(regime);
                    bencher.iter(|| rust_aece12476652b378(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_AECE12476652B378.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_aece12476652b378(regime);
                    bencher.iter(|| reference_aece12476652b378(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_627499D1C8B89C41.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_627499d1c8b89c41(regime);
                    bencher.iter(|| native_627499d1c8b89c41(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_627499D1C8B89C41.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_627499d1c8b89c41(regime);
                    bencher.iter(|| rust_627499d1c8b89c41(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_627499D1C8B89C41.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_627499d1c8b89c41(regime);
                    bencher.iter(|| reference_627499d1c8b89c41(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_49856FBE9907C719.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_49856fbe9907c719(regime);
                    bencher.iter(|| native_49856fbe9907c719(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_49856FBE9907C719.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_49856fbe9907c719(regime);
                    bencher.iter(|| rust_49856fbe9907c719(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_49856FBE9907C719.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_49856fbe9907c719(regime);
                    bencher.iter(|| reference_49856fbe9907c719(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_EDC65DB7D4EDD3A4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_edc65db7d4edd3a4(regime);
                    bencher.iter(|| native_edc65db7d4edd3a4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_EDC65DB7D4EDD3A4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_edc65db7d4edd3a4(regime);
                    bencher.iter(|| rust_edc65db7d4edd3a4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_EDC65DB7D4EDD3A4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_edc65db7d4edd3a4(regime);
                    bencher.iter(|| reference_edc65db7d4edd3a4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_90813FA3B04590C8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_90813fa3b04590c8(regime);
                    bencher.iter(|| native_90813fa3b04590c8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_90813FA3B04590C8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_90813fa3b04590c8(regime);
                    bencher.iter(|| rust_90813fa3b04590c8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_90813FA3B04590C8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_90813fa3b04590c8(regime);
                    bencher.iter(|| reference_90813fa3b04590c8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_84C793032434D89C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_84c793032434d89c(regime);
                    bencher.iter(|| native_84c793032434d89c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_84C793032434D89C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_84c793032434d89c(regime);
                    bencher.iter(|| rust_84c793032434d89c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_84C793032434D89C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_84c793032434d89c(regime);
                    bencher.iter(|| reference_84c793032434d89c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_71307E879E29DB30.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_71307e879e29db30(regime);
                    bencher.iter(|| native_71307e879e29db30(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_71307E879E29DB30.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_71307e879e29db30(regime);
                    bencher.iter(|| rust_71307e879e29db30(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_71307E879E29DB30.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_71307e879e29db30(regime);
                    bencher.iter(|| reference_71307e879e29db30(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_6EF8FB3F815F2114.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_6ef8fb3f815f2114(regime);
                    bencher.iter(|| native_6ef8fb3f815f2114(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6EF8FB3F815F2114.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6ef8fb3f815f2114(regime);
                    bencher.iter(|| rust_6ef8fb3f815f2114(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6EF8FB3F815F2114.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6ef8fb3f815f2114(regime);
                    bencher.iter(|| reference_6ef8fb3f815f2114(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E2D499EC1E78F97F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e2d499ec1e78f97f(regime);
                    bencher.iter(|| native_e2d499ec1e78f97f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E2D499EC1E78F97F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e2d499ec1e78f97f(regime);
                    bencher.iter(|| rust_e2d499ec1e78f97f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E2D499EC1E78F97F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e2d499ec1e78f97f(regime);
                    bencher.iter(|| reference_e2d499ec1e78f97f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C89008AB459BFB34.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c89008ab459bfb34(regime);
                    bencher.iter(|| native_c89008ab459bfb34(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C89008AB459BFB34.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c89008ab459bfb34(regime);
                    bencher.iter(|| rust_c89008ab459bfb34(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C89008AB459BFB34.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c89008ab459bfb34(regime);
                    bencher.iter(|| reference_c89008ab459bfb34(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_34A79378B77CB085.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_34a79378b77cb085(regime);
                    bencher.iter(|| native_34a79378b77cb085(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_34A79378B77CB085.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_34a79378b77cb085(regime);
                    bencher.iter(|| rust_34a79378b77cb085(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_34A79378B77CB085.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_34a79378b77cb085(regime);
                    bencher.iter(|| reference_34a79378b77cb085(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_1F1F518F5E6B76AD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_1f1f518f5e6b76ad(regime);
                    bencher.iter(|| native_1f1f518f5e6b76ad(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1F1F518F5E6B76AD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1f1f518f5e6b76ad(regime);
                    bencher.iter(|| rust_1f1f518f5e6b76ad(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1F1F518F5E6B76AD.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1f1f518f5e6b76ad(regime);
                    bencher.iter(|| reference_1f1f518f5e6b76ad(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_2B060F31E3ADDAA9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_2b060f31e3addaa9(regime);
                    bencher.iter(|| native_2b060f31e3addaa9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2B060F31E3ADDAA9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2b060f31e3addaa9(regime);
                    bencher.iter(|| rust_2b060f31e3addaa9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2B060F31E3ADDAA9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2b060f31e3addaa9(regime);
                    bencher.iter(|| reference_2b060f31e3addaa9(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_7CD86F21A5B269DC , RUST_7CD86F21A5B269DC , REFERENCE_7CD86F21A5B269DC , NATIVE_6766162D2852B55E , RUST_6766162D2852B55E , REFERENCE_6766162D2852B55E , NATIVE_7C7A91A7E2A69155 , RUST_7C7A91A7E2A69155 , REFERENCE_7C7A91A7E2A69155 , NATIVE_54BE0CE5D8DFEE89 , RUST_54BE0CE5D8DFEE89 , REFERENCE_54BE0CE5D8DFEE89 , NATIVE_FD125C06F89ACADC , RUST_FD125C06F89ACADC , REFERENCE_FD125C06F89ACADC , NATIVE_D36B0318C3209105 , RUST_D36B0318C3209105 , REFERENCE_D36B0318C3209105 , NATIVE_817CDEB90F8A69D2 , RUST_817CDEB90F8A69D2 , REFERENCE_817CDEB90F8A69D2 , NATIVE_384AD8C434D5FADD , RUST_384AD8C434D5FADD , REFERENCE_384AD8C434D5FADD , NATIVE_EEDCAD96777969E5 , RUST_EEDCAD96777969E5 , REFERENCE_EEDCAD96777969E5 , NATIVE_24E97B6647442206 , RUST_24E97B6647442206 , REFERENCE_24E97B6647442206 , NATIVE_FD17A1CD80E6B7F8 , RUST_FD17A1CD80E6B7F8 , REFERENCE_FD17A1CD80E6B7F8 , NATIVE_D7FD56621879B5FB , RUST_D7FD56621879B5FB , REFERENCE_D7FD56621879B5FB , NATIVE_DC6C8A0CAAC9D14E , RUST_DC6C8A0CAAC9D14E , REFERENCE_DC6C8A0CAAC9D14E , NATIVE_3485463BAB5F7649 , RUST_3485463BAB5F7649 , REFERENCE_3485463BAB5F7649 , NATIVE_139371D16AD0D144 , RUST_139371D16AD0D144 , REFERENCE_139371D16AD0D144 , NATIVE_489200DB57FF69F9 , RUST_489200DB57FF69F9 , REFERENCE_489200DB57FF69F9 , NATIVE_52CF10F4BBB8C02A , RUST_52CF10F4BBB8C02A , REFERENCE_52CF10F4BBB8C02A , NATIVE_E4DAF9086054C44B , RUST_E4DAF9086054C44B , REFERENCE_E4DAF9086054C44B , NATIVE_FF1CC53C17104960 , RUST_FF1CC53C17104960 , REFERENCE_FF1CC53C17104960 , NATIVE_AECE12476652B378 , RUST_AECE12476652B378 , REFERENCE_AECE12476652B378 , NATIVE_627499D1C8B89C41 , RUST_627499D1C8B89C41 , REFERENCE_627499D1C8B89C41 , NATIVE_49856FBE9907C719 , RUST_49856FBE9907C719 , REFERENCE_49856FBE9907C719 , NATIVE_EDC65DB7D4EDD3A4 , RUST_EDC65DB7D4EDD3A4 , REFERENCE_EDC65DB7D4EDD3A4 , NATIVE_90813FA3B04590C8 , RUST_90813FA3B04590C8 , REFERENCE_90813FA3B04590C8 , NATIVE_84C793032434D89C , RUST_84C793032434D89C , REFERENCE_84C793032434D89C , NATIVE_71307E879E29DB30 , RUST_71307E879E29DB30 , REFERENCE_71307E879E29DB30 , NATIVE_6EF8FB3F815F2114 , RUST_6EF8FB3F815F2114 , REFERENCE_6EF8FB3F815F2114 , NATIVE_E2D499EC1E78F97F , RUST_E2D499EC1E78F97F , REFERENCE_E2D499EC1E78F97F , NATIVE_C89008AB459BFB34 , RUST_C89008AB459BFB34 , REFERENCE_C89008AB459BFB34 , NATIVE_34A79378B77CB085 , RUST_34A79378B77CB085 , REFERENCE_34A79378B77CB085 , NATIVE_1F1F518F5E6B76AD , RUST_1F1F518F5E6B76AD , REFERENCE_1F1F518F5E6B76AD , NATIVE_2B060F31E3ADDAA9 , RUST_2B060F31E3ADDAA9 , REFERENCE_2B060F31E3ADDAA9] , } , } ,);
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
