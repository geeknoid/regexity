//! Count workloads for related dotnet expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_dotnet_alternation_ascii_000";
regexity::regex!(
    Native0,
    "(\\{original[- ._](?:title|filename)\\})",
    dialect = DotNet
);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(
    Rust0,
    "(\\{original[- ._](?:title|filename)\\})",
    dialect = Rust
);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(
    Native1,
    "(image/*|audio/*|video/*|application/octet-stream|multipart/form-data)",
    dialect = DotNet
);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(
    Rust1,
    "(image/*|audio/*|video/*|application/octet-stream|multipart/form-data)",
    dialect = Rust
);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(Native2, "(Dual|[Nn]acional|[Dd]ublado)", dialect = DotNet);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, "(Dual|[Nn]acional|[Dd]ublado)", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(
    Native3,
    "(nzbdrone|radarr)_backup_v?[._0-9]+\\.zip",
    dialect = DotNet
);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(
    Rust3,
    "(nzbdrone|radarr)_backup_v?[._0-9]+\\.zip",
    dialect = Rust
);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(
    Native4,
    "(?<type>-thumb|-poster|-banner|-fanart|-clearart|-discart|-keyart|-landscape|-logo|-backdrop|-clearlogo)\\.(?:png|jpe?g)",
    dialect = DotNet
);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(
    Rust4,
    "(?<type>-thumb|-poster|-banner|-fanart|-clearart|-discart|-keyart|-landscape|-logo|-backdrop|-clearlogo)\\.(?:png|jpe?g)",
    dialect = Rust
);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(
    Native5,
    "[\\\\/](?:artifacts[\\\\/]Debug|src)[\\\\/](?:Az\\.)?(?<ModuleName>[a-zA-Z0-9]+)[\\\\/]",
    dialect = DotNet
);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(
    Rust5,
    "[\\\\/](?:artifacts[\\\\/]Debug|src)[\\\\/](?:Az\\.)?(?<ModuleName>[a-zA-Z0-9]+)[\\\\/]",
    dialect = Rust
);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(Native6, "[ ]+(?:AKA|\\/)[ ]+", dialect = DotNet);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Rust6, "[ ]+(?:AKA|\\/)[ ]+", dialect = Rust);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(Native7, "-(ci|dev)", dialect = DotNet);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Rust7, "-(ci|dev)", dialect = Rust);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(Native8, "\\[(Esp|Spanish)\\]", dialect = DotNet);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Rust8, "\\[(Esp|Spanish)\\]", dialect = Rust);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(
    Native9,
    "\n            \\(Location\\ of\\ the\\ symbol\\ related\\ to\\ previous\\ (warning|error)\\)\n\t\t\t",
    dialect = DotNet
);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(
    Rust9,
    "\n            \\(Location\\ of\\ the\\ symbol\\ related\\ to\\ previous\\ (warning|error)\\)\n\t\t\t",
    dialect = Rust
);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(
    Native10,
    "<(movie|tvshow|episodedetails|artist|album|musicvideo)>",
    dialect = DotNet
);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(
    Rust10,
    "<(movie|tvshow|episodedetails|artist|album|musicvideo)>",
    dialect = Rust
);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(Native11, "-thumb\\.(?:png|jpg)", dialect = DotNet);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Rust11, "-thumb\\.(?:png|jpg)", dialect = Rust);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(
    Native12,
    "(?:(?:480|720|1080|2160)[ip]|)[-_. ](?:full)[-_. ](?:Blu\\-?ray)",
    dialect = DotNet
);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(
    Rust12,
    "(?:(?:480|720|1080|2160)[ip]|)[-_. ](?:full)[-_. ](?:Blu\\-?ray)",
    dialect = Rust
);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(Native13, "(\\*|%2A){3,}", dialect = DotNet);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(Rust13, "(\\*|%2A){3,}", dialect = Rust);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(
    Native14,
    "(\\%(?<number>([0-9]|[a-f]|[A-F]){2}))|(\\+)|(\\%u(?<unicode>([0-9]|[a-f]|[A-F]){4}))",
    dialect = DotNet
);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(
    Rust14,
    "(\\%(?<number>([0-9]|[a-f]|[A-F]){2}))|(\\+)|(\\%u(?<unicode>([0-9]|[a-f]|[A-F]){4}))",
    dialect = Rust
);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(
    Native15,
    "Commit Hash: (<developer build>)|([0-9a-fA-F]{40})",
    dialect = DotNet
);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(
    Rust15,
    "Commit Hash: (<developer build>)|([0-9a-fA-F]{40})",
    dialect = Rust
);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(
    Native16,
    "[a-z0-9]+|[A-Z0-9]+[a-z0-9]*|[0-9]+",
    dialect = DotNet
);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(
    Rust16,
    "[a-z0-9]+|[A-Z0-9]+[a-z0-9]*|[0-9]+",
    dialect = Rust
);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(
    Native17,
    "HIDRATORRENTS\\.ORG|\\[?Erai-raws\\]?|\\[?Anime Time\\]?|COMANDO4K\\.COM|COMANDO\\.TO|VEMTORRENT\\.COM|VACATORRENT\\.COM",
    dialect = DotNet
);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(
    Rust17,
    "HIDRATORRENTS\\.ORG|\\[?Erai-raws\\]?|\\[?Anime Time\\]?|COMANDO4K\\.COM|COMANDO\\.TO|VEMTORRENT\\.COM|VACATORRENT\\.COM",
    dialect = Rust
);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(
    Native18,
    "<!--StartFragment-->|<!--EndFragment-->",
    dialect = DotNet
);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(
    Rust18,
    "<!--StartFragment-->|<!--EndFragment-->",
    dialect = Rust
);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(Native19, "MKV|MP4", dialect = DotNet);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(Rust19, "MKV|MP4", dialect = Rust);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(Native20, "\\r\\n|\\n\\r|\\n|\\r|\\t", dialect = DotNet);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(Rust20, "\\r\\n|\\n\\r|\\n|\\r|\\t", dialect = Rust);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
static ENTRIES: [support::Entry; 21usize] = [
    support::Entry {
        local: 0usize,
        index: 2882usize,
        id: "e646983ff571b2c8",
        pattern: "(\\{original[- ._](?:title|filename)\\})",
        engine: ".NET Regex",
        url: "https://github.com/Sonarr/Sonarr/blob/022f69e14bc333588bc775b9cab98f5e8f12df0c/src/NzbDrone.Core/Organizer/FileNameValidation.cs",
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
        index: 3107usize,
        id: "99751256eaf34942",
        pattern: "(image/*|audio/*|video/*|application/octet-stream|multipart/form-data)",
        engine: ".NET Regex",
        url: "https://github.com/Azure/azure-powershell/blob/5545850085d33463c88c22c10b10d92aa20a320a/tools/TestFx/Recorder/RecorderUtilities.cs",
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
        index: 1918usize,
        id: "0f886f2f54607566",
        pattern: "(Dual|[Nn]acional|[Dd]ublado)",
        engine: ".NET Regex",
        url: "https://github.com/Jackett/Jackett/blob/6fe4926bc50d78b2f09ec4c1b2d6436f82cb65a9/src/Jackett.Common/Indexers/Definitions/BrasilTracker.cs",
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
        index: 3158usize,
        id: "e8b54cf501c7bb0e",
        pattern: "(nzbdrone|radarr)_backup_v?[._0-9]+\\.zip",
        engine: ".NET Regex",
        url: "https://github.com/Radarr/Radarr/blob/94ef97b1f1187aeeca20d658a747620df8980238/src/NzbDrone.Core/Backup/BackupService.cs",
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
        index: 1371usize,
        id: "b79524782747f3c5",
        pattern: "(?<type>-thumb|-poster|-banner|-fanart|-clearart|-discart|-keyart|-landscape|-logo|-backdrop|-clearlogo)\\.(?:png|jpe?g)",
        engine: ".NET Regex",
        url: "https://github.com/Radarr/Radarr/blob/94ef97b1f1187aeeca20d658a747620df8980238/src/NzbDrone.Core/Extras/Metadata/Consumers/Xbmc/XbmcMetadata.cs",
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
        index: 5660usize,
        id: "9716fa0dfdde5c0f",
        pattern: "[\\\\/](?:artifacts[\\\\/]Debug|src)[\\\\/](?:Az\\.)?(?<ModuleName>[a-zA-Z0-9]+)[\\\\/]",
        engine: ".NET Regex",
        url: "https://github.com/Azure/azure-powershell/blob/5545850085d33463c88c22c10b10d92aa20a320a/src/Accounts/Authentication/TestCoverage.cs",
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
        index: 5316usize,
        id: "c02551fe89aa4ab9",
        pattern: "[ ]+(?:AKA|\\/)[ ]+",
        engine: ".NET Regex",
        url: "https://github.com/Radarr/Radarr/blob/94ef97b1f1187aeeca20d658a747620df8980238/src/NzbDrone.Core/Parser/Parser.cs",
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
        index: 3305usize,
        id: "8022e08fc48b1a16",
        pattern: "-(ci|dev)",
        engine: ".NET Regex",
        url: "https://github.com/dotnet/fsharp/blob/c251d06dc38db89fa6df30b0b17a233e0ffe403d/buildtools/AssemblyCheck/AssemblyCheck.fs",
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
        index: 7334usize,
        id: "059507fa57583cc0",
        pattern: "\\[(Esp|Spanish)\\]",
        engine: ".NET Regex",
        url: "https://github.com/Jackett/Jackett/blob/6fe4926bc50d78b2f09ec4c1b2d6436f82cb65a9/src/Jackett.Common/Indexers/Definitions/Wolfmax4K.cs",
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
        index: 24usize,
        id: "f178958bf5453582",
        pattern: "\n            \\(Location\\ of\\ the\\ symbol\\ related\\ to\\ previous\\ (warning|error)\\)\n\t\t\t",
        engine: ".NET Regex",
        url: "https://github.com/mono/mono/blob/0f53e9e151d92944cacab3e24ac359410c606df6/mcs/class/System/Microsoft.CSharp/CSharpCodeGenerator.cs",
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
        index: 4271usize,
        id: "57a65cba0420ce7a",
        pattern: "<(movie|tvshow|episodedetails|artist|album|musicvideo)>",
        engine: ".NET Regex",
        url: "https://github.com/Sonarr/Sonarr/blob/022f69e14bc333588bc775b9cab98f5e8f12df0c/src/NzbDrone.Core/Extras/Metadata/Consumers/Xbmc/XbmcNfoDetector.cs",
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
        index: 3408usize,
        id: "05f1e2c1f3186b1c",
        pattern: "-thumb\\.(?:png|jpg)",
        engine: ".NET Regex",
        url: "https://github.com/Sonarr/Sonarr/blob/022f69e14bc333588bc775b9cab98f5e8f12df0c/src/NzbDrone.Core/Extras/Metadata/Consumers/Xbmc/XbmcMetadata.cs",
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
        index: 852usize,
        id: "614134a6fac57477",
        pattern: "(?:(?:480|720|1080|2160)[ip]|)[-_. ](?:full)[-_. ](?:Blu\\-?ray)",
        engine: ".NET Regex",
        url: "https://github.com/Sonarr/Sonarr/blob/022f69e14bc333588bc775b9cab98f5e8f12df0c/src/NzbDrone.Core/DecisionEngine/Specifications/RawDiskSpecification.cs",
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
        index: 2604usize,
        id: "0ee81a5503471b6b",
        pattern: "(\\*|%2A){3,}",
        engine: ".NET Regex",
        url: "https://github.com/duplicati/duplicati/blob/19b7cbe239ab1e054d6701b63d6da318bc4f9c36/Duplicati/Library/RestAPI/Database/Connection.cs",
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
        index: 2586usize,
        id: "41bc215ddf9c4a52",
        pattern: "(\\%(?<number>([0-9]|[a-f]|[A-F]){2}))|(\\+)|(\\%u(?<unicode>([0-9]|[a-f]|[A-F]){4}))",
        engine: ".NET Regex",
        url: "https://github.com/duplicati/duplicati/blob/19b7cbe239ab1e054d6701b63d6da318bc4f9c36/Duplicati/Library/Utility/UrlEncoding.cs",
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
        index: 4778usize,
        id: "e9a85a6250d8c3de",
        pattern: "Commit Hash: (<developer build>)|([0-9a-fA-F]{40})",
        engine: ".NET Regex",
        url: "https://github.com/dotnet/fsharp/blob/c251d06dc38db89fa6df30b0b17a233e0ffe403d/buildtools/AssemblyCheck/AssemblyCheck.fs",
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
        index: 6137usize,
        id: "ccf85ee5e50a4c02",
        pattern: "[a-z0-9]+|[A-Z0-9]+[a-z0-9]*|[0-9]+",
        engine: ".NET Regex",
        url: "https://github.com/dotnet/docfx/blob/99467658e2303a46aa238e330e8172c341d586de/src/Docfx.Build/PostProcessors/ExtractSearchIndex.cs",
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
        index: 4870usize,
        id: "275c16a2c32de408",
        pattern: "HIDRATORRENTS\\.ORG|\\[?Erai-raws\\]?|\\[?Anime Time\\]?|COMANDO4K\\.COM|COMANDO\\.TO|VEMTORRENT\\.COM|VACATORRENT\\.COM",
        engine: ".NET Regex",
        url: "https://github.com/Jackett/Jackett/blob/6fe4926bc50d78b2f09ec4c1b2d6436f82cb65a9/src/Jackett.Common/Indexers/Definitions/Abstract/PublicBrazilianIndexerBase.cs",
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
        index: 4206usize,
        id: "760a512fa9a017ca",
        pattern: "<!--StartFragment-->|<!--EndFragment-->",
        engine: ".NET Regex",
        url: "https://github.com/microsoft/PowerToys/blob/885459a2f4d63bc9548e3b015490c6e16876ad9a/src/modules/AdvancedPaste/AdvancedPaste/Helpers/MarkdownHelper.cs",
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
        index: 4953usize,
        id: "e6bb4a4f8684f46e",
        pattern: "MKV|MP4",
        engine: ".NET Regex",
        url: "https://github.com/Jackett/Jackett/blob/6fe4926bc50d78b2f09ec4c1b2d6436f82cb65a9/src/Jackett.Common/Indexers/Definitions/Abstract/PublicBrazilianIndexerBase.cs",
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
        index: 8143usize,
        id: "e9051c306e704fc1",
        pattern: "\\r\\n|\\n\\r|\\n|\\r|\\t",
        engine: ".NET Regex",
        url: "https://github.com/NuGet/NuGet.Client/blob/baf40afdc54efdcf4a0541dc6bbedc91ad52d5eb/src/NuGet.Core/NuGet.CommandLine.XPlat/Commands/PackageSearch/Table.cs",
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
];
mod measurements {
    use super::*;
    fn setup_rust_e646983ff571b2c8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E646983FF571B2C8,
        GROUP_NAME,
        "count_rust_original_title_filename_e646983ff571b2c8"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e646983ff571b2c8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e646983ff571b2c8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e646983ff571b2c8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e646983ff571b2c8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e646983ff571b2c8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e646983ff571b2c8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e646983ff571b2c8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e646983ff571b2c8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e646983ff571b2c8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e646983ff571b2c8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e646983ff571b2c8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e646983ff571b2c8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e646983ff571b2c8)]
    fn rust_e646983ff571b2c8(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e646983ff571b2c8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e646983ff571b2c8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E646983FF571B2C8,
        GROUP_NAME,
        "count_rust_original_title_filename_e646983ff571b2c8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e646983ff571b2c8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e646983ff571b2c8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e646983ff571b2c8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e646983ff571b2c8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e646983ff571b2c8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e646983ff571b2c8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e646983ff571b2c8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e646983ff571b2c8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e646983ff571b2c8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e646983ff571b2c8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e646983ff571b2c8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e646983ff571b2c8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e646983ff571b2c8)]
    fn reference_e646983ff571b2c8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e646983ff571b2c8"
        );
        std::hint::black_box(result)
    }
    fn setup_native_99751256eaf34942(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_99751256EAF34942,
        GROUP_NAME,
        "count_dotnet_image_audio_video_applicatio_99751256eaf34942"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_99751256eaf34942)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_99751256eaf34942)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_99751256eaf34942)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_99751256eaf34942)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_99751256eaf34942)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_99751256eaf34942)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_99751256eaf34942)]
    #[bench::zero_run(args = (7usize), setup = setup_native_99751256eaf34942)]
    #[bench::space_run(args = (8usize), setup = setup_native_99751256eaf34942)]
    #[bench::newline_run(args = (9usize), setup = setup_native_99751256eaf34942)]
    #[bench::alternating(args = (10usize), setup = setup_native_99751256eaf34942)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_99751256eaf34942)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_99751256eaf34942)]
    fn native_99751256eaf34942(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_99751256eaf34942"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_99751256eaf34942(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_99751256EAF34942,
        GROUP_NAME,
        "count_rust_image_audio_video_applicatio_99751256eaf34942"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_99751256eaf34942)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_99751256eaf34942)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_99751256eaf34942)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_99751256eaf34942)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_99751256eaf34942)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_99751256eaf34942)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_99751256eaf34942)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_99751256eaf34942)]
    #[bench::space_run(args = (8usize), setup = setup_rust_99751256eaf34942)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_99751256eaf34942)]
    #[bench::alternating(args = (10usize), setup = setup_rust_99751256eaf34942)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_99751256eaf34942)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_99751256eaf34942)]
    fn rust_99751256eaf34942(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_99751256eaf34942"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_99751256eaf34942(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_99751256EAF34942,
        GROUP_NAME,
        "count_rust_image_audio_video_applicatio_99751256eaf34942"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_99751256eaf34942)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_99751256eaf34942)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_99751256eaf34942)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_99751256eaf34942)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_99751256eaf34942)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_99751256eaf34942)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_99751256eaf34942)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_99751256eaf34942)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_99751256eaf34942)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_99751256eaf34942)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_99751256eaf34942)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_99751256eaf34942)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_99751256eaf34942)]
    fn reference_99751256eaf34942(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_99751256eaf34942"
        );
        std::hint::black_box(result)
    }
    fn setup_native_0f886f2f54607566(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_0F886F2F54607566,
        GROUP_NAME,
        "count_dotnet_dual_nn_acional_dd_0f886f2f54607566"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_0f886f2f54607566)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_0f886f2f54607566)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_0f886f2f54607566)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_0f886f2f54607566)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_0f886f2f54607566)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_0f886f2f54607566)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_0f886f2f54607566)]
    #[bench::zero_run(args = (7usize), setup = setup_native_0f886f2f54607566)]
    #[bench::space_run(args = (8usize), setup = setup_native_0f886f2f54607566)]
    #[bench::newline_run(args = (9usize), setup = setup_native_0f886f2f54607566)]
    #[bench::alternating(args = (10usize), setup = setup_native_0f886f2f54607566)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_0f886f2f54607566)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_0f886f2f54607566)]
    fn native_0f886f2f54607566(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_0f886f2f54607566"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0f886f2f54607566(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0F886F2F54607566,
        GROUP_NAME,
        "count_rust_dual_nn_acional_dd_0f886f2f54607566"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0f886f2f54607566)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0f886f2f54607566)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0f886f2f54607566)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0f886f2f54607566)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0f886f2f54607566)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0f886f2f54607566)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0f886f2f54607566)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0f886f2f54607566)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0f886f2f54607566)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0f886f2f54607566)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0f886f2f54607566)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0f886f2f54607566)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0f886f2f54607566)]
    fn rust_0f886f2f54607566(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0f886f2f54607566"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0f886f2f54607566(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0F886F2F54607566,
        GROUP_NAME,
        "count_rust_dual_nn_acional_dd_0f886f2f54607566"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0f886f2f54607566)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0f886f2f54607566)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0f886f2f54607566)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0f886f2f54607566)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0f886f2f54607566)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0f886f2f54607566)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0f886f2f54607566)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0f886f2f54607566)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0f886f2f54607566)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0f886f2f54607566)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0f886f2f54607566)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0f886f2f54607566)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0f886f2f54607566)]
    fn reference_0f886f2f54607566(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0f886f2f54607566"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e8b54cf501c7bb0e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E8B54CF501C7BB0E,
        GROUP_NAME,
        "count_rust_nzbdrone_radarr_backup_v_e8b54cf501c7bb0e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e8b54cf501c7bb0e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e8b54cf501c7bb0e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e8b54cf501c7bb0e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e8b54cf501c7bb0e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e8b54cf501c7bb0e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e8b54cf501c7bb0e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e8b54cf501c7bb0e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e8b54cf501c7bb0e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e8b54cf501c7bb0e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e8b54cf501c7bb0e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e8b54cf501c7bb0e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e8b54cf501c7bb0e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e8b54cf501c7bb0e)]
    fn rust_e8b54cf501c7bb0e(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e8b54cf501c7bb0e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e8b54cf501c7bb0e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E8B54CF501C7BB0E,
        GROUP_NAME,
        "count_rust_nzbdrone_radarr_backup_v_e8b54cf501c7bb0e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e8b54cf501c7bb0e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e8b54cf501c7bb0e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e8b54cf501c7bb0e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e8b54cf501c7bb0e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e8b54cf501c7bb0e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e8b54cf501c7bb0e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e8b54cf501c7bb0e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e8b54cf501c7bb0e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e8b54cf501c7bb0e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e8b54cf501c7bb0e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e8b54cf501c7bb0e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e8b54cf501c7bb0e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e8b54cf501c7bb0e)]
    fn reference_e8b54cf501c7bb0e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e8b54cf501c7bb0e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b79524782747f3c5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B79524782747F3C5,
        GROUP_NAME,
        "count_dotnet_type_thumb_poster_banner_b79524782747f3c5"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b79524782747f3c5)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b79524782747f3c5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b79524782747f3c5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b79524782747f3c5)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b79524782747f3c5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b79524782747f3c5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b79524782747f3c5)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b79524782747f3c5)]
    #[bench::space_run(args = (8usize), setup = setup_native_b79524782747f3c5)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b79524782747f3c5)]
    #[bench::alternating(args = (10usize), setup = setup_native_b79524782747f3c5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b79524782747f3c5)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b79524782747f3c5)]
    fn native_b79524782747f3c5(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b79524782747f3c5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b79524782747f3c5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B79524782747F3C5,
        GROUP_NAME,
        "count_rust_type_thumb_poster_banner_b79524782747f3c5"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b79524782747f3c5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b79524782747f3c5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b79524782747f3c5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b79524782747f3c5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b79524782747f3c5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b79524782747f3c5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b79524782747f3c5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b79524782747f3c5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b79524782747f3c5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b79524782747f3c5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b79524782747f3c5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b79524782747f3c5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b79524782747f3c5)]
    fn rust_b79524782747f3c5(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b79524782747f3c5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b79524782747f3c5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B79524782747F3C5,
        GROUP_NAME,
        "count_rust_type_thumb_poster_banner_b79524782747f3c5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b79524782747f3c5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b79524782747f3c5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b79524782747f3c5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b79524782747f3c5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b79524782747f3c5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b79524782747f3c5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b79524782747f3c5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b79524782747f3c5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b79524782747f3c5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b79524782747f3c5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b79524782747f3c5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b79524782747f3c5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b79524782747f3c5)]
    fn reference_b79524782747f3c5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b79524782747f3c5"
        );
        std::hint::black_box(result)
    }
    fn setup_native_9716fa0dfdde5c0f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_9716FA0DFDDE5C0F,
        GROUP_NAME,
        "count_dotnet_artifacts_debug_src_az_9716fa0dfdde5c0f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_9716fa0dfdde5c0f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_9716fa0dfdde5c0f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_9716fa0dfdde5c0f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_9716fa0dfdde5c0f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_9716fa0dfdde5c0f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_9716fa0dfdde5c0f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_9716fa0dfdde5c0f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_9716fa0dfdde5c0f)]
    #[bench::space_run(args = (8usize), setup = setup_native_9716fa0dfdde5c0f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_9716fa0dfdde5c0f)]
    #[bench::alternating(args = (10usize), setup = setup_native_9716fa0dfdde5c0f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_9716fa0dfdde5c0f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_9716fa0dfdde5c0f)]
    fn native_9716fa0dfdde5c0f(input: support::Input) -> usize {
        let result = native_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_9716fa0dfdde5c0f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9716fa0dfdde5c0f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9716FA0DFDDE5C0F,
        GROUP_NAME,
        "count_rust_artifacts_debug_src_az_9716fa0dfdde5c0f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9716fa0dfdde5c0f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9716fa0dfdde5c0f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9716fa0dfdde5c0f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9716fa0dfdde5c0f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9716fa0dfdde5c0f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9716fa0dfdde5c0f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9716fa0dfdde5c0f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9716fa0dfdde5c0f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9716fa0dfdde5c0f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9716fa0dfdde5c0f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9716fa0dfdde5c0f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9716fa0dfdde5c0f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9716fa0dfdde5c0f)]
    fn rust_9716fa0dfdde5c0f(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9716fa0dfdde5c0f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9716fa0dfdde5c0f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9716FA0DFDDE5C0F,
        GROUP_NAME,
        "count_rust_artifacts_debug_src_az_9716fa0dfdde5c0f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9716fa0dfdde5c0f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9716fa0dfdde5c0f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9716fa0dfdde5c0f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9716fa0dfdde5c0f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9716fa0dfdde5c0f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9716fa0dfdde5c0f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9716fa0dfdde5c0f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9716fa0dfdde5c0f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9716fa0dfdde5c0f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9716fa0dfdde5c0f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9716fa0dfdde5c0f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9716fa0dfdde5c0f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9716fa0dfdde5c0f)]
    fn reference_9716fa0dfdde5c0f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9716fa0dfdde5c0f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c02551fe89aa4ab9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_C02551FE89AA4AB9, GROUP_NAME, "count_rust_aka_c02551fe89aa4ab9")]
    #[bench::empty(args = (0usize), setup = setup_rust_c02551fe89aa4ab9)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c02551fe89aa4ab9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c02551fe89aa4ab9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c02551fe89aa4ab9)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c02551fe89aa4ab9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c02551fe89aa4ab9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c02551fe89aa4ab9)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c02551fe89aa4ab9)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c02551fe89aa4ab9)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c02551fe89aa4ab9)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c02551fe89aa4ab9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c02551fe89aa4ab9)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c02551fe89aa4ab9)]
    fn rust_c02551fe89aa4ab9(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c02551fe89aa4ab9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c02551fe89aa4ab9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C02551FE89AA4AB9,
        GROUP_NAME,
        "count_rust_aka_c02551fe89aa4ab9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c02551fe89aa4ab9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c02551fe89aa4ab9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c02551fe89aa4ab9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c02551fe89aa4ab9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c02551fe89aa4ab9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c02551fe89aa4ab9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c02551fe89aa4ab9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c02551fe89aa4ab9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c02551fe89aa4ab9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c02551fe89aa4ab9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c02551fe89aa4ab9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c02551fe89aa4ab9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c02551fe89aa4ab9)]
    fn reference_c02551fe89aa4ab9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c02551fe89aa4ab9"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8022e08fc48b1a16(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8022E08FC48B1A16,
        GROUP_NAME,
        "count_rust_ci_dev_8022e08fc48b1a16"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8022e08fc48b1a16)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8022e08fc48b1a16)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8022e08fc48b1a16)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8022e08fc48b1a16)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8022e08fc48b1a16)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8022e08fc48b1a16)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8022e08fc48b1a16)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8022e08fc48b1a16)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8022e08fc48b1a16)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8022e08fc48b1a16)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8022e08fc48b1a16)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8022e08fc48b1a16)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8022e08fc48b1a16)]
    fn rust_8022e08fc48b1a16(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8022e08fc48b1a16"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8022e08fc48b1a16(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8022E08FC48B1A16,
        GROUP_NAME,
        "count_rust_ci_dev_8022e08fc48b1a16"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8022e08fc48b1a16)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8022e08fc48b1a16)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8022e08fc48b1a16)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8022e08fc48b1a16)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8022e08fc48b1a16)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8022e08fc48b1a16)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8022e08fc48b1a16)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8022e08fc48b1a16)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8022e08fc48b1a16)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8022e08fc48b1a16)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8022e08fc48b1a16)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8022e08fc48b1a16)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8022e08fc48b1a16)]
    fn reference_8022e08fc48b1a16(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8022e08fc48b1a16"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_059507fa57583cc0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_059507FA57583CC0,
        GROUP_NAME,
        "count_rust_esp_spanish_059507fa57583cc0"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_059507fa57583cc0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_059507fa57583cc0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_059507fa57583cc0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_059507fa57583cc0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_059507fa57583cc0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_059507fa57583cc0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_059507fa57583cc0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_059507fa57583cc0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_059507fa57583cc0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_059507fa57583cc0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_059507fa57583cc0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_059507fa57583cc0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_059507fa57583cc0)]
    fn rust_059507fa57583cc0(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_059507fa57583cc0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_059507fa57583cc0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_059507FA57583CC0,
        GROUP_NAME,
        "count_rust_esp_spanish_059507fa57583cc0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_059507fa57583cc0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_059507fa57583cc0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_059507fa57583cc0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_059507fa57583cc0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_059507fa57583cc0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_059507fa57583cc0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_059507fa57583cc0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_059507fa57583cc0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_059507fa57583cc0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_059507fa57583cc0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_059507fa57583cc0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_059507fa57583cc0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_059507fa57583cc0)]
    fn reference_059507fa57583cc0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_059507fa57583cc0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f178958bf5453582(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F178958BF5453582,
        GROUP_NAME,
        "count_rust_location_of_the_symbol_f178958bf5453582"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f178958bf5453582)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f178958bf5453582)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f178958bf5453582)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f178958bf5453582)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f178958bf5453582)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f178958bf5453582)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f178958bf5453582)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f178958bf5453582)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f178958bf5453582)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f178958bf5453582)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f178958bf5453582)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f178958bf5453582)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f178958bf5453582)]
    fn rust_f178958bf5453582(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f178958bf5453582"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f178958bf5453582(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F178958BF5453582,
        GROUP_NAME,
        "count_rust_location_of_the_symbol_f178958bf5453582"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f178958bf5453582)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f178958bf5453582)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f178958bf5453582)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f178958bf5453582)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f178958bf5453582)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f178958bf5453582)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f178958bf5453582)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f178958bf5453582)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f178958bf5453582)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f178958bf5453582)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f178958bf5453582)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f178958bf5453582)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f178958bf5453582)]
    fn reference_f178958bf5453582(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f178958bf5453582"
        );
        std::hint::black_box(result)
    }
    fn setup_native_57a65cba0420ce7a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_57A65CBA0420CE7A,
        GROUP_NAME,
        "count_dotnet_movie_tvshow_episodedetails_57a65cba0420ce7a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_57a65cba0420ce7a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_57a65cba0420ce7a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_57a65cba0420ce7a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_57a65cba0420ce7a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_57a65cba0420ce7a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_57a65cba0420ce7a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_57a65cba0420ce7a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_57a65cba0420ce7a)]
    #[bench::space_run(args = (8usize), setup = setup_native_57a65cba0420ce7a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_57a65cba0420ce7a)]
    #[bench::alternating(args = (10usize), setup = setup_native_57a65cba0420ce7a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_57a65cba0420ce7a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_57a65cba0420ce7a)]
    fn native_57a65cba0420ce7a(input: support::Input) -> usize {
        let result = native_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_57a65cba0420ce7a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_57a65cba0420ce7a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_57A65CBA0420CE7A,
        GROUP_NAME,
        "count_rust_movie_tvshow_episodedetails_57a65cba0420ce7a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_57a65cba0420ce7a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_57a65cba0420ce7a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_57a65cba0420ce7a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_57a65cba0420ce7a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_57a65cba0420ce7a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_57a65cba0420ce7a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_57a65cba0420ce7a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_57a65cba0420ce7a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_57a65cba0420ce7a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_57a65cba0420ce7a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_57a65cba0420ce7a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_57a65cba0420ce7a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_57a65cba0420ce7a)]
    fn rust_57a65cba0420ce7a(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_57a65cba0420ce7a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_57a65cba0420ce7a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_57A65CBA0420CE7A,
        GROUP_NAME,
        "count_rust_movie_tvshow_episodedetails_57a65cba0420ce7a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_57a65cba0420ce7a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_57a65cba0420ce7a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_57a65cba0420ce7a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_57a65cba0420ce7a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_57a65cba0420ce7a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_57a65cba0420ce7a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_57a65cba0420ce7a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_57a65cba0420ce7a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_57a65cba0420ce7a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_57a65cba0420ce7a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_57a65cba0420ce7a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_57a65cba0420ce7a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_57a65cba0420ce7a)]
    fn reference_57a65cba0420ce7a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_57a65cba0420ce7a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_05f1e2c1f3186b1c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_05F1E2C1F3186B1C,
        GROUP_NAME,
        "count_rust_thumb_png_jpg_05f1e2c1f3186b1c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_05f1e2c1f3186b1c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_05f1e2c1f3186b1c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_05f1e2c1f3186b1c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_05f1e2c1f3186b1c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_05f1e2c1f3186b1c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_05f1e2c1f3186b1c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_05f1e2c1f3186b1c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_05f1e2c1f3186b1c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_05f1e2c1f3186b1c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_05f1e2c1f3186b1c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_05f1e2c1f3186b1c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_05f1e2c1f3186b1c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_05f1e2c1f3186b1c)]
    fn rust_05f1e2c1f3186b1c(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_05f1e2c1f3186b1c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_05f1e2c1f3186b1c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_05F1E2C1F3186B1C,
        GROUP_NAME,
        "count_rust_thumb_png_jpg_05f1e2c1f3186b1c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_05f1e2c1f3186b1c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_05f1e2c1f3186b1c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_05f1e2c1f3186b1c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_05f1e2c1f3186b1c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_05f1e2c1f3186b1c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_05f1e2c1f3186b1c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_05f1e2c1f3186b1c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_05f1e2c1f3186b1c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_05f1e2c1f3186b1c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_05f1e2c1f3186b1c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_05f1e2c1f3186b1c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_05f1e2c1f3186b1c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_05f1e2c1f3186b1c)]
    fn reference_05f1e2c1f3186b1c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_05f1e2c1f3186b1c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_614134a6fac57477(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_614134A6FAC57477,
        GROUP_NAME,
        "count_rust_480_720_1080_2160_614134a6fac57477"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_614134a6fac57477)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_614134a6fac57477)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_614134a6fac57477)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_614134a6fac57477)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_614134a6fac57477)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_614134a6fac57477)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_614134a6fac57477)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_614134a6fac57477)]
    #[bench::space_run(args = (8usize), setup = setup_rust_614134a6fac57477)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_614134a6fac57477)]
    #[bench::alternating(args = (10usize), setup = setup_rust_614134a6fac57477)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_614134a6fac57477)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_614134a6fac57477)]
    fn rust_614134a6fac57477(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_614134a6fac57477"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_614134a6fac57477(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_614134A6FAC57477,
        GROUP_NAME,
        "count_rust_480_720_1080_2160_614134a6fac57477"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_614134a6fac57477)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_614134a6fac57477)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_614134a6fac57477)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_614134a6fac57477)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_614134a6fac57477)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_614134a6fac57477)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_614134a6fac57477)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_614134a6fac57477)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_614134a6fac57477)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_614134a6fac57477)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_614134a6fac57477)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_614134a6fac57477)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_614134a6fac57477)]
    fn reference_614134a6fac57477(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_614134a6fac57477"
        );
        std::hint::black_box(result)
    }
    fn setup_native_0ee81a5503471b6b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_0EE81A5503471B6B,
        GROUP_NAME,
        "count_dotnet_2a_3_0ee81a5503471b6b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_0ee81a5503471b6b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_0ee81a5503471b6b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_0ee81a5503471b6b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_0ee81a5503471b6b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_0ee81a5503471b6b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_0ee81a5503471b6b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_0ee81a5503471b6b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_0ee81a5503471b6b)]
    #[bench::space_run(args = (8usize), setup = setup_native_0ee81a5503471b6b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_0ee81a5503471b6b)]
    #[bench::alternating(args = (10usize), setup = setup_native_0ee81a5503471b6b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_0ee81a5503471b6b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_0ee81a5503471b6b)]
    fn native_0ee81a5503471b6b(input: support::Input) -> usize {
        let result = native_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_0ee81a5503471b6b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0ee81a5503471b6b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_0EE81A5503471B6B, GROUP_NAME, "count_rust_2a_3_0ee81a5503471b6b")]
    #[bench::empty(args = (0usize), setup = setup_rust_0ee81a5503471b6b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0ee81a5503471b6b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0ee81a5503471b6b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0ee81a5503471b6b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0ee81a5503471b6b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0ee81a5503471b6b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0ee81a5503471b6b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0ee81a5503471b6b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0ee81a5503471b6b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0ee81a5503471b6b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0ee81a5503471b6b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0ee81a5503471b6b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0ee81a5503471b6b)]
    fn rust_0ee81a5503471b6b(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0ee81a5503471b6b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0ee81a5503471b6b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0EE81A5503471B6B,
        GROUP_NAME,
        "count_rust_2a_3_0ee81a5503471b6b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0ee81a5503471b6b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0ee81a5503471b6b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0ee81a5503471b6b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0ee81a5503471b6b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0ee81a5503471b6b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0ee81a5503471b6b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0ee81a5503471b6b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0ee81a5503471b6b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0ee81a5503471b6b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0ee81a5503471b6b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0ee81a5503471b6b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0ee81a5503471b6b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0ee81a5503471b6b)]
    fn reference_0ee81a5503471b6b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0ee81a5503471b6b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_41bc215ddf9c4a52(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_41BC215DDF9C4A52,
        GROUP_NAME,
        "count_dotnet_number_0_9_a_41bc215ddf9c4a52"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_41bc215ddf9c4a52)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_41bc215ddf9c4a52)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_41bc215ddf9c4a52)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_41bc215ddf9c4a52)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_41bc215ddf9c4a52)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_41bc215ddf9c4a52)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_41bc215ddf9c4a52)]
    #[bench::zero_run(args = (7usize), setup = setup_native_41bc215ddf9c4a52)]
    #[bench::space_run(args = (8usize), setup = setup_native_41bc215ddf9c4a52)]
    #[bench::newline_run(args = (9usize), setup = setup_native_41bc215ddf9c4a52)]
    #[bench::alternating(args = (10usize), setup = setup_native_41bc215ddf9c4a52)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_41bc215ddf9c4a52)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_41bc215ddf9c4a52)]
    fn native_41bc215ddf9c4a52(input: support::Input) -> usize {
        let result = native_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_41bc215ddf9c4a52"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_41bc215ddf9c4a52(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_41BC215DDF9C4A52,
        GROUP_NAME,
        "count_rust_number_0_9_a_41bc215ddf9c4a52"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_41bc215ddf9c4a52)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_41bc215ddf9c4a52)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_41bc215ddf9c4a52)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_41bc215ddf9c4a52)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_41bc215ddf9c4a52)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_41bc215ddf9c4a52)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_41bc215ddf9c4a52)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_41bc215ddf9c4a52)]
    #[bench::space_run(args = (8usize), setup = setup_rust_41bc215ddf9c4a52)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_41bc215ddf9c4a52)]
    #[bench::alternating(args = (10usize), setup = setup_rust_41bc215ddf9c4a52)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_41bc215ddf9c4a52)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_41bc215ddf9c4a52)]
    fn rust_41bc215ddf9c4a52(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_41bc215ddf9c4a52"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_41bc215ddf9c4a52(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_41BC215DDF9C4A52,
        GROUP_NAME,
        "count_rust_number_0_9_a_41bc215ddf9c4a52"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_41bc215ddf9c4a52)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_41bc215ddf9c4a52)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_41bc215ddf9c4a52)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_41bc215ddf9c4a52)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_41bc215ddf9c4a52)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_41bc215ddf9c4a52)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_41bc215ddf9c4a52)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_41bc215ddf9c4a52)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_41bc215ddf9c4a52)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_41bc215ddf9c4a52)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_41bc215ddf9c4a52)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_41bc215ddf9c4a52)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_41bc215ddf9c4a52)]
    fn reference_41bc215ddf9c4a52(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_41bc215ddf9c4a52"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e9a85a6250d8c3de(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E9A85A6250D8C3DE,
        GROUP_NAME,
        "count_dotnet_commit_hash_developer_build_e9a85a6250d8c3de"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e9a85a6250d8c3de)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e9a85a6250d8c3de)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e9a85a6250d8c3de)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e9a85a6250d8c3de)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e9a85a6250d8c3de)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e9a85a6250d8c3de)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e9a85a6250d8c3de)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e9a85a6250d8c3de)]
    #[bench::space_run(args = (8usize), setup = setup_native_e9a85a6250d8c3de)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e9a85a6250d8c3de)]
    #[bench::alternating(args = (10usize), setup = setup_native_e9a85a6250d8c3de)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e9a85a6250d8c3de)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e9a85a6250d8c3de)]
    fn native_e9a85a6250d8c3de(input: support::Input) -> usize {
        let result = native_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e9a85a6250d8c3de"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e9a85a6250d8c3de(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E9A85A6250D8C3DE,
        GROUP_NAME,
        "count_rust_commit_hash_developer_build_e9a85a6250d8c3de"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e9a85a6250d8c3de)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e9a85a6250d8c3de)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e9a85a6250d8c3de)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e9a85a6250d8c3de)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e9a85a6250d8c3de)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e9a85a6250d8c3de)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e9a85a6250d8c3de)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e9a85a6250d8c3de)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e9a85a6250d8c3de)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e9a85a6250d8c3de)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e9a85a6250d8c3de)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e9a85a6250d8c3de)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e9a85a6250d8c3de)]
    fn rust_e9a85a6250d8c3de(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e9a85a6250d8c3de"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e9a85a6250d8c3de(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E9A85A6250D8C3DE,
        GROUP_NAME,
        "count_rust_commit_hash_developer_build_e9a85a6250d8c3de"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e9a85a6250d8c3de)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e9a85a6250d8c3de)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e9a85a6250d8c3de)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e9a85a6250d8c3de)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e9a85a6250d8c3de)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e9a85a6250d8c3de)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e9a85a6250d8c3de)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e9a85a6250d8c3de)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e9a85a6250d8c3de)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e9a85a6250d8c3de)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e9a85a6250d8c3de)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e9a85a6250d8c3de)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e9a85a6250d8c3de)]
    fn reference_e9a85a6250d8c3de(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e9a85a6250d8c3de"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ccf85ee5e50a4c02(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_CCF85EE5E50A4C02,
        GROUP_NAME,
        "count_rust_a_z0_9_a_ccf85ee5e50a4c02"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ccf85ee5e50a4c02)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ccf85ee5e50a4c02)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ccf85ee5e50a4c02)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ccf85ee5e50a4c02)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ccf85ee5e50a4c02)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ccf85ee5e50a4c02)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ccf85ee5e50a4c02)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ccf85ee5e50a4c02)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ccf85ee5e50a4c02)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ccf85ee5e50a4c02)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ccf85ee5e50a4c02)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ccf85ee5e50a4c02)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ccf85ee5e50a4c02)]
    fn rust_ccf85ee5e50a4c02(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ccf85ee5e50a4c02"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ccf85ee5e50a4c02(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CCF85EE5E50A4C02,
        GROUP_NAME,
        "count_rust_a_z0_9_a_ccf85ee5e50a4c02"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ccf85ee5e50a4c02)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ccf85ee5e50a4c02)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ccf85ee5e50a4c02)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ccf85ee5e50a4c02)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ccf85ee5e50a4c02)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ccf85ee5e50a4c02)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ccf85ee5e50a4c02)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ccf85ee5e50a4c02)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ccf85ee5e50a4c02)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ccf85ee5e50a4c02)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ccf85ee5e50a4c02)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ccf85ee5e50a4c02)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ccf85ee5e50a4c02)]
    fn reference_ccf85ee5e50a4c02(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ccf85ee5e50a4c02"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_275c16a2c32de408(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_275C16A2C32DE408,
        GROUP_NAME,
        "count_rust_hidratorrents_org_erai_raws_275c16a2c32de408"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_275c16a2c32de408)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_275c16a2c32de408)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_275c16a2c32de408)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_275c16a2c32de408)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_275c16a2c32de408)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_275c16a2c32de408)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_275c16a2c32de408)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_275c16a2c32de408)]
    #[bench::space_run(args = (8usize), setup = setup_rust_275c16a2c32de408)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_275c16a2c32de408)]
    #[bench::alternating(args = (10usize), setup = setup_rust_275c16a2c32de408)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_275c16a2c32de408)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_275c16a2c32de408)]
    fn rust_275c16a2c32de408(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_275c16a2c32de408"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_275c16a2c32de408(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_275C16A2C32DE408,
        GROUP_NAME,
        "count_rust_hidratorrents_org_erai_raws_275c16a2c32de408"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_275c16a2c32de408)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_275c16a2c32de408)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_275c16a2c32de408)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_275c16a2c32de408)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_275c16a2c32de408)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_275c16a2c32de408)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_275c16a2c32de408)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_275c16a2c32de408)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_275c16a2c32de408)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_275c16a2c32de408)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_275c16a2c32de408)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_275c16a2c32de408)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_275c16a2c32de408)]
    fn reference_275c16a2c32de408(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_275c16a2c32de408"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_760a512fa9a017ca(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_760A512FA9A017CA,
        GROUP_NAME,
        "count_rust_startfragment_endfragment_760a512fa9a017ca"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_760a512fa9a017ca)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_760a512fa9a017ca)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_760a512fa9a017ca)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_760a512fa9a017ca)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_760a512fa9a017ca)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_760a512fa9a017ca)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_760a512fa9a017ca)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_760a512fa9a017ca)]
    #[bench::space_run(args = (8usize), setup = setup_rust_760a512fa9a017ca)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_760a512fa9a017ca)]
    #[bench::alternating(args = (10usize), setup = setup_rust_760a512fa9a017ca)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_760a512fa9a017ca)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_760a512fa9a017ca)]
    fn rust_760a512fa9a017ca(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_760a512fa9a017ca"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_760a512fa9a017ca(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_760A512FA9A017CA,
        GROUP_NAME,
        "count_rust_startfragment_endfragment_760a512fa9a017ca"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_760a512fa9a017ca)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_760a512fa9a017ca)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_760a512fa9a017ca)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_760a512fa9a017ca)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_760a512fa9a017ca)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_760a512fa9a017ca)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_760a512fa9a017ca)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_760a512fa9a017ca)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_760a512fa9a017ca)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_760a512fa9a017ca)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_760a512fa9a017ca)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_760a512fa9a017ca)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_760a512fa9a017ca)]
    fn reference_760a512fa9a017ca(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_760a512fa9a017ca"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e6bb4a4f8684f46e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E6BB4A4F8684F46E,
        GROUP_NAME,
        "count_rust_mkv_mp4_e6bb4a4f8684f46e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e6bb4a4f8684f46e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e6bb4a4f8684f46e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e6bb4a4f8684f46e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e6bb4a4f8684f46e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e6bb4a4f8684f46e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e6bb4a4f8684f46e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e6bb4a4f8684f46e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e6bb4a4f8684f46e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e6bb4a4f8684f46e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e6bb4a4f8684f46e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e6bb4a4f8684f46e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e6bb4a4f8684f46e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e6bb4a4f8684f46e)]
    fn rust_e6bb4a4f8684f46e(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e6bb4a4f8684f46e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e6bb4a4f8684f46e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E6BB4A4F8684F46E,
        GROUP_NAME,
        "count_rust_mkv_mp4_e6bb4a4f8684f46e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e6bb4a4f8684f46e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e6bb4a4f8684f46e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e6bb4a4f8684f46e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e6bb4a4f8684f46e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e6bb4a4f8684f46e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e6bb4a4f8684f46e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e6bb4a4f8684f46e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e6bb4a4f8684f46e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e6bb4a4f8684f46e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e6bb4a4f8684f46e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e6bb4a4f8684f46e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e6bb4a4f8684f46e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e6bb4a4f8684f46e)]
    fn reference_e6bb4a4f8684f46e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e6bb4a4f8684f46e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e9051c306e704fc1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E9051C306E704FC1,
        GROUP_NAME,
        "count_rust_r_n_n_r_e9051c306e704fc1"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e9051c306e704fc1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e9051c306e704fc1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e9051c306e704fc1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e9051c306e704fc1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e9051c306e704fc1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e9051c306e704fc1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e9051c306e704fc1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e9051c306e704fc1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e9051c306e704fc1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e9051c306e704fc1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e9051c306e704fc1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e9051c306e704fc1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e9051c306e704fc1)]
    fn rust_e9051c306e704fc1(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e9051c306e704fc1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e9051c306e704fc1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E9051C306E704FC1,
        GROUP_NAME,
        "count_rust_r_n_n_r_e9051c306e704fc1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e9051c306e704fc1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e9051c306e704fc1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e9051c306e704fc1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e9051c306e704fc1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e9051c306e704fc1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e9051c306e704fc1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e9051c306e704fc1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e9051c306e704fc1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e9051c306e704fc1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e9051c306e704fc1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e9051c306e704fc1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e9051c306e704fc1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e9051c306e704fc1)]
    fn reference_e9051c306e704fc1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e9051c306e704fc1"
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
                criterion::BenchmarkId::new(RUST_E646983FF571B2C8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e646983ff571b2c8(regime);
                    bencher.iter(|| rust_e646983ff571b2c8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E646983FF571B2C8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e646983ff571b2c8(regime);
                    bencher.iter(|| reference_e646983ff571b2c8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_99751256EAF34942.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_99751256eaf34942(regime);
                    bencher.iter(|| native_99751256eaf34942(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_99751256EAF34942.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_99751256eaf34942(regime);
                    bencher.iter(|| rust_99751256eaf34942(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_99751256EAF34942.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_99751256eaf34942(regime);
                    bencher.iter(|| reference_99751256eaf34942(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_0F886F2F54607566.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_0f886f2f54607566(regime);
                    bencher.iter(|| native_0f886f2f54607566(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0F886F2F54607566.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0f886f2f54607566(regime);
                    bencher.iter(|| rust_0f886f2f54607566(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0F886F2F54607566.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0f886f2f54607566(regime);
                    bencher.iter(|| reference_0f886f2f54607566(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E8B54CF501C7BB0E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e8b54cf501c7bb0e(regime);
                    bencher.iter(|| rust_e8b54cf501c7bb0e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E8B54CF501C7BB0E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e8b54cf501c7bb0e(regime);
                    bencher.iter(|| reference_e8b54cf501c7bb0e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B79524782747F3C5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b79524782747f3c5(regime);
                    bencher.iter(|| native_b79524782747f3c5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B79524782747F3C5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b79524782747f3c5(regime);
                    bencher.iter(|| rust_b79524782747f3c5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B79524782747F3C5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b79524782747f3c5(regime);
                    bencher.iter(|| reference_b79524782747f3c5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_9716FA0DFDDE5C0F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_9716fa0dfdde5c0f(regime);
                    bencher.iter(|| native_9716fa0dfdde5c0f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9716FA0DFDDE5C0F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9716fa0dfdde5c0f(regime);
                    bencher.iter(|| rust_9716fa0dfdde5c0f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9716FA0DFDDE5C0F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9716fa0dfdde5c0f(regime);
                    bencher.iter(|| reference_9716fa0dfdde5c0f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C02551FE89AA4AB9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c02551fe89aa4ab9(regime);
                    bencher.iter(|| rust_c02551fe89aa4ab9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C02551FE89AA4AB9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c02551fe89aa4ab9(regime);
                    bencher.iter(|| reference_c02551fe89aa4ab9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8022E08FC48B1A16.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8022e08fc48b1a16(regime);
                    bencher.iter(|| rust_8022e08fc48b1a16(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8022E08FC48B1A16.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8022e08fc48b1a16(regime);
                    bencher.iter(|| reference_8022e08fc48b1a16(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_059507FA57583CC0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_059507fa57583cc0(regime);
                    bencher.iter(|| rust_059507fa57583cc0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_059507FA57583CC0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_059507fa57583cc0(regime);
                    bencher.iter(|| reference_059507fa57583cc0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F178958BF5453582.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f178958bf5453582(regime);
                    bencher.iter(|| rust_f178958bf5453582(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F178958BF5453582.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f178958bf5453582(regime);
                    bencher.iter(|| reference_f178958bf5453582(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_57A65CBA0420CE7A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_57a65cba0420ce7a(regime);
                    bencher.iter(|| native_57a65cba0420ce7a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_57A65CBA0420CE7A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_57a65cba0420ce7a(regime);
                    bencher.iter(|| rust_57a65cba0420ce7a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_57A65CBA0420CE7A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_57a65cba0420ce7a(regime);
                    bencher.iter(|| reference_57a65cba0420ce7a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_05F1E2C1F3186B1C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_05f1e2c1f3186b1c(regime);
                    bencher.iter(|| rust_05f1e2c1f3186b1c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_05F1E2C1F3186B1C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_05f1e2c1f3186b1c(regime);
                    bencher.iter(|| reference_05f1e2c1f3186b1c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_614134A6FAC57477.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_614134a6fac57477(regime);
                    bencher.iter(|| rust_614134a6fac57477(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_614134A6FAC57477.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_614134a6fac57477(regime);
                    bencher.iter(|| reference_614134a6fac57477(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_0EE81A5503471B6B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_0ee81a5503471b6b(regime);
                    bencher.iter(|| native_0ee81a5503471b6b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0EE81A5503471B6B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0ee81a5503471b6b(regime);
                    bencher.iter(|| rust_0ee81a5503471b6b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0EE81A5503471B6B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0ee81a5503471b6b(regime);
                    bencher.iter(|| reference_0ee81a5503471b6b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_41BC215DDF9C4A52.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_41bc215ddf9c4a52(regime);
                    bencher.iter(|| native_41bc215ddf9c4a52(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_41BC215DDF9C4A52.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_41bc215ddf9c4a52(regime);
                    bencher.iter(|| rust_41bc215ddf9c4a52(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_41BC215DDF9C4A52.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_41bc215ddf9c4a52(regime);
                    bencher.iter(|| reference_41bc215ddf9c4a52(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E9A85A6250D8C3DE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e9a85a6250d8c3de(regime);
                    bencher.iter(|| native_e9a85a6250d8c3de(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E9A85A6250D8C3DE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e9a85a6250d8c3de(regime);
                    bencher.iter(|| rust_e9a85a6250d8c3de(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E9A85A6250D8C3DE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e9a85a6250d8c3de(regime);
                    bencher.iter(|| reference_e9a85a6250d8c3de(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CCF85EE5E50A4C02.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ccf85ee5e50a4c02(regime);
                    bencher.iter(|| rust_ccf85ee5e50a4c02(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CCF85EE5E50A4C02.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ccf85ee5e50a4c02(regime);
                    bencher.iter(|| reference_ccf85ee5e50a4c02(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_275C16A2C32DE408.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_275c16a2c32de408(regime);
                    bencher.iter(|| rust_275c16a2c32de408(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_275C16A2C32DE408.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_275c16a2c32de408(regime);
                    bencher.iter(|| reference_275c16a2c32de408(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_760A512FA9A017CA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_760a512fa9a017ca(regime);
                    bencher.iter(|| rust_760a512fa9a017ca(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_760A512FA9A017CA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_760a512fa9a017ca(regime);
                    bencher.iter(|| reference_760a512fa9a017ca(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E6BB4A4F8684F46E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e6bb4a4f8684f46e(regime);
                    bencher.iter(|| rust_e6bb4a4f8684f46e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E6BB4A4F8684F46E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e6bb4a4f8684f46e(regime);
                    bencher.iter(|| reference_e6bb4a4f8684f46e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E9051C306E704FC1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e9051c306e704fc1(regime);
                    bencher.iter(|| rust_e9051c306e704fc1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E9051C306E704FC1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e9051c306e704fc1(regime);
                    bencher.iter(|| reference_e9051c306e704fc1(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [RUST_E646983FF571B2C8 , REFERENCE_E646983FF571B2C8 , NATIVE_99751256EAF34942 , RUST_99751256EAF34942 , REFERENCE_99751256EAF34942 , NATIVE_0F886F2F54607566 , RUST_0F886F2F54607566 , REFERENCE_0F886F2F54607566 , RUST_E8B54CF501C7BB0E , REFERENCE_E8B54CF501C7BB0E , NATIVE_B79524782747F3C5 , RUST_B79524782747F3C5 , REFERENCE_B79524782747F3C5 , NATIVE_9716FA0DFDDE5C0F , RUST_9716FA0DFDDE5C0F , REFERENCE_9716FA0DFDDE5C0F , RUST_C02551FE89AA4AB9 , REFERENCE_C02551FE89AA4AB9 , RUST_8022E08FC48B1A16 , REFERENCE_8022E08FC48B1A16 , RUST_059507FA57583CC0 , REFERENCE_059507FA57583CC0 , RUST_F178958BF5453582 , REFERENCE_F178958BF5453582 , NATIVE_57A65CBA0420CE7A , RUST_57A65CBA0420CE7A , REFERENCE_57A65CBA0420CE7A , RUST_05F1E2C1F3186B1C , REFERENCE_05F1E2C1F3186B1C , RUST_614134A6FAC57477 , REFERENCE_614134A6FAC57477 , NATIVE_0EE81A5503471B6B , RUST_0EE81A5503471B6B , REFERENCE_0EE81A5503471B6B , NATIVE_41BC215DDF9C4A52 , RUST_41BC215DDF9C4A52 , REFERENCE_41BC215DDF9C4A52 , NATIVE_E9A85A6250D8C3DE , RUST_E9A85A6250D8C3DE , REFERENCE_E9A85A6250D8C3DE , RUST_CCF85EE5E50A4C02 , REFERENCE_CCF85EE5E50A4C02 , RUST_275C16A2C32DE408 , REFERENCE_275C16A2C32DE408 , RUST_760A512FA9A017CA , REFERENCE_760A512FA9A017CA , RUST_E6BB4A4F8684F46E , REFERENCE_E6BB4A4F8684F46E , RUST_E9051C306E704FC1 , REFERENCE_E9051C306E704FC1] , } , } ,);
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
